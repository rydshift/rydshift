//! How what a function gives back crosses, and the values in it that stay in the island.

use rustc_middle::ty::{IsRigid, Ty, TyKind, TypingEnv, Unnormalized};
use rydshift_ir::island::classification::crossing::{Given, GivenPart};
use rydshift_ir::island::classification::handles::InstanceRecord;
use rydshift_ir::island::classification::records::Ways;
use rydshift_ir::island::classification::refusals::Why;
use rydshift_ir::island::classification::shape::Shape;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::StdAssociatedType;

use super::lending::Behind;
use super::normalized::field_type;
use super::parts::Direction;
use super::{Crosser, Refused, Walked, os_text};
use crate::resolve::selection::std_trait_def;

impl<'tcx> Crosser<'_, 'tcx> {
    /// Whether `ty` is a type whose values stay in an island, held by handles. One a handle
    /// cannot hold keeps its values translated, as selection leaves it, and crosses as they do.
    pub(super) fn handle(&self, ty: Ty<'tcx>, walked: &mut Walked) -> bool {
        let TyKind::Adt(adt, _) = ty.kind() else {
            return false;
        };
        let Some(symbol) = self.resolver.symbol_of(adt.did()) else {
            return false;
        };
        let kept = matches!(self.handles.get(&symbol), Some(Ok(_)));
        if kept {
            walked.handles.insert(symbol);
        }
        kept
    }

    /// Where a value of `ty`, whose values stay in an island, records its instance as the island
    /// gives it. A value of an instance with drop glue of a type `Copy` at others is refused:
    /// the program frees every value of the type when nothing reaches it.
    pub(super) fn instance_record(&self, ty: Ty<'tcx>) -> Result<InstanceRecord, Refused> {
        let TyKind::Adt(adt, _) = ty.kind() else {
            return Ok(InstanceRecord::Unrecorded);
        };
        let Some(Ok(handle)) = self
            .resolver
            .symbol_of(adt.did())
            .and_then(|symbol| self.handles.get(&symbol))
        else {
            return Ok(InstanceRecord::Unrecorded);
        };
        let tcx = self.tcx();
        let typing = TypingEnv::fully_monomorphized();
        if handle.instances != InstanceRecord::Unrecorded
            && handle.copied
            && !tcx.type_is_copy_modulo_regions(typing, ty)
            && ty.needs_drop(tcx, typing)
        {
            return Err(Refused::of(ty, Some(Why::DroppedUncopied)));
        }
        Ok(handle.instances.clone())
    }

    /// Whether `ty` is a type whose values stay in an island and that is `Copy`.
    pub(super) fn copied(&self, ty: Ty<'tcx>) -> bool {
        let TyKind::Adt(adt, _) = ty.kind() else {
            return false;
        };
        self.resolver
            .symbol_of(adt.did())
            .and_then(|symbol| self.handles.get(&symbol))
            .is_some_and(|handle| handle.as_ref().is_ok_and(|handle| handle.copied))
    }

    /// How what a function gives back crosses: a value, which may borrow from what the
    /// function was lent at any depth, since it is written out before that is gone. A value
    /// the island keeps, or a reference to one, is given by itself or as a part of a container
    /// of the standard library, each value moved into a box of its own.
    pub(super) fn given(&mut self, ty: Ty<'tcx>, walked: &mut Walked) -> Result<Given, Refused> {
        self.parts(&Giving, ty, walked)
    }

    /// How a reference of type `ty` to `borrowed`, given back, crosses.
    fn given_reference(
        &mut self,
        ty: Ty<'tcx>,
        borrowed: Ty<'tcx>,
        walked: &mut Walked,
    ) -> Result<Given, Refused> {
        if self.handle(borrowed, walked) {
            return Ok(Shape::Part(GivenPart::Shown));
        }
        // An error trait object stays where it is, for the host to format.
        if self.error_object(borrowed) {
            return Ok(Shape::Part(GivenPart::ShownError));
        }
        // A slice of values the island keeps stays where it is.
        if let TyKind::Slice(element) = borrowed.kind()
            && self.handle(*element, walked)
        {
            return Ok(Shape::Part(GivenPart::ShownElements));
        }
        self.addressed(ty, borrowed)?;
        // The program reads what the reference refers to and holds none of it: a shared
        // allocation in it is shown, which the island holds still.
        self.where_it_is(Behind::Shown, |crosser| match borrowed.kind() {
            TyKind::Str => Ok(()),
            TyKind::Slice(element) => crosser.encoded(*element, walked),
            _ if os_text(crosser.tcx(), borrowed) => Ok(()),
            _ => crosser.encoded(borrowed, walked),
        })
        .map(|()| Given::ENCODED)
    }

    /// How a mutable reference of type `ty` to `borrowed`, given back, crosses: as where it refers
    /// in what the function was lent to change, which the program changes through it from then
    /// on. What a struct or an enum holds is written by its codec, which knows no such place.
    fn given_place(&self, ty: Ty<'tcx>, borrowed: Ty<'tcx>) -> Result<Given, Refused> {
        let placed = borrowed.is_sized(self.tcx(), TypingEnv::fully_monomorphized())
            || matches!(borrowed.kind(), TyKind::Slice(_) | TyKind::Str);
        if self.lent_to_change && self.walking.is_empty() && placed {
            Ok(Shape::Part(GivenPart::Place))
        } else {
            Err(Refused::of(ty, None))
        }
    }

    /// Whether `ty` holds an `io::Error` at any depth, in what it is generic over or in the
    /// fields of a struct or an enum.
    pub(super) fn holds_io_error(&self, ty: Ty<'tcx>) -> bool {
        self.holds_within(ty, &mut Vec::new(), &|part| {
            self.std_type(part) == Some(StdType::IoError)
        })
    }

    /// Whether `ty` holds a value the island keeps at any depth, which an export lends as a copy
    /// of it, whatever holds it.
    pub(super) fn holds_kept(&self, ty: Ty<'tcx>) -> bool {
        self.holds_within(ty, &mut Vec::new(), &|part| {
            self.handle(part, &mut Walked::default())
        })
    }

    /// Whether `ty`, or a type it is generic over or that a field of a struct or an enum in it
    /// holds, at any depth, is one `found` says.
    pub(super) fn holds_within(
        &self,
        ty: Ty<'tcx>,
        seen: &mut Vec<Ty<'tcx>>,
        found: &dyn Fn(Ty<'tcx>) -> bool,
    ) -> bool {
        if seen.contains(&ty) {
            return false;
        }
        seen.push(ty);
        let tcx = self.tcx();
        ty.walk().filter_map(|part| part.as_type()).any(|part| {
            if found(part) {
                return true;
            }
            match part.kind() {
                TyKind::Adt(adt, arguments) if self.std_type(part).is_none() => adt
                    .all_fields()
                    .any(|field| self.holds_within(field_type(tcx, field, arguments), seen, found)),
                _ => false,
            }
        })
    }

    /// Whether `ty` is `dyn Error`, with no trait but auto traits beside it.
    pub(super) fn error_object(&self, ty: Ty<'tcx>) -> bool {
        let tcx = self.tcx();
        let TyKind::Dynamic(predicates, _) = ty.kind() else {
            return false;
        };
        predicates
            .principal_def_id()
            .is_some_and(|principal| std_trait_def(tcx, StdTrait::Error) == Some(principal))
    }

    /// Checks that `ty`, a `Cow` given back, is written as which it is and then what it borrows
    /// or owns.
    fn cow(&mut self, ty: Ty<'tcx>, walked: &mut Walked) -> Result<(), Refused> {
        let (borrowed, owned) = self.cow_parts(ty)?;
        self.encoded(borrowed, walked)?;
        self.encoded(owned, walked)
    }

    /// The reference a `Cow` of type `ty` holds, and what `ToOwned` of what it borrows makes,
    /// which it may hold in its place.
    pub(super) fn cow_parts(&self, ty: Ty<'tcx>) -> Result<(Ty<'tcx>, Ty<'tcx>), Refused> {
        let tcx = self.tcx();
        let TyKind::Adt(_, arguments) = ty.kind() else {
            return Err(Refused::of(ty, None));
        };
        let Some(borrowed) = arguments.types().next() else {
            return Err(Refused::of(ty, None));
        };
        let owned = std_trait_def(tcx, StdTrait::ToOwned)
            .and_then(|to_owned| {
                tcx.associated_item_def_ids(to_owned)
                    .iter()
                    .copied()
                    .find(|item| {
                        StdAssociatedType::parse(tcx.item_name(*item).as_str())
                            == Some(StdAssociatedType::Owned)
                    })
            })
            .and_then(|owned| {
                tcx.try_normalize_erasing_regions(
                    TypingEnv::fully_monomorphized(),
                    Unnormalized::new_wip(Ty::new_projection(
                        tcx,
                        IsRigid::No,
                        owned,
                        [tcx.erase_and_anonymize_regions(borrowed)],
                    )),
                )
                .ok()
            })
            .ok_or_else(|| Refused::of(ty, None))?;
        Ok((
            Ty::new_imm_ref(tcx, tcx.lifetimes.re_erased, borrowed),
            owned,
        ))
    }

    /// Checks that `ty`, a part of what a function gives back, crosses as bytes, with what the
    /// island keeps in it by its handle where what holds it is moved or shown.
    pub(super) fn encoded(&mut self, ty: Ty<'tcx>, walked: &mut Walked) -> Result<(), Refused> {
        let given = self.given(ty, walked)?;
        let moved = matches!(self.behind, Behind::Moved | Behind::Shown)
            && !given.any(&|part| !matches!(part, GivenPart::Encoded | GivenPart::Held));
        if given.is_encoded() || moved {
            Ok(())
        } else {
            Err(Refused::of(ty, Some(Why::Held)))
        }
    }
}

