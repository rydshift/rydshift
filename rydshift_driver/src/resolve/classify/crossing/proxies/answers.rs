//! How the answer of a method a proxy forwards crosses back to the island: a value of a slot,
//! an island value of the method's own, or bytes, which may hold island values inside an
//! option, a result, a tuple or a vector, which the island takes out of its table one by one,
//! and what the answer borrows, which the island keeps.

use rustc_middle::ty::{Ty, TyCtxt, TyKind, TypeVisitableExt};
use rydshift_ir::island::classification::crossing::Borrowed;
use rydshift_ir::island::classification::proxies::{
    Answered, Kept, Lasting, Place, ReferenceIn,
};
use rydshift_ir::island::classification::records::Ways;
use rydshift_ir::island::classification::refusals::UnproxiedMethod;
use rydshift_ir::island::shim::values::table_path;
use rydshift_ir::std_item::StdType;

use super::super::lending::Behind;
use super::super::{Crosser, Refused, Walked, borrows};
use super::names;
use super::slots::Slots;
use super::values::{OwnParameter, key_of};

/// An island value of a forwarded method's own, as its signature names it.
pub(super) struct IslandNode<'tcx> {
    ty: Ty<'tcx>,
    name: String,
    /// The module of island values its family is written in.
    values: String,
    /// The number of lifetimes its family is generic over.
    lifetimes: usize,
}

