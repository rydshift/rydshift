//! Where the signature of a standard function has integers of its own that the program holds
//! otherwise than the runtime, which a crate converts at each call: `isize` and `usize` where it
//! holds them as bigints, the 64- and 128-bit integers where it holds them as numbers.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{
    ClauseKind, IntTy, IsRigid, Ty, TyCtxt, TyKind, TypingEnv, UintTy, Unnormalized,
};
use rustc_span::sym;
use rydshift_ir::IntegerHolding;
use rydshift_ir::call::{CallItem, StdTraitMethodName, TraitMethodId};
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::crossing::{Crossing, CrossingStep, IntegerSite, IntegerSites, StdCallee};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::num::{NumFunction, Numeric};
use rydshift_ir::std_item::{StdItem, StdType};
use rydshift_ir::types::{IntType, Type};

use super::Resolver;
use super::paths::std_key;

/// How deep into a type the sites are looked for: a signature's types are shallow, and a
/// deeper one holds no integer the runtime makes.
const DEPTH: usize = 6;

/// The integer type `ty` is, where a program holding integers as `holding` holds it otherwise
/// than the runtime.
fn crossing_int(ty: Ty<'_>, holding: IntegerHolding) -> Option<IntType> {
    let int = match ty.kind() {
        TyKind::Int(IntTy::Isize) => IntType::Isize,
        TyKind::Uint(UintTy::Usize) => IntType::Usize,
        TyKind::Int(IntTy::I64) => IntType::I64,
        TyKind::Uint(UintTy::U64) => IntType::U64,
        TyKind::Int(IntTy::I128) => IntType::I128,
        TyKind::Uint(UintTy::U128) => IntType::U128,
        _ => return None,
    };
    holding.crosses(int).then_some(int)
}

/// Every place in `ty` an integer is that crosses, through references, tuples, options and
/// results, each after the steps in `steps`.
fn sites_in(
    tcx: TyCtxt<'_>,
    ty: Ty<'_>,
    holding: IntegerHolding,
    steps: &mut Vec<CrossingStep>,
    found: &mut Vec<IntegerSite>,
) {
    if steps.len() > DEPTH {
        return;
    }
    let mut within = |step: CrossingStep, inner: Ty<'_>, found: &mut Vec<IntegerSite>| {
        steps.push(step);
        sites_in(tcx, inner, holding, steps, found);
        steps.pop();
    };
    if let Some(int) = crossing_int(ty, holding) {
        found.push(IntegerSite {
            steps: steps.clone(),
            int,
        });
        return;
    }
    match ty.kind() {
        TyKind::Ref(_, inner, rustc_hir::Mutability::Not) => {
            within(CrossingStep::Deref, *inner, found);
        }
        TyKind::Tuple(fields) => {
            for (index, field) in fields.iter().enumerate() {
                let of = fields.len();
                within(CrossingStep::Field { index, of }, field, found);
            }
        }
        TyKind::Adt(adt, arguments) if tcx.is_diagnostic_item(sym::Option, adt.did()) => {
            within(CrossingStep::Some, arguments.type_at(0), found);
        }
        TyKind::Adt(adt, arguments) if tcx.is_diagnostic_item(sym::Result, adt.did()) => {
            within(CrossingStep::Ok, arguments.type_at(0), found);
            within(CrossingStep::Err, arguments.type_at(1), found);
        }
        _ => {}
    }
}

/// The sites of a closure the runtime calls, of the type `param`: those of the arguments and
/// of the output of the `Fn` bound the function declares on it.
fn closure_sites<'tcx>(
    tcx: TyCtxt<'tcx>,
    def_id: DefId,
    param: Ty<'tcx>,
    holding: IntegerHolding,
    found: &mut Vec<IntegerSite>,
) {
    let clauses = tcx.clauses_of(def_id).instantiate_identity(tcx).clauses;
    for clause in clauses
        .into_iter()
        .map(|clause| clause.skip_normalization())
    {
        match clause.kind().skip_binder() {
            ClauseKind::Trait(predicate)
                if predicate.self_ty() == param
                    && tcx.fn_trait_kind_from_def_id(predicate.def_id()).is_some() =>
            {
                if let TyKind::Tuple(arguments) = predicate.trait_ref.args.type_at(1).kind() {
                    let of = arguments.len();
                    for (index, argument) in arguments.iter().enumerate() {
                        let step = CrossingStep::Argument { index, of };
                        sites_in(tcx, argument, holding, &mut vec![step], found);
                    }
                }
            }
            ClauseKind::Projection(projection)
                if projection.self_ty() == param
                    && tcx.lang_items().fn_once_output() == Some(projection.def_id()) =>
            {
                if let Some(output) = projection.term.as_type() {
                    sites_in(
                        tcx,
                        output,
                        holding,
                        &mut vec![CrossingStep::Returned],
                        found,
                    );
                }
            }
            _ => {}
        }
    }
}

