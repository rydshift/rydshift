//! A value that crosses part by part: the containers of the standard library around values that
//! do not cross as bytes, which are the values the island keeps and what only a function's
//! answer may hold.

use rustc_middle::ty::{Ty, TyKind};
use rydshift_ir::island::classification::crossing::{Taken, TakenPart};
use rydshift_ir::island::classification::records::Ways;
use rydshift_ir::island::classification::refusals::Why;
use rydshift_ir::island::classification::shape::{Part, Shape};
use rydshift_ir::std_item::StdType;

use super::lending::Behind;
use super::{Crosser, LONGEST_TUPLE, Refused, Walked, is_global_allocator};

/// The way a value crosses, which says how what is no container crosses.
pub(super) trait Direction<'tcx> {
    type Part: Part;

    /// The ways the codec of what crosses as bytes is asked for.
    fn ways(&self) -> Ways;

    /// How `ty` crosses as a whole, where it crosses otherwise than by its parts or as bytes.
    fn whole(
        &self,
        crosser: &mut Crosser<'_, 'tcx>,
        ty: Ty<'tcx>,
        walked: &mut Walked,
    ) -> Result<Option<Shape<Self::Part>>, Refused>;

    /// Checks that `ty`, which is no container, crosses as bytes, each value the island keeps in
    /// it by its handle.
    fn bytes(
        &self,
        crosser: &mut Crosser<'_, 'tcx>,
        ty: Ty<'tcx>,
        walked: &mut Walked,
    ) -> Result<(), Refused>;

    /// What crosses as bytes with values the island keeps in it.
    const HELD: Self::Part;
}

/// What a function takes by value, or is lent to change, which its ways tell apart.
struct Taking {
    ways: Ways,
}

impl<'tcx> Direction<'tcx> for Taking {
    type Part = TakenPart;

    fn ways(&self) -> Ways {
        self.ways
    }

    fn whole(
        &self,
        crosser: &mut Crosser<'_, 'tcx>,
        ty: Ty<'tcx>,
        walked: &mut Walked,
    ) -> Result<Option<Taken>, Refused> {
        Ok(crosser.handle(ty, walked).then(|| {
            // A value of a `Copy` type is copied out, as the program still holds its own.
            Shape::Part(if crosser.copied(ty) {
                TakenPart::Copied
            } else {
                TakenPart::Moved
            })
        }))
    }

    fn bytes(
        &self,
        crosser: &mut Crosser<'_, 'tcx>,
        ty: Ty<'tcx>,
        walked: &mut Walked,
    ) -> Result<(), Refused> {
        crosser.value(ty, walked, self.ways)
    }

    const HELD: TakenPart = TakenPart::Held;
}

