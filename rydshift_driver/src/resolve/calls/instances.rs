//! What picks the export of a generic island function reached at each instance translated code
//! makes of it: whether the identity of each type it is generic over, and the value of each
//! constant, are the instance's (`docs/whitepaper/generic-islands.md`).

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::ty::{
    self, EarlyBinder, GenericArg, GenericArgs, GenericArgsRef, Ty, TypeVisitableExt, TypingEnv,
    Unnormalized,
};
use rustc_span::Span;
use rydshift_ir::expression::{Expression, ExpressionKind, Literal};
use rydshift_ir::island::home::{Instance, Instances, IslandExport};
use rydshift_ir::island::select::InstanceEntry;
use rydshift_ir::operator::LogicalOp;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::Type;

use super::super::Resolver;
use super::super::body::BodyResolver;
use super::super::selection::std_trait_def;
use super::site::{CallOperands, CallSite};

/// The export of each instance of `def` that `exported` names by its place among those rustc makes
/// of it, with what picks it as the program runs.
pub(in crate::resolve) fn instances(
    resolver: &Resolver<'_>,
    def: LocalDefId,
    exported: &[InstanceEntry],
) -> Option<Instances> {
    let tcx = resolver.tcx;
    let span = tcx.def_span(def);
    let made = resolver.made_instances(def.to_def_id());
    let (thir, _) = tcx.thir_body(def).ok()?;
    let thir = thir.borrow();
    let mut body = BodyResolver::new(resolver, &thir, def.to_def_id());
    let signature = tcx.instantiate_bound_regions_with_erased(
        tcx.fn_sig(def).instantiate_identity().skip_normalization(),
    );
    let mut each = Vec::new();
    for exported in exported {
        let Some(made) = made.get(exported.place) else {
            resolver.error(
                span,
                "rydshift: an instance of an island function was chosen that the crate does not make; this is a bug in rydshift",
            );
            return None;
        };
        // An instance at its constants alone is picked by them, its types left to its proxies.
        let (at, proxied) = match &exported.forwarded {
            Some(forwarded) => {
                let at = constants_of(resolver, def, made.arguments);
                let Some(proxied) = body.proxied(def, Some(at), forwarded) else {
                    resolver.error(
                        span,
                        "rydshift: an instance of an island function chosen for its proxies has none; this is a bug in rydshift",
                    );
                    return None;
                };
                (at, Some(proxied))
            }
            None => (made.arguments, None),
        };
        each.push(Instance {
            identity: resolver.instance_identity(def.to_def_id(), made.arguments),
            condition: body.is_instance(def.to_def_id(), at, span)?,
            arguments: at.types().map(|ty| body.ty(ty, span)).collect(),
            params: signature
                .inputs()
                .iter()
                .map(|input| body.ty(at_instance(resolver, def, *input, at), span))
                .collect(),
            output: body.ty(at_instance(resolver, def, signature.output(), at), span),
            export: IslandExport {
                name: exported.entry.name.clone(),
                convention: exported.entry.convention,
                order: exported.entry.order.clone(),
                goes_home: exported.entry.goes_home.clone(),
                lent_text: exported.entry.lent_text,
                lent_values: exported.entry.lent_values,
                lent_layouts: exported.entry.lent_layouts.clone(),
            },
            proxied,
        });
    }
    let unit = Expression {
        kind: ExpressionKind::Literal(Literal::Unit),
        ty: Type::Unit,
        span: resolver.span(span),
    };
    // What each forwarding closure moves is recorded with the body's locals it declares.
    let reaching: Vec<&Expression> = each
        .iter()
        .flat_map(|instance| {
            std::iter::once(&instance.condition)
                .chain(instance.proxied.iter().flat_map(|proxied| proxied.calls()))
        })
        .collect();
    let body = body.finish_reaching(&[], unit, &reaching);
    Some(Instances { body, each })
}

/// The function's own parameters, each constant at its value in `arguments` and every other
/// parameter itself: the instance at its constants alone.
fn constants_of<'tcx>(
    resolver: &Resolver<'tcx>,
    def: LocalDefId,
    arguments: GenericArgsRef<'tcx>,
) -> GenericArgsRef<'tcx> {
    let tcx = resolver.tcx;
    let identity = GenericArgs::identity_for_item(tcx, def);
    tcx.mk_args_from_iter(identity.iter().zip(arguments.iter()).map(|(own, made)| {
        match own.as_const() {
            Some(_) => made,
            None => own,
        }
    }))
}

