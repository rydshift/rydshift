//! rustc types to IR types.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, FloatTy, IntTy, Ty, TyKind, TypeVisitableExt, TypingEnv, UintTy};
use rustc_span::{Span, kw};
use rydshift_ir::call::ConstArgument;
use rydshift_ir::call::TraitId;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::generics::{GenericParamId, TraitRef};
use rydshift_ir::host::HostType;
use rydshift_ir::host::swift::SwiftHostType;
use rydshift_ir::need::Need;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::{
    ArrayLength, AssociatedTypeId, CallerTracking, Captures, Cloning, FloatType, IntType,
    StdAssociatedType, TraitObject, Type,
};

use super::Resolver;
use super::items::associated_type_id;
use super::selection::select_impl;

mod projected;
mod std_adt;

impl<'tcx> Resolver<'tcx> {
    /// The const arguments `def_id` declares itself, of `arguments`: what a method called
    /// through a record is handed, the record holding those of its trait.
    pub(in crate::resolve) fn own_const_arguments(
        &self,
        def_id: DefId,
        arguments: ty::GenericArgsRef<'tcx>,
        span: Span,
    ) -> Vec<ConstArgument> {
        let parents = self.tcx.generics_of(def_id).parent_count;
        self.const_arguments(
            self.tcx.mk_args_from_iter(arguments.iter().skip(parents)),
            span,
        )
    }

    pub(in crate::resolve) fn const_arguments(
        &self,
        arguments: ty::GenericArgsRef<'tcx>,
        span: Span,
    ) -> Vec<ConstArgument> {
        arguments
            .iter()
            .filter_map(|argument| argument.as_const())
            .filter_map(|constant| match constant.kind() {
                ty::ConstKind::Param(parameter) => Some(ConstArgument::Parameter(GenericParamId {
                    index: parameter.index,
                    name: parameter.name.to_string(),
                    is_self: false,
                })),
                _ => constant
                    .try_to_value()
                    .and_then(|value| {
                        if let Some(leaf) = value.try_to_leaf() {
                            let literal = super::literals::scalar_literal(leaf, value.ty)?;
                            return Some(ConstArgument::Value {
                                value: literal,
                                ty: self.resolve_type(value.ty, span),
                            });
                        }
                        self.built_const(value, span).map(|built| ConstArgument::Built {
                            expression: Box::new(built),
                            key: constant.to_string(),
                        })
                    })
                    .or_else(|| {
                        self.error(
                            span,
                            format!(
                                "rydshift: the const argument `{constant}` is not a scalar, nor a struct, an enum, a tuple or an array of the crate's made of them"
                            ),
                        );
                        None
                    }),
            })
            .collect()
    }

