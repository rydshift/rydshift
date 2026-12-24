//! What the proxies of a generic island function call: for each method a proxy forwards, a
//! closure that calls the program's implementation of it, resolved as any call of the method
//! through the function's bound is, on the slot's type, a parameter or a projection
//! (`docs/whitepaper/generic-islands.md`).

use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::{self, AssocKind, GenericArgsRef, Ty};
use rustc_span::{Span, Symbol};
use rydshift_ir::body::Body;
use rydshift_ir::expression::{Expression, ExpressionKind, Literal};
use rydshift_ir::island::classification::crossing::{Access, Borrowed};
use rydshift_ir::island::classification::proxies::{
    Answered, Handed, Place, Receiver, ReferenceIn,
};
use rydshift_ir::island::home::{FixedParameter, Proxied, ProxiedMethod, SlotCopy};
use rydshift_ir::types::Ty as IrTy;
use rydshift_ir::types::{CallerTracking, Captures, Cloning, Type};

use super::super::Resolver;
use super::super::body::BodyResolver;
use super::super::classify::crossing::proxies::slots::slots;
use super::super::classify::crossing::proxies::values::parameters::{
    forwarded_arguments, forwarded_objects,
};
use super::super::classify::crossing::std_type_of;
use super::values::CallingClosure;
use rydshift_ir::std_item::StdType;

/// The type of `called` as a function the program's code is handed, where it is a closure.
fn closure_type<'tcx>(
    body: &BodyResolver<'_, 'tcx>,
    called: &CallingClosure<'tcx>,
    span: Span,
) -> Option<Type> {
    let ExpressionKind::Closure { params, .. } = &called.closure else {
        return None;
    };
    Some(Type::Function {
        params: params.iter().map(|param| param.ty.clone()).collect(),
        output: IrTy::new(body.ty(called.output, span)),
        captures: Captures::None,
        cloning: Cloning::Shares,
        caller: CallerTracking::Own,
    })
}

