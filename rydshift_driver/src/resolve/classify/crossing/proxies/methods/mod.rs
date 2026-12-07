//! What a proxy's impl of one trait holds: its associated types, each fixed by a bound or the
//! proxy of a slot, and each method it forwards, with its signature as the impl writes it and how
//! its values cross to the program's implementation.

use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, AssocKind, GenericArgs, PolyTraitRef, Region, Ty, TypeVisitableExt};
use rustc_span::Symbol;
use rydshift_ir::island::classification::crossing::Access;
use rydshift_ir::island::classification::homes::Safety;
use rydshift_ir::island::classification::proxies::{
    Arguments, Handed, IslandValueParameter, MentionedSlot, ProxyInput, ProxyMethod, ProxyOutput,
    Receiver,
};
use rydshift_ir::island::classification::refusals::{Unproxied, UnproxiedMethod};
use rydshift_ir::std_item::StdType;

use super::super::{Crosser, Refused, Walked, is_fmt_result};
use super::clauses::impl_arguments;
use super::slots::{SlotMethod, Slots};
use super::values::signature::{own_generics, stated_by_generics};
use super::{clauses_written, names, opaque_refused, opaque_return, printed};

mod defaults;

/// The type an impl of a slot's is for.
#[derive(Clone, Copy)]
pub(super) enum Implementing<'scope, 'tcx> {
    /// The slot's proxy, whose associated types the slot fixes or leaves to slots.
    Proxy,
    /// A type of no slot, each of whose associated types the bounds fix, and whose receiver
    /// crosses as any value does.
    Type {
        fixed: &'scope FxHashMap<DefId, Ty<'tcx>>,
    },
}

/// What a proxy's impl of a trait holds: its associated types and its methods.
type Forwarded = (Vec<(String, String)>, Vec<ProxyMethod>);

/// A forwarded method's signature as the impl writes it, and how each of its values crosses.
struct MethodParts {
    arguments: Arguments,
    lifetimes: Vec<String>,
    generics: String,
    where_clause: String,
    island_values: Vec<IslandValueParameter>,
    inputs: Vec<ProxyInput>,
    output: ProxyOutput,
    safety: Safety,
}

/// What the methods of one slot's impls are forwarded within.
pub(super) struct Forwarding<'scope, 'tcx> {
    pub(super) slots: &'scope Slots<'tcx>,
    /// The place of the slot whose proxy has the impls.
    pub(super) place: usize,
    /// Every method of every slot's proxy, in the order the island numbers them.
    pub(super) methods: &'scope [SlotMethod<'tcx>],
    /// The number the island calls the next method it forwards by.
    pub(super) index: &'scope mut u32,
    pub(super) walked: &'scope mut Walked,
}

/// Where a method's own type parameters are numbered, past every index a function's generics
/// use. A proxy's method and an island value's are apart, as the parameter of the one is the
/// root of the island values whose impls hold the other, and each names its own alike.
#[derive(Clone, Copy)]
pub(super) enum Numbered {
    /// A method of a proxy, whose parameters are apart from the function's slots.
    Proxy,
    /// A method of an island value's impl, apart from the parameters of the proxy's methods.
    IslandValue,
}

impl Numbered {
    /// What the method's own parameters' indices start past.
    fn offset(self) -> u32 {
        match self {
            Numbered::Proxy => 1 << 16,
            Numbered::IslandValue => 1 << 17,
        }
    }
}

/// The arguments the method `def` of `trait_ref` is instantiated at in a proxy's impl or an
/// island value's: the trait's, then each of the method's own lifetimes named apart from every
/// lifetime of the function's, and each of its own type parameters numbered apart from every
/// parameter of the function's, under its own name.
pub(super) fn method_args<'tcx>(
    tcx: ty::TyCtxt<'tcx>,
    def: DefId,
    trait_ref: ty::TraitRef<'tcx>,
    numbered: Numbered,
) -> (ty::GenericArgsRef<'tcx>, Vec<String>) {
    let mut lifetimes = Vec::new();
    let own = GenericArgs::identity_for_item(tcx, def)
        .iter()
        .skip(trait_ref.args.len())
        .map(
            |argument| match argument.as_region().map(|region| region.kind()) {
                None => match argument.as_type().map(|ty| *ty.kind()) {
                    Some(ty::Param(parameter)) => Ty::new_param(
                        tcx,
                        parameter.index.saturating_add(numbered.offset()),
                        parameter.name,
                    )
                    .into(),
                    _ => argument,
                },
                Some(ty::ReEarlyParam(parameter)) => {
                    let name = format!("'__rydshiftm{}", lifetimes.len());
                    let renamed = Region::new_early_param(
                        tcx,
                        ty::EarlyParamRegion {
                            index: parameter.index,
                            name: Symbol::intern(&name),
                        },
                    );
                    lifetimes.push(name);
                    renamed.into()
                }
                _ => argument,
            },
        )
        .collect::<Vec<_>>();
    (
        tcx.mk_args_from_iter(trait_ref.args.iter().chain(own)),
        lifetimes,
    )
}

