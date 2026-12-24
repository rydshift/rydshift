//! How each argument of a method a proxy forwards crosses to the program's implementation.

use rustc_middle::ty::{self, Ty, TypeVisitableExt};
use rydshift_ir::island::classification::crossing::Access;
use rydshift_ir::island::classification::proxies::{Handed, ProxyInput};
use rydshift_ir::island::classification::refusals::UnproxiedMethod;
use rydshift_ir::std_item::StdType;

use super::super::super::{Crosser, Refused, is_fmt_result};
use super::super::values::OwnParameter;
use super::super::{names, printed};
use super::Forwarding;

impl<'tcx> Crosser<'_, 'tcx> {
    /// Each argument of `declared`, by its type and the type as the impl writes it, of a method
    /// that answers `output_ty`, whose first is the proxy it is called on where `has_receiver`.
    pub(super) fn inputs(
        &mut self,
        declared: impl Iterator<Item = (Ty<'tcx>, String)>,
        (output_ty, has_receiver): (Ty<'tcx>, bool),
        island_values: &[OwnParameter<'tcx>],
        forwarding: &mut Forwarding<'_, 'tcx>,
    ) -> Result<Vec<ProxyInput>, UnproxiedMethod> {
        let tcx = self.tcx();
        let slots = forwarding.slots;
        let indices = slots.indices();
        let mut inputs = Vec::new();
        for (index, (ty, text)) in declared.enumerate() {
            let ty = &self.fixed(island_values, ty);
            let (held, access) = match ty.kind() {
                ty::Ref(_, held, mutability) if mutability.is_mut() => (*held, Access::Mutable),
                ty::Ref(_, held, _) => (*held, Access::Shared),
                _ => (*ty, Access::Moved),
            };
            if access == Access::Mutable && self.std_type(held) == Some(StdType::Formatter) {
                if !is_fmt_result(tcx, output_ty) {
                    return Err(UnproxiedMethod::Parameter {
                        ty: Refused::of(*ty, None).within(*ty),
                    });
                }
                inputs.push(ProxyInput {
                    ty: text,
                    crossing: Handed::Formatter,
                    kept: None,
                });
                continue;
            }
            let island_value = island_values.iter().position(|value| value.ty == held);
            let replaced = access == Access::Mutable && held.is_sized(tcx, slots.typing_env(tcx));
            let mut kept = None;
            let crossing = match (island_value, slots.place(tcx, held)) {
                (Some(parameter), _) => Handed::IslandValue {
                    parameter,
                    access,
                    // A parameter of the method's own is sized, as an object is not.
                    replaced: access == Access::Mutable && !matches!(held.kind(), ty::Dynamic(..)),
                },
                (None, Some(slot)) => Handed::Proxy { slot, access },
                // The allocation of a trait object both sides share is the program's object's.
                (None, None) if index == 0 && has_receiver && slots.shares_object(tcx, held) => {
                    Handed::SharedObject
                }
                (None, None) if index == 0 && has_receiver => {
                    return Err(UnproxiedMethod::Receiver { ty: printed(ty) });
                }
                // A value the island keeps reaches the program by its handle.
                (None, None) if self.handle(held, forwarding.walked) => {
                    Handed::Kept { access, replaced }
                }
                (None, None) if access == Access::Mutable => {
                    let (place, left) =
                        self.left(held, slots, forwarding.walked)
                            .map_err(|refused| UnproxiedMethod::Parameter {
                                ty: refused.within(*ty),
                            })?;
                    kept = left;
                    Handed::Changed(place)
                }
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
                        (false, Access::Shared)
                            if self.resolver.lends_place(held, slots.typing_env(tcx)) =>
                        {
                            Handed::Placed
                        }
                        (false, Access::Moved | Access::Copied)
                            if self.resolver.moves_placed(held) =>
                        {
                            Handed::Addressed { access }
                        }
                        (false, _) => Handed::Encoded { access },
                        (true, Access::Moved | Access::Copied) => Handed::Given,
                        (true, Access::Shared | Access::Mutable) => Handed::Lent,
                    }
                }
            };
            inputs.push(ProxyInput {
                ty: text,
                crossing,
                kept,
            });
        }
        Ok(inputs)
    }
}