/// The sites of the items of an iterator of the type `ty`, when it is one whose items have an
/// integer of their own that crosses: `enumerate`'s count, `char_indices`' offset.
fn item_sites<'tcx>(
    tcx: TyCtxt<'tcx>,
    typing_env: TypingEnv<'tcx>,
    ty: Ty<'tcx>,
    holding: IntegerHolding,
    found: &mut Vec<IntegerSite>,
) {
    let Some(iterator) = tcx.get_diagnostic_item(sym::Iterator) else {
        return;
    };
    let Some(item) = tcx
        .associated_items(iterator)
        .in_definition_order()
        .find(|item| item.name() == sym::Item)
    else {
        return;
    };
    if !matches!(ty.kind(), TyKind::Adt(..)) {
        return;
    }
    // What is no iterator has no item to normalize to.
    let projection = Ty::new_projection(tcx, IsRigid::No, item.def_id, [ty]);
    if let Ok(normalized) =
        tcx.try_normalize_erasing_regions(typing_env, Unnormalized::new_wip(projection))
        && normalized != projection
    {
        sites_in(
            tcx,
            normalized,
            holding,
            &mut vec![CrossingStep::Item],
            found,
        );
    }
}

/// Whether the parameter `param` of `def_id` takes an index or a range of them, as a type the
/// call chooses: it is bound by `SliceIndex`, or by `RangeBounds` of `usize`.
fn takes_index<'tcx>(tcx: TyCtxt<'tcx>, def_id: DefId, param: Ty<'tcx>) -> bool {
    let clauses = tcx.clauses_of(def_id).instantiate_identity(tcx).clauses;
    clauses.into_iter().any(
        |clause| match clause.skip_normalization().kind().skip_binder() {
            ClauseKind::Trait(predicate) if predicate.self_ty() == param => {
                let path = std_key(tcx, predicate.def_id());
                path == "core::slice::index::SliceIndex"
                    || (path == "core::ops::range::RangeBounds"
                        && predicate
                            .trait_ref
                            .args
                            .types()
                            .nth(1)
                            .is_some_and(|bound| {
                                matches!(bound.kind(), TyKind::Uint(UintTy::Usize))
                            }))
            }
            _ => false,
        },
    )
}

/// The integers of the signature of the standard function `def_id` that cross, for a program
/// holding them as `holding`.
fn signature_sites(tcx: TyCtxt<'_>, def_id: DefId, holding: IntegerHolding) -> IntegerSites {
    let typing_env = TypingEnv::post_analysis(tcx, def_id);
    let signature = tcx.instantiate_bound_regions_with_erased(
        tcx.fn_sig(def_id)
            .instantiate_identity()
            .skip_normalization(),
    );
    let params = signature
        .inputs()
        .iter()
        .map(|input| {
            let mut found = Vec::new();
            sites_in(tcx, *input, holding, &mut Vec::new(), &mut found);
            if let TyKind::Param(_) = input.kind() {
                closure_sites(tcx, def_id, *input, holding, &mut found);
            }
            found
        })
        .collect();
    let indices = signature
        .inputs()
        .iter()
        .enumerate()
        // An index is a `usize`, which crosses only where `usize` is a bigint.
        .filter(|(_, input)| {
            holding.crosses(IntType::Usize)
                && matches!(input.kind(), TyKind::Param(_))
                && takes_index(tcx, def_id, **input)
        })
        .map(|(index, _)| index)
        .collect();
    let mut output = Vec::new();
    sites_in(
        tcx,
        signature.output(),
        holding,
        &mut Vec::new(),
        &mut output,
    );
    item_sites(tcx, typing_env, signature.output(), holding, &mut output);
    IntegerSites {
        params,
        output,
        indices,
    }
}

/// Where an index of the IR type `ty` holds pointer-sized integers: it is one, or a range of
/// them, behind any shared references.
fn index_sites(ty: &Type) -> Vec<IntegerSite> {
    let mut steps = Vec::new();
    let mut current = ty;
    while let Type::Reference {
        mutable: false,
        pointee,
    } = current
    {
        steps.push(CrossingStep::Deref);
        current = pointee;
    }
    match current {
        Type::Int(IntType::Usize) => vec![IntegerSite {
            steps,
            int: IntType::Usize,
        }],
        Type::Std(
            StdType::Range
            | StdType::RangeInclusive
            | StdType::RangeFrom
            | StdType::RangeTo
            | StdType::RangeToInclusive,
            parts,
        ) if parts.first() == Some(&Type::Int(IntType::Usize)) => {
            steps.push(CrossingStep::Range);
            vec![IntegerSite {
                steps,
                int: IntType::Usize,
            }]
        }
        _ => Vec::new(),
    }
}