impl<'tcx> Crosser<'_, 'tcx> {
    /// How a value of type `ty` that a function takes, or is lent to change where `ways` is
    /// both, is read: the values the island keeps in it are the function's from then on.
    pub(super) fn taken(
        &mut self,
        ty: Ty<'tcx>,
        walked: &mut Walked,
        ways: Ways,
    ) -> Result<Taken, Refused> {
        self.parts(&Taking { ways }, ty, walked)
    }

    /// What `walk` finds of a value that is where `behind` says.
    pub(super) fn where_it_is<Found>(
        &mut self,
        behind: Behind,
        walk: impl FnOnce(&mut Self) -> Found,
    ) -> Found {
        let outer = std::mem::replace(&mut self.behind, behind);
        let found = walk(self);
        self.behind = outer;
        found
    }

    /// The parts of a value of type `ty` as they cross `direction`.
    pub(super) fn parts<Crossing: Direction<'tcx>>(
        &mut self,
        direction: &Crossing,
        ty: Ty<'tcx>,
        walked: &mut Walked,
    ) -> Result<Shape<Crossing::Part>, Refused> {
        if let Some(whole) = direction.whole(self, ty, walked)? {
            return Ok(whole);
        }
        let tcx = self.tcx();
        match ty.kind() {
            TyKind::Tuple(fields) if fields.len() <= LONGEST_TUPLE => fields
                .iter()
                .map(|field| self.parts(direction, field, walked))
                .collect::<Result<_, _>>()
                .map(Shape::tuple),
            TyKind::Array(element, length) => {
                if length.try_to_target_usize(tcx).is_none() {
                    return Err(Refused::of(ty, Some(Why::UnknownLength)));
                }
                let element = self.parts(direction, *element, walked)?;
                Ok(Shape::holding(element, Shape::Array))
            }
            TyKind::Adt(_, arguments) => {
                let Some(standard) = self.std_type(ty) else {
                    return self.bytes(direction, ty, walked);
                };
                let argument = |index: usize| {
                    arguments
                        .types()
                        .nth(index)
                        .ok_or_else(|| Refused::of(ty, None))
                };
                match standard {
                    StdType::Option => {
                        let value = self.parts(direction, argument(0)?, walked)?;
                        Ok(Shape::holding(value, Shape::Option))
                    }
                    StdType::Range => {
                        let index = self.parts(direction, argument(0)?, walked)?;
                        Ok(Shape::holding(index, Shape::Range))
                    }
                    StdType::Result | StdType::ControlFlow => {
                        let first = self.parts(direction, argument(0)?, walked)?;
                        let second = self.parts(direction, argument(1)?, walked)?;
                        Ok(Shape::either(
                            first,
                            second,
                            if standard == StdType::Result {
                                Shape::Result
                            } else {
                                Shape::ControlFlow
                            },
                        ))
                    }
                    StdType::Vec | StdType::Box => {
                        // What makes room for the elements must be the codec's own.
                        if !is_global_allocator(tcx, argument(1)?) {
                            return Err(Refused::of(ty, None));
                        }
                        let held = argument(0)?;
                        match held.kind() {
                            // A box holds text or a slice as their bytes.
                            TyKind::Str if standard == StdType::Box => Ok(Shape::ENCODED),
                            TyKind::Slice(element) if standard == StdType::Box => {
                                let element = self.parts(direction, *element, walked)?;
                                Ok(Shape::holding(element, Shape::Slice))
                            }
                            _ => {
                                let held = self.parts(direction, held, walked)?;
                                Ok(Shape::holding(
                                    held,
                                    if standard == StdType::Box {
                                        Shape::Box
                                    } else {
                                        Shape::Vec
                                    },
                                ))
                            }
                        }
                    }
                    StdType::BTreeMap | StdType::HashMap => {
                        if standard == StdType::BTreeMap {
                            self.rebuilt_in_order(ty, arguments, 2)?;
                        } else {
                            self.rebuilt_by_hash(ty, arguments, 2)?;
                        }
                        self.value(argument(0)?, walked, direction.ways())?;
                        let value = self.parts(direction, argument(1)?, walked)?;
                        Ok(Shape::holding(
                            value,
                            if standard == StdType::BTreeMap {
                                Shape::BTreeMap
                            } else {
                                Shape::HashMap
                            },
                        ))
                    }
                    _ => self.bytes(direction, ty, walked),
                }
            }
            _ => self.bytes(direction, ty, walked),
        }
    }

    /// `ty`, which is no container, as bytes `direction`.
    fn bytes<Crossing: Direction<'tcx>>(
        &mut self,
        direction: &Crossing,
        ty: Ty<'tcx>,
        walked: &mut Walked,
    ) -> Result<Shape<Crossing::Part>, Refused> {
        // A part of a struct or an enum is written by its codec, which what holds it answers for.
        if !self.walking.is_empty() {
            return direction.bytes(self, ty, walked).map(|()| Shape::ENCODED);
        }
        let behind = match self.behind {
            Behind::Shown => Behind::Shown,
            Behind::Owned | Behind::Shared | Behind::Moved => Behind::Moved,
        };
        self.where_it_is(behind, |crosser| direction.bytes(crosser, ty, walked))?;
        Ok(Shape::Part(if self.holds_kept(ty) {
            Crossing::HELD
        } else {
            Crossing::Part::ENCODED
        }))
    }
}