impl<'tcx> Crosser<'_, 'tcx> {
    /// Each island value of the families of `island_values`.
    pub(super) fn island_nodes(
        &self,
        island_values: &[OwnParameter<'tcx>],
    ) -> Vec<IslandNode<'tcx>> {
        let registry = self.resolver.island_values.borrow();
        island_values
            .iter()
            .filter_map(|value| Some((registry.families.get(&value.written)?, &value.values)))
            .flat_map(|(family, values)| {
                family.nodes.iter().map(|node| IslandNode {
                    ty: node.ty,
                    name: node.name.clone(),
                    values: values.clone(),
                    lifetimes: family.lifetimes.len(),
                })
            })
            .collect()
    }

    /// `ty` with each associated type of an island value of `island_values` that its bounds fix
    /// as what they fix it to.
    pub(super) fn fixed(&self, island_values: &[OwnParameter<'tcx>], ty: Ty<'tcx>) -> Ty<'tcx> {
        let tcx = self.tcx();
        let registry = self.resolver.island_values.borrow();
        island_values
            .iter()
            .filter_map(|value| registry.families.get(&value.written))
            .fold(ty, |ty, family| family.fixing(tcx, ty))
    }

    /// How the island keeps a part of an answer of type `ty`: what a reference borrows is read
    /// into a value the island keeps for as long as the reference may live, as is a record that
    /// borrows; a reference to a value the island keeps is its handle, and an island value of
    /// `nodes` is its entry, which the island takes out of its table.
    fn kept(
        &mut self,
        ty: Ty<'tcx>,
        slots: &Slots<'tcx>,
        nodes: &[IslandNode<'tcx>],
        walked: &mut Walked,
    ) -> Result<Kept, Refused> {
        let tcx = self.tcx();
        if let Some(node) = node_of(tcx, nodes, ty) {
            let lifetimes = if node.lifetimes == 0 {
                String::new()
            } else {
                format!("<{}>", vec!["'_"; node.lifetimes].join(", "))
            };
            return Ok(Kept::IslandValue {
                table: format!("{}{lifetimes}", table_path(&node.values, &node.name)),
                ty: slots.written(tcx, ty),
            });
        }
        let entries = slots.as_entries(tcx, ty);
        if !holds(tcx, nodes, ty) {
            if names(entries, &slots.indices()) || entries.has_non_region_param() {
                return Err(Refused::of(ty, None));
            }
            if !borrows(entries) {
                self.value(entries, walked, Ways::Lent)?;
                return Ok(Kept::Owned {
                    ty: slots.written(tcx, ty),
                });
            }
        }
        // The first `count` type arguments of an option, a vector or a result, each kept; a
        // vector's allocator is the global one, which holds nothing.
        let parts = |crosser: &mut Self, walked: &mut Walked, count: usize| match ty.kind() {
            TyKind::Adt(_, arguments) => arguments
                .types()
                .take(count)
                .map(|argument| crosser.kept(argument, slots, nodes, walked).map(Box::new))
                .collect::<Result<Vec<_>, _>>(),
            _ => Err(Refused::of(ty, None)),
        };
        // How long what the island reads for a part that borrows is kept: for the rest of the
        // run where it borrows for that long, and for the export's call otherwise.
        let lasting = |ty: Ty<'tcx>| {
            if ty
                .walk()
                .filter_map(|part| part.as_region())
                .all(|region| region.is_static())
            {
                Lasting::Run
            } else {
                Lasting::Call
            }
        };
        match ty.kind() {
            // What a reference to a value of a slot borrows is the program's, held where it is.
            TyKind::Ref(_, borrowed, mutability)
                if mutability.is_mut()
                    || slots.holds(tcx, *borrowed)
                    || holds(tcx, nodes, *borrowed) =>
            {
                Err(Refused::of(ty, None))
            }
            TyKind::Ref(_, borrowed, _) => {
                if self.handle(*borrowed, walked) {
                    return Ok(Kept::Handle);
                }
                // An error object of no auto traits, which the program's error and the island's
                // own both are.
                if self.error_object(*borrowed)
                    && matches!(borrowed.kind(), TyKind::Dynamic(predicates, _) if predicates.auto_traits().next().is_none())
                {
                    return Ok(Kept::Error);
                }
                self.lent(ty, walked)?;
                Ok(Kept::Lent {
                    lasting: lasting(ty),
                })
            }
            TyKind::Tuple(fields) => fields
                .iter()
                .map(|field| self.kept(field, slots, nodes, walked))
                .collect::<Result<Vec<_>, _>>()
                .map(Kept::Tuple),
            TyKind::Adt(..) => match self.std_type(ty) {
                Some(StdType::Option) => {
                    let mut kept = parts(self, walked, 1)?.into_iter();
                    kept.next()
                        .map(Kept::Option)
                        .ok_or_else(|| Refused::of(ty, None))
                }
                Some(StdType::Vec) => {
                    let mut kept = parts(self, walked, 1)?.into_iter();
                    kept.next()
                        .map(Kept::Vec)
                        .ok_or_else(|| Refused::of(ty, None))
                }
                Some(StdType::Result) => {
                    let mut kept = parts(self, walked, 2)?.into_iter();
                    match (kept.next(), kept.next()) {
                        (Some(value), Some(error)) => Ok(Kept::Result(value, error)),
                        (None, _) | (_, None) => Err(Refused::of(ty, None)),
                    }
                }
                // A record that borrows, holding no island value, is read as a parameter that
                // borrows is: its fields kept, and the record lent over them.
                _ if !holds(tcx, nodes, ty) => {
                    self.lent(entries, walked)?;
                    Ok(Kept::Lent {
                        lasting: lasting(ty),
                    })
                }
                _ => Err(Refused::of(ty, None)),
            },
            _ => Err(Refused::of(ty, None)),
        }
    }

    /// How the answer of type `output` crosses, and how the island keeps what it borrows.
    pub(super) fn answered(
        &mut self,
        output: Ty<'tcx>,
        island_values: &[OwnParameter<'tcx>],
        slots: &Slots<'tcx>,
        walked: &mut Walked,
    ) -> Result<(Answered, Option<Kept>), UnproxiedMethod> {
        let tcx = self.tcx();
        let output = self.fixed(island_values, output);
        let refused = |refused: Refused| UnproxiedMethod::Output {
            ty: refused.within(output),
        };
        if let Some(parameter) = island_values.iter().position(|value| value.ty == output) {
            return Ok((Answered::IslandValue { parameter }, None));
        }
        if let Some(slot) = slots.place(tcx, output) {
            return Ok((Answered::Proxy { slot }, None));
        }
        // A reference to a value of a slot is to the receiver, or lent as an entry of the call,
        // and so is the one an option holds.
        let (referred, within) = match output.kind() {
            TyKind::Adt(_, arguments) if self.std_type(output) == Some(StdType::Option) => {
                (arguments.types().next(), ReferenceIn::Option)
            }
            _ => (Some(output), ReferenceIn::Answer),
        };
        if let Some(referred) = referred
            && let TyKind::Ref(region, held, mutability) = referred.kind()
            && !region.is_static()
            && let Some(slot) = slots.place(tcx, *held)
        {
            let borrowed = if mutability.is_mut() {
                Borrowed::Mutable
            } else {
                Borrowed::Shared
            };
            let answered = Answered::Referenced {
                slot,
                borrowed,
                within,
            };
            return Ok((answered, None));
        }
        let nodes = self.island_nodes(island_values);
        let settled = slots.settle(tcx, output);
        let entries = slots.as_entries(tcx, settled);
        // An island value inside the answer crosses as its entry, which the island takes out of
        // its table, and what the answer borrows is read into what the island keeps.
        if holds(tcx, &nodes, settled) || borrows(entries) {
            let kept = self.kept(settled, slots, &nodes, walked).map_err(refused)?;
            return Ok((Answered::Decoded, Some(kept)));
        }
        if names(entries, &slots.indices()) || entries.has_non_region_param() {
            return Err(refused(Refused::of(output, None)));
        }
        self.value(entries, walked, Ways::Lent).map_err(refused)?;
        Ok((Answered::Decoded, None))
    }

    /// How a value of type `ty` behind a mutable reference the island lends a method crosses: it
    /// is moved to the program, and what the program leaves of it is read back, what that
    /// borrows kept as the result says.
    pub(super) fn left(
        &mut self,
        ty: Ty<'tcx>,
        slots: &Slots<'tcx>,
        walked: &mut Walked,
    ) -> Result<(Place, Option<Kept>), Refused> {
        let (place, held) = match ty.kind() {
            TyKind::Str => return Ok((Place::Text, None)),
            // Each buffer is lent with its bytes, and what it views among them comes back.
            TyKind::Slice(element) if self.std_type(*element) == Some(StdType::IoSliceMut) => {
                return Ok((Place::IoSlices, None));
            }
            TyKind::Slice(element) => (Place::Elements, *element),
            _ => (Place::Whole, ty),
        };
        let entries = slots.as_entries(self.tcx(), held);
        if names(entries, &slots.indices()) || entries.has_non_region_param() {
            return Err(Refused::of(ty, None));
        }
        self.where_it_is(Behind::Moved, |crosser| crosser.encoded(entries, walked))?;
        if borrows(entries) {
            let kept = self.kept(slots.settle(self.tcx(), held), slots, &[], walked)?;
            return Ok((place, Some(kept)));
        }
        self.value(entries, walked, Ways::Both)?;
        Ok((place, None))
    }
}

/// The island value of `nodes` that `ty` is.
fn node_of<'node, 'tcx>(
    tcx: TyCtxt<'tcx>,
    nodes: &'node [IslandNode<'tcx>],
    ty: Ty<'tcx>,
) -> Option<&'node IslandNode<'tcx>> {
    let key = key_of(tcx, ty)?;
    nodes.iter().find(|node| key_of(tcx, node.ty) == Some(key))
}

/// Whether `ty` holds an island value of `nodes`.
fn holds<'tcx>(tcx: TyCtxt<'tcx>, nodes: &[IslandNode<'tcx>], ty: Ty<'tcx>) -> bool {
    ty.walk()
        .filter_map(|argument| argument.as_type())
        .any(|part| node_of(tcx, nodes, part).is_some())
}