/// `ty`, of a function's own parameters, at `arguments`, those of an instance rustc made of it or
/// of one at its constants alone.
fn at_instance<'tcx>(
    resolver: &Resolver<'tcx>,
    def: LocalDefId,
    ty: Ty<'tcx>,
    arguments: GenericArgsRef<'tcx>,
) -> Ty<'tcx> {
    let tcx = resolver.tcx;
    let made = EarlyBinder::bind(tcx, ty)
        .instantiate(tcx, arguments)
        .skip_normalization();
    let env = if made.has_param() {
        TypingEnv::post_analysis(tcx, def)
    } else {
        TypingEnv::fully_monomorphized()
    };
    tcx.try_normalize_erasing_regions(env, Unnormalized::new_wip(made))
        .unwrap_or(made)
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// Whether the generic arguments `owner` runs at are `arguments`.
    fn is_instance(
        &mut self,
        owner: DefId,
        arguments: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Option<Expression> {
        let parameters = GenericArgs::identity_for_item(self.resolver.tcx, owner);
        let mut condition = Expression {
            kind: ExpressionKind::Literal(Literal::Bool(true)),
            ty: Type::Bool,
            span: self.resolver.span(span),
        };
        let mut compared = false;
        for (own, made) in parameters.iter().zip(arguments.iter()) {
            // Nothing tells two lifetimes apart, and a parameter left itself is whatever it is.
            if own.as_region().is_some() || own == made {
                continue;
            }
            let same = self.same_argument(own, made, span)?;
            condition = if compared {
                Expression {
                    ty: Type::Bool,
                    span: self.resolver.span(span),
                    kind: ExpressionKind::Logical {
                        op: LogicalOp::And,
                        lhs: Box::new(condition),
                        rhs: Box::new(same),
                    },
                }
            } else {
                same
            };
            compared = true;
        }
        Some(condition)
    }

    /// Whether the generic parameter `own` is at `made`: the identities of two types are equal, or
    /// the values of two constants are.
    fn same_argument(
        &mut self,
        own: GenericArg<'tcx>,
        made: GenericArg<'tcx>,
        span: Span,
    ) -> Option<Expression> {
        let tcx = self.resolver.tcx;
        if let (Some(own), Some(made)) = (own.as_type(), made.as_type()) {
            let identity = tcx
                .type_of(tcx.lang_items().type_id()?)
                .instantiate_identity()
                .skip_normalization();
            let own = self.identity_of(identity, own, span)?;
            let made = self.identity_of(identity, made, span)?;
            return self.equal(identity, own, made, span);
        }
        let (own, made) = (own.as_const()?, made.as_const()?);
        let ty::ConstKind::Param(parameter) = own.kind() else {
            return None;
        };
        let generics = tcx.generics_of(self.instanced_owner());
        let ty = tcx
            .type_of(generics.const_param(parameter, tcx).def_id)
            .instantiate_identity()
            .skip_normalization();
        let own = self.resolver.const_expression(own, span)?;
        let made = self.resolver.const_expression(made, span)?;
        self.equal(ty, own, made, span)
    }

    /// `TypeId::of::<ty>()`, whose type is `identity`.
    fn identity_of(&mut self, identity: Ty<'tcx>, ty: Ty<'tcx>, span: Span) -> Option<Expression> {
        let tcx = self.resolver.tcx;
        let of = tcx
            .inherent_impls(identity.ty_adt_def()?.did())
            .iter()
            .flat_map(|implementation| tcx.associated_item_def_ids(*implementation))
            .copied()
            .find(|item| {
                tcx.def_kind(*item) == DefKind::AssocFn && tcx.item_name(*item).as_str() == "of"
            })?;
        let site = CallSite {
            span,
            fn_span: span,
            output: identity,
            operands: Vec::new(),
            underlying: Vec::new(),
            thir: None,
        };
        Some(self.call_item(
            &site,
            of,
            tcx.mk_args(&[ty.into()]),
            CallOperands::Resolved(Vec::new()),
        ))
    }

    /// `left == right`, both of the type `ty`.
    fn equal(
        &mut self,
        ty: Ty<'tcx>,
        left: Expression,
        right: Expression,
        span: Span,
    ) -> Option<Expression> {
        let tcx = self.resolver.tcx;
        let compared = std_trait_def(tcx, StdTrait::PartialEq)?;
        let eq = tcx
            .associated_item_def_ids(compared)
            .iter()
            .copied()
            .find(|item| tcx.item_name(*item).as_str() == "eq")?;
        let borrowed = Ty::new_imm_ref(tcx, tcx.lifetimes.re_erased, ty);
        let site = CallSite {
            span,
            fn_span: span,
            output: tcx.types.bool,
            operands: vec![borrowed, borrowed],
            underlying: vec![ty, ty],
            thir: None,
        };
        let reference = self.ty(borrowed, span);
        let operands = [left, right]
            .into_iter()
            .map(|place| Expression {
                ty: reference.clone(),
                span: place.span,
                kind: ExpressionKind::Borrow {
                    mutable: false,
                    place: Box::new(place),
                },
            })
            .collect();
        Some(self.call_item(
            &site,
            eq,
            tcx.mk_args(&[ty.into(), ty.into()]),
            CallOperands::Resolved(operands),
        ))
    }
}