impl<'tcx> Crosser<'_, 'tcx> {
    /// The associated types and methods of `trait_ref`, `required` settled, in the impl of the
    /// slot at `forwarding.place` for what `implementing` names.
    pub(super) fn forwarded(
        &mut self,
        trait_name: &str,
        (required, trait_ref): (PolyTraitRef<'tcx>, ty::TraitRef<'tcx>),
        implementing: Implementing<'_, 'tcx>,
        forwarding: &mut Forwarding<'_, 'tcx>,
    ) -> Result<Forwarded, Unproxied> {
        let tcx = self.tcx();
        let def = trait_ref.def_id;
        let slots = forwarding.slots;
        let mut associated = Vec::new();
        for item in tcx.associated_items(def).in_definition_order() {
            if let Some(method) = opaque_return(item) {
                return Err(opaque_refused(tcx, trait_name, method));
            }
            let name = item.name().to_string();
            match item.kind {
                AssocKind::Const { .. } => {
                    return Err(Unproxied::AssociatedConstant {
                        trait_name: trait_name.to_owned(),
                        name,
                    });
                }
                AssocKind::Type { .. } => {
                    let slot = slots.slots.get(forwarding.place);
                    let (fixed, free) = match implementing {
                        Implementing::Proxy => (
                            slot.and_then(|slot| slot.fixed.get(&item.def_id)),
                            slot.and_then(|slot| slot.free.get(&item.def_id)),
                        ),
                        Implementing::Type { fixed } => (fixed.get(&item.def_id), None),
                    };
                    let written = match (fixed, free) {
                        (Some(fixed), _) => slots.written(tcx, *fixed),
                        (None, Some(place)) => slots.proxy(*place),
                        // Every other associated type is a slot, but a generic one, which no
                        // proxy stands for.
                        (None, None) => {
                            return Err(Unproxied::GenericAssociatedType {
                                trait_name: trait_name.to_owned(),
                                name,
                            });
                        }
                    };
                    associated.push((name, written));
                }
                AssocKind::Fn { .. } => {}
            }
        }
        let mut methods = Vec::new();
        let place = forwarding.place;
        let own: &[SlotMethod<'tcx>] = forwarding.methods;
        for method in own
            .iter()
            .filter(|method| method.slot == place && method.trait_ref == required)
        {
            let item = tcx.associated_item(method.method);
            let name = item.name().to_string();
            let has_self = matches!(item.kind, AssocKind::Fn { has_self: true, .. });
            if self.left_to_default(method.method, trait_ref, slots) {
                continue;
            }
            let parts = self
                .forwarded_method(
                    method.method,
                    trait_ref,
                    (has_self, implementing),
                    forwarding,
                )
                .map_err(|why| Unproxied::Method {
                    trait_name: trait_name.to_owned(),
                    name: name.clone(),
                    why: Box::new(why),
                })?;
            methods.push(ProxyMethod {
                index: *forwarding.index,
                ordinal: method.ordinal,
                name,
                safety: parts.safety,
                lifetimes: parts.lifetimes,
                receiver: if has_self {
                    Receiver::Taken
                } else {
                    Receiver::None
                },
                arguments: parts.arguments,
                generics: parts.generics,
                where_clause: parts.where_clause,
                island_values: parts.island_values,
                inputs: parts.inputs,
                output: parts.output,
            });
            *forwarding.index = forwarding.index.saturating_add(1);
        }
        Ok((associated, methods))
    }

    /// The signature of the method `def` at `trait_ref`, as the impl writes it, and how each of
    /// its values crosses.
    fn forwarded_method(
        &mut self,
        def: DefId,
        trait_ref: ty::TraitRef<'tcx>,
        (has_self, implementing): (bool, Implementing<'_, 'tcx>),
        forwarding: &mut Forwarding<'_, 'tcx>,
    ) -> Result<MethodParts, UnproxiedMethod> {
        let tcx = self.tcx();
        let slots = forwarding.slots;
        if tcx.asyncness(def).is_async() {
            return Err(UnproxiedMethod::Async);
        }
        let (arguments, mut lifetimes) = method_args(tcx, def, trait_ref, Numbered::Proxy);
        let clauses: Vec<ty::Clause<'tcx>> = tcx
            .clauses_of(def)
            .instantiate_own(tcx, arguments)
            .map(|(clause, _)| slots.settle(tcx, clause.skip_normalization()))
            .collect();
        let own: Vec<ty::GenericArg<'tcx>> = arguments.iter().skip(trait_ref.args.len()).collect();
        let (generics, _) = own_generics(tcx, def, &own, &clauses);
        let written_clauses = clauses
            .iter()
            .map(|clause| slots.writing(tcx, *clause))
            .collect::<Vec<_>>();
        let (impls, left) = impl_arguments(tcx, def, &own, written_clauses)
            .map_err(|what| UnproxiedMethod::Unreadable { what })?;
        let left: Vec<ty::Clause<'tcx>> = left
            .into_iter()
            .filter(|clause| !stated_by_generics(tcx, *clause))
            .collect();
        let where_clause: Vec<String> = clauses_written(tcx, &left)
            .map_err(|what| UnproxiedMethod::Unreadable { what })?
            .iter()
            .map(|clause| impls.written(clause))
            .collect();
        let signature = slots.settle(
            tcx,
            tcx.fn_sig(def)
                .instantiate(tcx, arguments)
                .skip_normalization(),
        );
        // The method's own lifetimes, early bound, then those its signature binds, each named.
        let whole = signature.map_bound(|sig| Ty::new_tup(tcx, sig.inputs_and_output));
        let (bound, written) = split_binder(&slots.written(tcx, whole));
        lifetimes.extend(bound);
        let types: Vec<String> = split_tuple(&written)
            .iter()
            .map(|ty| impls.written(ty))
            .collect();
        let sig = tcx.instantiate_bound_regions_with_erased(signature);
        let Some((output_ty, declared)) = sig.inputs_and_output.split_last() else {
            return Err(UnproxiedMethod::Unreadable { what: printed(sig) });
        };
        // A function trait's method takes its arguments as one tuple, each field of which
        // crosses as an input of its own.
        let tupled = sig.abi() == rustc_abi::ExternAbi::RustCall;
        let (input_tys, input_texts): (Vec<Ty<'tcx>>, Vec<String>) =
            match (tupled, declared, types.as_slice()) {
                (false, _, _) => (declared.to_vec(), types.clone()),
                (true, [receiver, arguments], [receiver_text, arguments_text, ..])
                    if let ty::Tuple(fields) = arguments.kind() =>
                {
                    (
                        std::iter::once(*receiver).chain(fields.iter()).collect(),
                        std::iter::once(receiver_text.clone())
                            .chain(split_tuple(arguments_text))
                            .collect(),
                    )
                }
                (true, _, _) => return Err(UnproxiedMethod::Unreadable { what: printed(sig) }),
            };
        let island_values =
            self.island_values(def, &own, &clauses, &slots.bounds(tcx), &input_tys, |ty| {
                slots.written(tcx, ty)
            })?;
        let parameters: Vec<IslandValueParameter> = island_values
            .iter()
            .map(|value| {
                let mentioned = value
                    .mentioned
                    .iter()
                    .map(|ty| {
                        slots
                            .place(tcx, *ty)
                            .map(|slot| MentionedSlot {
                                ty: slots.written(tcx, *ty),
                                slot,
                            })
                            .ok_or_else(|| UnproxiedMethod::Mentions {
                                parameter: value.parameter.clone(),
                                bound: printed(*ty),
                            })
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let siblings = value
                    .siblings
                    .iter()
                    .map(|sibling| {
                        island_values
                            .iter()
                            .find(|other| other.ty == *sibling)
                            .map(|other| other.parameter.clone())
                            .ok_or_else(|| UnproxiedMethod::Mentions {
                                parameter: value.parameter.clone(),
                                bound: printed(*sibling),
                            })
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(IslandValueParameter {
                    parameter: value.parameter.clone(),
                    island_value: value.written.clone(),
                    mentioned,
                    siblings,
                })
            })
            .collect::<Result<_, UnproxiedMethod>>()?;
        let indices = slots.indices();
        let mut inputs = Vec::new();
        for (index, (ty, text)) in input_tys.iter().zip(&input_texts).enumerate() {
            let ty = &self.fixed(&island_values, *ty);
            let (held, access) = match ty.kind() {
                ty::Ref(_, held, mutability) if mutability.is_mut() => (*held, Access::Mutable),
                ty::Ref(_, held, _) => (*held, Access::Shared),
                _ => (*ty, Access::Moved),
            };
            if access == Access::Mutable && self.std_type(held) == Some(StdType::Formatter) {
                if !is_fmt_result(tcx, *output_ty) {
                    return Err(UnproxiedMethod::Parameter {
                        ty: Refused::of(*ty, None).within(*ty),
                    });
                }
                inputs.push(ProxyInput {
                    ty: text.clone(),
                    crossing: Handed::Formatter,
                });
                continue;
            }
            let island_value = island_values.iter().position(|value| value.ty == held);
            let crossing = match (island_value, slots.place(tcx, held)) {
                (Some(parameter), _) => Handed::IslandValue { parameter, access },
                (None, Some(slot)) => Handed::Proxy { slot, access },
                (None, None)
                    if index == 0 && has_self && matches!(implementing, Implementing::Proxy) =>
                {
                    return Err(UnproxiedMethod::Receiver { ty: printed(ty) });
                }
                // A value the island keeps reaches the program by its handle.
                (None, None) if self.handle(held, forwarding.walked) => Handed::Kept { access },
                (None, None) => {
                    // A value of a slot inside another crosses as its entry.
                    let entries = slots.as_entries(tcx, *ty);
                    let refused = |refused: Refused| UnproxiedMethod::Parameter {
                        ty: refused.within(*ty),
                    };
                    if names(entries, &indices) || entries.has_non_region_param() {
                        return Err(refused(Refused::of(*ty, None)));
                    }
                    // The island writes it as it writes what an island function gives back,
                    // for the program to read for the call.
                    self.encoded(entries, forwarding.walked).map_err(refused)?;
                    match (slots.holds(tcx, *ty), access) {
                        (false, _) => Handed::Encoded,
                        (true, Access::Moved | Access::Copied) => Handed::Given,
                        (true, Access::Shared) => Handed::Lent,
                        // What the program changes of a value the island holds is not written
                        // back to it.
                        (true, Access::Mutable) => return Err(refused(Refused::of(*ty, None))),
                    }
                }
            };
            inputs.push(ProxyInput {
                ty: text.clone(),
                crossing,
            });
        }
        let output_text = types.last().cloned().unwrap_or_else(|| "()".to_owned());
        let (crossing, kept) =
            self.answered(*output_ty, &island_values, slots, forwarding.walked)?;
        let safety = if sig.safety().is_safe() {
            Safety::Safe
        } else {
            Safety::Unsafe
        };
        Ok(MethodParts {
            arguments: if tupled {
                Arguments::Tupled
            } else {
                Arguments::Separate
            },
            lifetimes,
            generics: generics.join(", "),
            where_clause: where_clause.join(", "),
            island_values: parameters,
            inputs,
            output: ProxyOutput {
                ty: output_text,
                crossing,
                kept,
            },
            safety,
        })
    }
}

/// The lifetimes a printed binder names, and what it binds: `for<'a, 'b> T` is `['a, 'b]` and
/// `T`.
pub(super) fn split_binder(printed: &str) -> (Vec<String>, String) {
    let Some(rest) = printed.strip_prefix("for<") else {
        return (Vec::new(), printed.to_owned());
    };
    let Some((bound, written)) = rest.split_once("> ") else {
        return (Vec::new(), printed.to_owned());
    };
    (
        bound.split(", ").map(str::to_owned).collect(),
        written.to_owned(),
    )
}

/// The types of a printed tuple, each as it is written.
pub(super) fn split_tuple(printed: &str) -> Vec<String> {
    let inner = printed
        .strip_prefix('(')
        .and_then(|rest| rest.strip_suffix(')'))
        .unwrap_or(printed);
    let mut types = Vec::new();
    let mut depth = 0_usize;
    let mut current = String::new();
    let mut previous = ' ';
    for character in inner.chars() {
        match character {
            '<' | '(' | '[' | '{' => depth = depth.saturating_add(1),
            // The arrow of a function type closes nothing.
            '>' if previous == '-' => {}
            '>' | ')' | ']' | '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                types.push(current.trim().to_owned());
                current.clear();
                previous = character;
                continue;
            }
            _ => {}
        }
        current.push(character);
        previous = character;
    }
    if !current.trim().is_empty() {
        types.push(current.trim().to_owned());
    }
    types
}