/// What the proxies of `def`, a generic island function, call, with where the locals of those
/// calls are declared, or nothing where it is not generic: each method of `forwarded`, by its
/// ordinal, in the order the island numbers them. A function the classification proxied has every
/// method it forwards.
pub(in crate::resolve) fn proxied<'tcx>(
    resolver: &Resolver<'tcx>,
    def: LocalDefId,
    forwarded: &[u32],
) -> Option<(Box<Body>, Box<Proxied>)> {
    let tcx = resolver.tcx;
    let span = tcx.def_span(def);
    let (thir, _) = tcx.thir_body(def).ok()?;
    let thir = thir.borrow();
    let mut body = BodyResolver::new(resolver, &thir, def.to_def_id());
    let proxied = body.proxied(def, None, forwarded)?;
    let unit = Expression {
        kind: ExpressionKind::Literal(Literal::Unit),
        ty: Type::Unit,
        span: resolver.span(span),
    };
    // What each forwarding closure moves is recorded with the body's locals it declares.
    let calls: Vec<&Expression> = proxied.calls().collect();
    let body = body.finish_reaching(&[], unit, &calls);
    Some((Box::new(body), proxied))
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// What the proxies of `def` call, at `at` where that is an instance at the function's
    /// constants alone, with every local those calls declare declared in this body.
    pub(in crate::resolve) fn proxied(
        &mut self,
        def: LocalDefId,
        at: Option<GenericArgsRef<'tcx>>,
        forwarded: &[u32],
    ) -> Option<Box<Proxied>> {
        let body = self;
        let resolver = body.resolver;
        let tcx = resolver.tcx;
        let span = tcx.def_span(def);
        let found = match slots(tcx, def, at) {
            Ok(found) => found,
            Err(reason) => {
                resolver.error(
                    span,
                    format!(
                        "rydshift: an island function chosen for its proxies has none, as {reason}"
                    ),
                );
                return None;
            }
        };
        if found.slots.is_empty() {
            return None;
        }
        let every = found.methods(tcx);
        let home = found.bounds(tcx);
        let place_of = |ty: Ty<'tcx>| found.place(tcx, found.settle(tcx, ty));
        let mut methods = Vec::new();
        for ordinal in forwarded {
            let Some(method) = every.iter().find(|method| method.ordinal == *ordinal) else {
                resolver.error(
                    span,
                    "rydshift: an island function's proxy forwards a method its slots do not have",
                );
                return None;
            };
            let trait_ref = tcx.instantiate_bound_regions_with_erased(method.trait_ref);
            // The method's own type parameters are the island values its classification named.
            let Some(own) =
                forwarded_arguments(tcx, method.method, trait_ref.args, &home, |clause| {
                    found.settle(tcx, clause)
                })
            else {
                resolver.error(
                span,
                "rydshift: an island function's proxy forwards a generic method whose island values the crate was not analysed with; this is a bug in rydshift",
            );
                return None;
            };
            let island_values: Vec<Ty<'tcx>> = own
                .iter()
                .filter_map(|argument| argument.as_type())
                .collect();
            let arguments = tcx.mk_args_from_iter(trait_ref.args.iter().chain(own.iter().copied()));
            // Each reference to a trait object it takes is to an island value, found as the
            // classification found it: on the method's own parameters.
            let identity = ty::GenericArgs::identity_for_item(tcx, method.method);
            let named = tcx.mk_args_from_iter(
                trait_ref
                    .args
                    .iter()
                    .chain(identity.iter().skip(trait_ref.args.len())),
            );
            let unsettled = tcx.instantiate_bound_regions_with_erased(
                found.settle(
                    tcx,
                    tcx.fn_sig(method.method)
                        .instantiate(tcx, named)
                        .skip_normalization(),
                ),
            );
            let Some(objects) = forwarded_objects(tcx, method.method, unsettled.inputs(), &home)
            else {
                resolver.error(
                span,
                "rydshift: an island function's proxy forwards a method taking a trait object whose island value the crate was not analysed with; this is a bug in rydshift",
            );
                return None;
            };
            // A function trait's method is a call of the program's function, with each argument of
            // its tuple taken as the proxy hands it, one by one.
            let through = tcx
                .trait_of_assoc(method.method)
                .and_then(|trait_id| body.fn_trait(trait_id));
            let (called, call_ty) = match through {
                Some(through) => {
                    let Some(found) =
                        body.calling_function(span, method.method, arguments, through)
                    else {
                        resolver.error(
                        span,
                        "rydshift: an island function's proxy forwards a function trait's method that takes no tuple of arguments; this is a bug in rydshift",
                    );
                        return None;
                    };
                    found
                }
                // The island makes the call, from code the program does not see, so a
                // `#[track_caller]` method is handed the site of the island function.
                None => {
                    let caller = body.call_caller(method.method, arguments, span);
                    let called =
                        body.coercing_closure(span, method.method, arguments, caller, &objects);
                    let Some(ty) = closure_type(body, &called, span) else {
                        resolver.error(
                        span,
                        "rydshift: an island function's proxy forwards to what is not a closure; this is a bug in rydshift",
                    );
                        return None;
                    };
                    (called, ty)
                }
            };
            let inputs = called
                .inputs
                .iter()
                .enumerate()
                .map(|(index, input)| {
                    if let Some(place) = objects.iter().position(|(at, _)| *at == index)
                        && let Some((_, value)) = objects.get(place)
                        && let ty::Ref(_, _, mutability) = input.kind()
                    {
                        let access = if mutability.is_mut() {
                            Access::Mutable
                        } else {
                            Access::Shared
                        };
                        let source = Ty::new_ref(tcx, tcx.lifetimes.re_erased, *value, *mutability);
                        let parameter = island_values.len().saturating_add(place);
                        return (
                            body.ty(source, span),
                            Handed::IslandValue {
                                parameter,
                                access,
                                replaced: false,
                            },
                        );
                    }
                    let (held, access) = match input.kind() {
                        ty::Ref(_, held, mutability) if mutability.is_mut() => {
                            (*held, Access::Mutable)
                        }
                        ty::Ref(_, held, _) => (*held, Access::Shared),
                        _ => (*input, Access::Moved),
                    };
                    let island_value = island_values.iter().position(|value| *value == held);
                    let formatter = access == Access::Mutable
                        && std_type_of(tcx, held) == Some(StdType::Formatter);
                    let handed = match (place_of(held), found.holds(tcx, *input), access) {
                        _ if formatter => Handed::Formatter,
                        _ if let Some(parameter) = island_value => Handed::IslandValue {
                            parameter,
                            access,
                            replaced: access == Access::Mutable,
                        },
                        (Some(slot), _, _) => Handed::Proxy { slot, access },
                        // A value the island keeps reaches the program by its handle.
                        _ if let ty::Adt(adt, _) = held.kind()
                            && resolver.stays_in_island(adt.did()) =>
                        {
                            Handed::Kept {
                                access,
                                replaced: access == Access::Mutable
                                    && held.is_sized(tcx, body.typing_env),
                            }
                        }
                        (None, _, Access::Mutable) => Handed::Changed(match held.kind() {
                            ty::Str => Place::Text,
                            // Each buffer is lent with its bytes, and what it views among them comes
                            // back.
                            ty::Slice(element)
                                if std_type_of(tcx, *element) == Some(StdType::IoSliceMut) =>
                            {
                                Place::IoSlices
                            }
                            ty::Slice(_) => Place::Elements,
                            _ => Place::Whole,
                        }),
                        (None, false, Access::Shared)
                            if resolver.lends_place(held, body.typing_env) =>
                        {
                            Handed::Placed
                        }
                        (None, false, Access::Moved | Access::Copied)
                            if resolver.moves_placed(held) =>
                        {
                            Handed::Addressed { access }
                        }
                        (None, false, _) => Handed::Encoded { access },
                        (None, true, Access::Moved | Access::Copied) => Handed::Given,
                        (None, true, Access::Shared) => Handed::Lent,
                    };
                    (body.ty(*input, span), handed)
                })
                .collect();
            // A reference to a value of a slot, or one an option holds.
            let (referred, within) = match called.output.kind() {
                ty::Adt(_, arguments)
                    if std_type_of(tcx, called.output) == Some(StdType::Option) =>
                {
                    (arguments.types().next(), ReferenceIn::Option)
                }
                _ => (Some(called.output), ReferenceIn::Answer),
            };
            let referenced = match referred.map(|referred| referred.kind()) {
                Some(ty::Ref(region, held, mutability)) if !region.is_static() => place_of(*held)
                    .map(|slot| Answered::Referenced {
                        slot,
                        borrowed: if mutability.is_mut() {
                            Borrowed::Mutable
                        } else {
                            Borrowed::Shared
                        },
                        within,
                    }),
                Some(_) | None => None,
            };
            let answered = match (
                island_values
                    .iter()
                    .position(|value| *value == called.output),
                place_of(called.output),
            ) {
                (Some(parameter), _) => Answered::IslandValue { parameter },
                (None, Some(slot)) => Answered::Proxy { slot },
                (None, None) => referenced.unwrap_or(Answered::Decoded),
            };
            let receiver = match tcx.associated_item(method.method).kind {
                AssocKind::Fn { has_self: true, .. } => Receiver::Taken,
                AssocKind::Fn {
                    has_self: false, ..
                }
                | AssocKind::Const { .. }
                | AssocKind::Type { .. } => Receiver::None,
            };
            methods.push(ProxiedMethod {
                slot: method.slot,
                receiver,
                call: Expression {
                    kind: called.closure,
                    ty: call_ty,
                    span: resolver.span(span),
                },
                inputs,
                output: body.ty(called.output, span),
                answered,
            });
        }
        let slot_tys = found
            .slots
            .iter()
            .map(|slot| body.ty(slot.ty, span))
            .collect();
        let generics = tcx.generics_of(def);
        let mut fixed: Vec<FixedParameter> = found
            .fixed_parameters()
            .filter_map(|(index, ty)| {
                let parameter = generics.param_at(usize::try_from(index).ok()?, tcx);
                let Type::Parameter(parameter) =
                    body.ty(Ty::new_param(tcx, parameter.index, parameter.name), span)
                else {
                    return None;
                };
                Some(FixedParameter {
                    parameter,
                    ty: body.ty(ty, span),
                })
            })
            .collect();
        fixed.sort_by_key(|fixed| fixed.parameter.index);
        let mut copies = Vec::new();
        let mut replaces = Vec::new();
        let replace = tcx.get_diagnostic_item(Symbol::intern("mem_replace"));
        for (place, slot) in found.slots.iter().enumerate() {
            copies.push(slot.copied.then(|| SlotCopy {
                copy: body.copying_closure(slot.ty, span),
                outlasts: found.outlasts(tcx, place),
            }));
            let Some(replace) = replace.filter(|_| slot.ty.is_sized(tcx, body.typing_env)) else {
                replaces.push(None);
                continue;
            };
            let arguments = tcx.mk_args(&[slot.ty.into()]);
            let called = body.coercing_closure(span, replace, arguments, None, &[]);
            replaces.push(closure_type(body, &called, span).map(|ty| Expression {
                kind: called.closure,
                ty,
                span: resolver.span(span),
            }));
        }
        Some(Box::new(Proxied {
            slots: slot_tys,
            copies,
            replaces,
            methods,
            fixed,
        }))
    }
}