    /// A const value made of parts, as the expression that builds it: a struct or an enum of the
    /// crate with no destructor, a tuple or an array, of such values and of scalars.
    fn built_const(&self, value: ty::Value<'tcx>, span: Span) -> Option<Expression> {
        let part = |constant: &ty::Const<'tcx>| {
            let value = constant.try_to_value()?;
            match value.try_to_leaf() {
                Some(leaf) => Some(Expression {
                    kind: ExpressionKind::Literal(super::literals::scalar_literal(leaf, value.ty)?),
                    ty: self.resolve_type(value.ty, span),
                    span: self.span(span),
                }),
                None => self.built_const(value, span),
            }
        };
        let kind = match value.ty.kind() {
            TyKind::Adt(adt, _) if self.is_user(adt.did()) && !adt.has_dtor(self.tcx) => {
                let destructured = value.destructure_adt_const();
                let fields = destructured
                    .fields
                    .iter()
                    .enumerate()
                    .map(|(index, constant)| Some((index, part(constant)?)))
                    .collect::<Option<Vec<_>>>()?;
                ExpressionKind::Adt {
                    symbol: self.symbol_of(adt.did())?,
                    variant: destructured.variant.as_usize(),
                    destructor: Vec::new(),
                    fields,
                    base: None,
                    copied_base_fields: Vec::new(),
                    bound_parts: Vec::new(),
                }
            }
            TyKind::Tuple(_) => ExpressionKind::Tuple(
                value
                    .try_to_branch()?
                    .iter()
                    .map(part)
                    .collect::<Option<_>>()?,
            ),
            TyKind::Array(..) => ExpressionKind::Array(
                value
                    .try_to_branch()?
                    .iter()
                    .map(part)
                    .collect::<Option<_>>()?,
            ),
            _ => return None,
        };
        Some(Expression {
            kind,
            ty: self.resolve_type(value.ty, span),
            span: self.span(span),
        })
    }

    /// The IR type of `ty`. `span` is where an unsupported type is reported.
    #[track_caller]
    pub fn resolve_type(&self, ty: Ty<'tcx>, span: Span) -> Type {
        // What only the platform knows stays opaque: Swift names it by its protocols.
        if let Some(protocols) = self.platform_alias(ty) {
            return Type::Host(Box::new(HostType::Swift(SwiftHostType::Opaque {
                protocols,
            })));
        }
        if let TyKind::Alias(_, alias) = ty.kind()
            && let Some(opaque) = alias.kind.try_to_opaque()
        {
            let revealed = self
                .tcx
                .type_of(opaque)
                .instantiate(self.tcx, alias.args)
                .skip_normalization();
            if revealed != ty {
                return self.resolve_type(revealed, span);
            }
        }
        match ty.kind() {
            TyKind::Bool => Type::Bool,
            TyKind::Char => Type::Char,
            TyKind::Str => Type::Str,
            TyKind::Never => Type::Never,
            TyKind::Int(int) => Type::Int(match int {
                IntTy::I8 => IntType::I8,
                IntTy::I16 => IntType::I16,
                IntTy::I32 => IntType::I32,
                IntTy::I64 => IntType::I64,
                IntTy::I128 => IntType::I128,
                IntTy::Isize => IntType::Isize,
            }),
            TyKind::Uint(uint) => Type::Int(match uint {
                UintTy::U8 => IntType::U8,
                UintTy::U16 => IntType::U16,
                UintTy::U32 => IntType::U32,
                UintTy::U64 => IntType::U64,
                UintTy::U128 => IntType::U128,
                UintTy::Usize => IntType::Usize,
            }),
            TyKind::Float(FloatTy::F32) => Type::Float(FloatType::F32),
            TyKind::Float(FloatTy::F64) => Type::Float(FloatType::F64),
            TyKind::Param(param) => Type::Parameter(GenericParamId {
                index: param.index,
                name: param.name.to_string(),
                is_self: param.name == kw::SelfUpper,
            }),
            TyKind::Ref(_, pointee, mutability) => Type::Reference {
                mutable: mutability.is_mut(),
                pointee: Box::new(self.resolve_type(*pointee, span)),
            },
            TyKind::RawPtr(..) => {
                self.need(span, Need::RawPointer);
                Type::Never
            }
            TyKind::Tuple(fields) if fields.is_empty() => Type::Unit,
            TyKind::Tuple(fields) => Type::Tuple(
                fields
                    .iter()
                    .map(|field| self.resolve_type(field, span))
                    .collect(),
            ),
            TyKind::Array(element, length) => match length.kind() {
                ty::ConstKind::Param(param) => Type::Array {
                    element: Box::new(self.resolve_type(*element, span)),
                    length: ArrayLength::Parameter(GenericParamId {
                        index: param.index,
                        name: param.name.to_string(),
                        is_self: false,
                    }),
                },
                _ => match length.try_to_target_usize(self.tcx) {
                    Some(length) => Type::Array {
                        element: Box::new(self.resolve_type(*element, span)),
                        length: ArrayLength::Constant(length),
                    },
                    None => self.unresolved_type(ty, span),
                },
            },
            TyKind::Slice(element) => Type::Slice(Box::new(self.resolve_type(*element, span))),
            TyKind::FnDef(..) | TyKind::FnPtr(..) => {
                let signature = self
                    .tcx
                    .instantiate_bound_regions_with_erased(ty.fn_sig(self.tcx));
                let caller = if let TyKind::FnDef(definition, ..) = ty.kind()
                    && self.tracks(*definition)
                {
                    CallerTracking::Tracked
                } else {
                    CallerTracking::Own
                };
                Type::Function {
                    params: signature
                        .inputs()
                        .iter()
                        .map(|input| self.resolve_type(*input, span))
                        .collect(),
                    output: Box::new(self.resolve_type(signature.output(), span)),
                    captures: Captures::None,
                    cloning: Cloning::Shares,
                    caller,
                }
            }
            TyKind::Closure(definition, closure_args) => {
                let signature = self
                    .tcx
                    .instantiate_bound_regions_with_erased(closure_args.as_closure().sig());
                let inputs = signature
                    .inputs()
                    .first()
                    .and_then(|tuple| tuple.opt_tuple_fields())
                    .map_or(signature.inputs(), |fields| fields.as_slice());
                // What it captured by value and that has a destructor is its own to drop.
                let typing_env = self.typing_env();
                let owned: Vec<Type> = closure_args
                    .as_closure()
                    .upvar_tys()
                    .iter()
                    .filter(|captured| captured.needs_drop(self.tcx, typing_env))
                    .map(|captured| self.resolve_type(captured, span))
                    .collect();
                Type::Function {
                    params: inputs
                        .iter()
                        .map(|input| self.resolve_type(*input, span))
                        .collect(),
                    output: Box::new(self.resolve_type(signature.output(), span)),
                    captures: if owned.is_empty() {
                        Captures::None
                    } else {
                        Captures::Owned(owned)
                    },
                    cloning: self.closure_cloning(ty, *definition, closure_args.as_closure()),
                    caller: self.caller_tracking(*definition),
                }
            }
            TyKind::Coroutine(definition, coroutine_args) => {
                let mut arguments =
                    vec![self.resolve_type(coroutine_args.as_coroutine().return_ty(), span)];
                // What it captured and what it keeps from one suspension to the next is its own
                // to drop, where that has a destructor.
                let typing_env = self.typing_env();
                let captured = coroutine_args.as_coroutine().upvar_tys().iter();
                let kept = self
                    .tcx
                    .mir_coroutine_witnesses(*definition)
                    .into_iter()
                    .flat_map(|witness| &witness.field_tys)
                    .map(|field| {
                        ty::EarlyBinder::bind(self.tcx, field.ty)
                            .instantiate(self.tcx, coroutine_args)
                            .skip_normalization()
                    });
                for held in captured.chain(kept) {
                    let held = self.tcx.erase_and_anonymize_regions(held);
                    if held.needs_drop(self.tcx, typing_env) {
                        let held = self.resolve_type(held, span);
                        if !arguments.get(1..).unwrap_or_default().contains(&held) {
                            arguments.push(held);
                        }
                    }
                }
                Type::Std(StdType::Future, arguments)
            }
            TyKind::Dynamic(predicates, ..) => {
                // An object of auto traits alone has nothing to call: it is named by the first.
                let Some(principal) = predicates.principal() else {
                    return predicates
                        .auto_traits()
                        .next()
                        .and_then(|auto| StdTrait::parse(&super::paths::std_path(self.tcx, auto)))
                        .map_or_else(
                            || self.unresolved_type(ty, span),
                            |auto| {
                                Type::TraitObject(Box::new(TraitObject {
                                    trait_id: TraitId::Std(auto),
                                    arguments: Vec::new(),
                                    associated: Vec::new(),
                                }))
                            },
                        );
                };
                let principal = self.tcx.instantiate_bound_regions_with_erased(principal);
                if self
                    .tcx
                    .fn_trait_kind_from_def_id(principal.def_id)
                    .is_some()
                {
                    let params = principal
                        .args
                        .types()
                        .next()
                        .and_then(|tuple| tuple.opt_tuple_fields())
                        .map_or_else(Vec::new, |fields| {
                            fields
                                .iter()
                                .map(|field| self.resolve_type(field, span))
                                .collect()
                        });
                    let output = self
                        .tcx
                        .lang_items()
                        .fn_once_output()
                        .and_then(|output_id| {
                            predicates
                                .projection_bounds()
                                .map(|projection| {
                                    self.tcx.instantiate_bound_regions_with_erased(projection)
                                })
                                .find(|projection| projection.def_id == output_id)
                                .and_then(|projection| projection.term.as_type())
                        })
                        .map_or(Type::Never, |output| self.resolve_type(output, span));
                    Type::Function {
                        params,
                        output: Box::new(output),
                        captures: Captures::Unknown,
                        cloning: Cloning::Shares,
                        caller: CallerTracking::Own,
                    }
                } else {
                    let trait_id = if self.is_user(principal.def_id) {
                        self.symbol_of(principal.def_id).map(TraitId::User)
                    } else {
                        // A trait no record stands for has no vtable to make an object of.
                        StdTrait::parse(&super::paths::std_path(self.tcx, principal.def_id))
                            .filter(|trait_id| !trait_id.is_marker())
                            .map(TraitId::Std)
                    };
                    let Some(trait_id) = trait_id else {
                        return self.unresolved_type(ty, span);
                    };
                    let associated = predicates
                        .projection_bounds()
                        .filter_map(|projection| {
                            let projection =
                                self.tcx.instantiate_bound_regions_with_erased(projection);
                            Some((
                                associated_type_id(self, projection.def_id)?,
                                self.resolve_type(projection.term.as_type()?, span),
                            ))
                        })
                        .collect();
                    let arguments = principal
                        .args
                        .types()
                        .map(|argument| self.resolve_type(argument, span))
                        .collect();
                    Type::TraitObject(Box::new(TraitObject {
                        trait_id,
                        arguments,
                        associated,
                    }))
                }
            }
            TyKind::Adt(adt, args) if let Some(host) = self.host_type(adt.did(), args, span) => {
                host
            }
            TyKind::Adt(adt, args) if self.is_user(adt.did()) => {
                self.user_adt_type(*adt, args, ty, span)
            }
            TyKind::Adt(adt, args) if !self.is_user(adt.did()) => {
                self.std_adt_type(adt, args, ty, span)
            }
            // An alias of concrete types is normalized; one that names a parameter of the item it
            // is in stays a projection, as generic code names it, and so does one of a binder's
            // variables, which nothing has instantiated.
            TyKind::Alias(..)
                if !ty.has_param()
                    && !ty.has_escaping_bound_vars()
                    && let Ok(normalized) = self.tcx.try_normalize_erasing_regions(
                        TypingEnv::fully_monomorphized(),
                        ty::Unnormalized::new_wip(ty),
                    )
                    && normalized != ty =>
            {
                self.resolve_type(normalized, span)
            }
            TyKind::Alias(_, alias) => {
                let Some(associated_def) = alias.kind.try_to_projection() else {
                    return self.unresolved_type(ty, span);
                };
                let Some(trait_def) = self.tcx.trait_of_assoc(associated_def) else {
                    return self.unresolved_type(ty, span);
                };
                if self.resolving_iterator_try_fold()
                    && !self.is_user(trait_def)
                    && super::paths::std_path(self.tcx, trait_def) == "core::ops::try_trait::Try"
                    && let Ok(normalized) = self.tcx.try_normalize_erasing_regions(
                        self.typing_env(),
                        ty::Unnormalized::new_wip(ty),
                    )
                    && normalized != ty
                {
                    return self.resolve_type(normalized, span);
                }
                self.record_projection(ty);
                let trait_id = if self.is_user(trait_def) {
                    match self.symbol_of(trait_def) {
                        Some(symbol) => TraitId::User(symbol),
                        None => return self.unresolved_type(ty, span),
                    }
                } else {
                    let path = super::paths::std_path(self.tcx, trait_def);
                    match StdTrait::parse(&path) {
                        Some(trait_id) => TraitId::Std(trait_id),
                        None => return self.unresolved_type(ty, span),
                    }
                };
                let associated = if self.is_user(associated_def) {
                    match self.symbol_of(associated_def) {
                        Some(symbol) => AssociatedTypeId::User(symbol),
                        None => return self.unresolved_type(ty, span),
                    }
                } else {
                    match StdAssociatedType::parse(self.tcx.item_name(associated_def).as_str()) {
                        Some(associated) => AssociatedTypeId::Std(associated),
                        None => return self.unresolved_type(ty, span),
                    }
                };
                Type::Projection {
                    trait_ref: Box::new(TraitRef {
                        trait_id,
                        self_ty: alias
                            .args
                            .types()
                            .next()
                            .map_or(Type::Never, |self_ty| self.resolve_type(self_ty, span)),
                        arguments: alias
                            .args
                            .types()
                            .skip(1)
                            .map(|argument| self.resolve_type(argument, span))
                            .collect(),
                    }),
                    associated,
                }
            }
            _ => self.unresolved_type(ty, span),
        }
    }

    /// How a clone of the closure `definition`, of type `ty`, is made: from clones of what it
    /// holds where it is `Clone` and holds what a clone must copy, because it is not `Copy`
    /// or the closure may change it; and as the closure itself otherwise. A closure's kind
    /// follows what it is handed to, so whether it changes what it holds is read from its
    /// captures where they are known.
    fn closure_cloning(
        &self,
        ty: Ty<'tcx>,
        definition: DefId,
        closure: ty::ClosureArgs<ty::TyCtxt<'tcx>>,
    ) -> Cloning {
        let tcx = self.tcx;
        let typing_env = self.typing_env();
        let cloned = tcx.lang_items().clone_trait().is_some_and(|clone| {
            select_impl(tcx, typing_env, ty::TraitRef::new(tcx, clone, [ty])).is_some()
        });
        let copied = closure.upvar_tys().iter().all(|held| {
            tcx.type_is_copy_modulo_regions(typing_env, held) && held.is_freeze(tcx, typing_env)
        });
        let unchanged = match definition.as_local() {
            Some(local) => tcx
                .closure_captures(local)
                .iter()
                .all(|capture| !capture.mutability.is_mut()),
            None => closure.kind() == ty::ClosureKind::Fn,
        };
        if cloned && !(copied && unchanged) {
            Cloning::Remakes
        } else {
            Cloning::Shares
        }
    }

    #[track_caller]
    pub(super) fn unresolved_type(&self, ty: Ty<'tcx>, span: Span) -> Type {
        self.error(span, format!("rydshift: the type `{ty}` is not supported"));
        Type::Never
    }
}