/// What a function gives back.
struct Giving;

impl<'tcx> Direction<'tcx> for Giving {
    type Part = GivenPart;

    fn whole(
        &self,
        crosser: &mut Crosser<'_, 'tcx>,
        ty: Ty<'tcx>,
        walked: &mut Walked,
    ) -> Result<Option<Given>, Refused> {
        if crosser.handle(ty, walked) {
            let record = crosser.instance_record(ty)?;
            // In a struct or an enum it is written by that one's codec, through its own.
            if matches!(crosser.behind, Behind::Moved | Behind::Shown) {
                crosser.value(ty, walked, Ways::Given)?;
                return Ok(Some(Shape::Part(GivenPart::Held)));
            }
            return Ok(Some(Shape::Part(GivenPart::Handle(record))));
        }
        if let TyKind::Ref(_, borrowed, mutability) = ty.kind() {
            return if mutability.is_mut() {
                crosser.given_place(ty, *borrowed).map(Some)
            } else {
                crosser.given_reference(ty, *borrowed, walked).map(Some)
            };
        }
        match crosser.std_type(ty) {
            Some(StdType::Cow) => {
                crosser.where_it_is(Behind::Shown, |crosser| crosser.cow(ty, walked))?;
            }
            Some(StdType::IoError) => crosser.payloads_crossing(walked),
            // A buffer of vectored io is written as the bytes it views.
            Some(StdType::FromUtf8Error | StdType::IoSlice) => {}
            Some(_) | None => return Ok(None),
        }
        Ok(Some(Given::ENCODED))
    }

    /// A struct or an enum that borrows, at any depth, is written field by field, each as what
    /// it borrows. One that cannot be could be kept in the island. A type of the standard library
    /// is written as what it holds, a cell as its value, a reference in it as the place it
    /// refers to.
    fn bytes(
        &self,
        crosser: &mut Crosser<'_, 'tcx>,
        ty: Ty<'tcx>,
        walked: &mut Walked,
    ) -> Result<(), Refused> {
        match ty.kind() {
            TyKind::Adt(adt, arguments)
                if crosser.holds_borrow(ty) && crosser.std_type(ty).is_none() =>
            {
                let held = crosser.holdable(*adt);
                crosser
                    .where_it_is(crosser.field_behind(held), |crosser| {
                        crosser.borrowing_record(ty, *adt, arguments, walked, Ways::Given)
                    })
                    .map_err(|refused| refused.seeding(held))
            }
            _ => crosser.value(ty, walked, Ways::Given),
        }
    }

    const HELD: GivenPart = GivenPart::Held;
}