impl<'tcx> Resolver<'tcx> {
    /// Notes where the standard function `def_id`, which a call reaches as `callee`, has
    /// integers of its own that the program holds otherwise than the runtime.
    pub(in crate::resolve) fn note_integer_sites(&self, callee: StdCallee, def_id: DefId) {
        let holding = self.translation.integers();
        if holding == IntegerHolding::Exact || self.integer_sites.borrow().contains_key(&callee) {
            return;
        }
        let sites = signature_sites(self.tcx, def_id, holding);
        self.integer_sites.borrow_mut().insert(callee, sites);
    }

    /// `expression`, a call of `def_id`, with each integer of a standard function's own
    /// signature that the program holds otherwise crossing between the program's and the
    /// runtime's: its arguments into the runtime, and what it gives back out of it.
    pub(in crate::resolve) fn crossing_integers(
        &self,
        expression: Expression,
        def_id: DefId,
    ) -> Expression {
        let callee = match &expression.kind {
            ExpressionKind::Call { call, .. } => match &call.item {
                // An integer's own functions and the conversions between integers are the
                // namespace of each type, which takes and gives each as the program holds it. A
                // float's are the runtime's, and `to_bits` gives a `u64` the runtime holds.
                CallItem::Std(StdItem::Num(
                    NumFunction::Method(Numeric::Int(_), _)
                    | NumFunction::Ascii(_)
                    | NumFunction::From
                    | NumFunction::TryFrom
                    | NumFunction::TryInto,
                )) => return expression,
                CallItem::TraitMethod {
                    method: TraitMethodId::Std(method),
                    ..
                } if matches!(
                    method.method,
                    StdTraitMethodName::From
                        | StdTraitMethodName::Into
                        | StdTraitMethodName::TryFrom
                        | StdTraitMethodName::TryInto
                ) =>
                {
                    return expression;
                }
                CallItem::Std(item) => StdCallee::Item(*item),
                CallItem::TraitMethod {
                    method: TraitMethodId::Std(method),
                    ..
                } => StdCallee::TraitMethod(*method),
                CallItem::Function(_)
                | CallItem::TraitMethod {
                    method: TraitMethodId::User(_),
                    ..
                }
                | CallItem::Host(_) => return expression,
            },
            _ => return expression,
        };
        self.note_integer_sites(callee, def_id);
        let Some(sites) = self.integer_sites.borrow().get(&callee).cloned() else {
            return expression;
        };
        if sites.is_empty() {
            return expression;
        }
        let Expression { mut kind, ty, span } = expression;
        if let ExpressionKind::Call { arguments, .. } = &mut kind {
            *arguments = std::mem::take(arguments)
                .into_iter()
                .enumerate()
                .map(|(index, argument)| {
                    // A range of bounds a record gives is the runtime's range of numbers
                    // once the back end makes it one.
                    let of_bounds = matches!(
                        argument.kind,
                        ExpressionKind::Coerce {
                            kind: CoercionKind::RangeBounds { .. },
                            ..
                        }
                    );
                    let by_type = if sites.indices.contains(&index) && !of_bounds {
                        index_sites(&argument.ty)
                    } else {
                        Vec::new()
                    };
                    (index, argument, by_type)
                })
                .map(|(index, argument, by_type)| match sites.params.get(index) {
                    _ if !by_type.is_empty() => Expression {
                        ty: argument.ty.clone(),
                        span: argument.span,
                        kind: ExpressionKind::IntegerCrossing {
                            value: Box::new(argument),
                            sites: by_type,
                            crossing: Crossing::IntoRuntime,
                        },
                    },
                    Some(own) if !own.is_empty() => Expression {
                        ty: argument.ty.clone(),
                        span: argument.span,
                        kind: ExpressionKind::IntegerCrossing {
                            value: Box::new(argument),
                            sites: own.clone(),
                            crossing: Crossing::IntoRuntime,
                        },
                    },
                    Some(_) | None => argument,
                })
                .collect();
        }
        let call = Expression {
            kind,
            ty: ty.clone(),
            span,
        };
        if sites.output.is_empty() {
            return call;
        }
        Expression {
            kind: ExpressionKind::IntegerCrossing {
                value: Box::new(call),
                sites: sites.output,
                crossing: Crossing::OutOfRuntime,
            },
            ty,
            span,
        }
    }
}
