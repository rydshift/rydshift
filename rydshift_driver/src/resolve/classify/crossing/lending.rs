//! How an export lends what a function takes: a value it reads and holds for the call, a value
//! the island keeps by its handle, or a borrow of one, and what is behind a shared reference,
//! where a value the island keeps is read as a copy of it.

use std::collections::BTreeSet;

use rustc_middle::ty::print::{with_crate_prefix, with_no_trimmed_paths};
use rustc_middle::ty::{AdtDef, GenericParamDefKind, Ty, TyKind, TypingEnv};
use rydshift_ir::island::classification::crossing::{Access, Borrowed, Lend};
use rydshift_ir::island::classification::records::{Record, RecordCodec, RecordKey, Ways, Writer};
use rydshift_ir::island::classification::refusals::Why;
use rydshift_ir::island::classification::shape::Shape;
use rydshift_ir::island::shim::rooted::rooted;
use rydshift_ir::std_item::StdType;

use crate::resolve::paths::std_path;

use super::lived::lives_for_the_run;
use super::owned::owned_in;
use super::records::named::generic_parts;
use super::{Crosser, LONGEST_TUPLE, Refused, Walked, os_text};

impl<'tcx> Crosser<'_, 'tcx> {
    /// Checks that a value of type `ty` is one an export can lend: a shared reference, or
    /// references, numbers and owned values under options, tuples, structs and enums. An owned
    /// value is lent only behind a reference, which `owned_in` checks where it is not.
    pub(super) fn lent(&mut self, ty: Ty<'tcx>, walked: &mut Walked) -> Result<(), Refused> {
        // What is owned in a value lent is lent behind a reference, or refused (`owned_in`).
        self.where_it_is(Behind::Shared, |crosser| crosser.lent_value(ty, walked))
    }

    fn lent_value(&mut self, ty: Ty<'tcx>, walked: &mut Walked) -> Result<(), Refused> {
        let tcx = self.tcx();
        match ty.kind() {
            TyKind::Ref(_, _, mutability) if mutability.is_mut() => Err(Refused::of(ty, None)),
            TyKind::Ref(_, borrowed, _) => match borrowed.kind() {
                TyKind::Str => Ok(()),
                TyKind::Slice(element) => self.value(*element, walked, Ways::Lent),
                _ if os_text(tcx, *borrowed) => Ok(()),
                _ => self.value(*borrowed, walked, Ways::Lent),
            },
            TyKind::Bool | TyKind::Char | TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) => {
                self.value(ty, walked, Ways::Lent)
            }
            TyKind::Tuple(fields) if fields.len() > LONGEST_TUPLE => {
                Err(Refused::of(ty, Some(Why::LongTuple)))
            }
            TyKind::Tuple(fields) => fields.iter().try_for_each(|field| self.lent(field, walked)),
            TyKind::Adt(adt, arguments)
                if StdType::parse(&std_path(tcx, adt.did())) == Some(StdType::Option) =>
            {
                arguments
                    .types()
                    .try_for_each(|argument| self.lent(argument, walked))
            }
            // A struct or an enum that borrows is lent field by field.
            TyKind::Adt(adt, arguments) if self.holds_borrow(ty) => {
                self.borrowing_record(ty, *adt, arguments, walked, Ways::Lent)
            }
            _ if self.holds_borrow(ty) => Err(Refused::of(ty, None)),
            // Behind a reference, the export moves its copy into what it lends and lets go of
            // it after the call without the program's destructors.
            _ => self.value(ty, walked, Ways::Lent),
        }
    }

    /// How an export hands the function a parameter of type `ty`.
    pub(super) fn lend(&mut self, ty: Ty<'tcx>, walked: &mut Walked) -> Result<Lend, Refused> {
        let (held, access) = match ty.kind() {
            TyKind::Ref(_, borrowed, mutability) if mutability.is_mut() => {
                (*borrowed, Access::Mutable)
            }
            TyKind::Ref(_, borrowed, _) => (*borrowed, Access::Shared),
            _ => (ty, Access::Moved),
        };
        // A value the island keeps is lent from where it is kept, for as long as the program
        // holds it: for the rest of its run, where it borrows for that long.
        if self.handle(held, walked) {
            // A value of a `Copy` type the island keeps is copied out, not given up.
            let access = if access == Access::Moved && self.copied(held) {
                Access::Copied
            } else {
                access
            };
            return Ok(Lend::Handle(access));
        }
        // A reference to a reference to a value the island keeps lends a borrow of it.
        if access == Access::Shared {
            let mut through = 0_u32;
            let mut borrowed = held;
            while let TyKind::Ref(_, inner, mutability) = borrowed.kind()
                && !mutability.is_mut()
            {
                through = through.saturating_add(1);
                borrowed = *inner;
            }
            if through > 0 && self.handle(borrowed, walked) {
                return Ok(Lend::HandleReferenced(through));
            }
        }
        // A slice of values the island keeps is lent where its elements are.
        if let TyKind::Slice(element) = held.kind()
            && self.handle(*element, walked)
        {
            let borrowed = match access {
                Access::Mutable => Borrowed::Mutable,
                Access::Shared | Access::Moved | Access::Copied => Borrowed::Shared,
            };
            return Ok(Lend::Elements(borrowed));
        }
        if access != Access::Moved {
            self.addressed(ty, held)?;
        }
        // Text that lives for the rest of the run is read into text the island keeps as long.
        if let TyKind::Ref(region, borrowed, mutability) = ty.kind()
            && !mutability.is_mut()
            && region.is_static()
            && lives_for_the_run(*borrowed)
        {
            return Ok(Lend::Owned);
        }
        // The export holds anything else it lends for the call, and no longer.
        // A value the island keeps borrows what lives as long as it says wherever it is held.
        let mut parts = ty.walk();
        let mut lasting = false;
        while let Some(part) = parts.next() {
            if let Some(part) = part.as_type()
                && self.handle(part, walked)
            {
                parts.skip_current_subtree();
            }
            lasting |= part.as_region().is_some_and(|region| region.is_static());
        }
        if lasting {
            return Err(Refused::of(ty, Some(Why::Static)));
        }
        if access == Access::Mutable && self.std_type(held) == Some(StdType::Formatter) {
            return Ok(Lend::Formatter);
        }
        if let TyKind::Ref(_, borrowed, mutability) = ty.kind()
            && mutability.is_mut()
        {
            // What is changed is written back.
            let changed = match borrowed.kind() {
                // Text is changed in place only by what knows its bytes.
                TyKind::Str => return Err(Refused::of(ty, None)),
                TyKind::Slice(element) => {
                    Shape::holding(self.taken(*element, walked, Ways::Both)?, Shape::Slice)
                }
                _ => self.taken(*borrowed, walked, Ways::Both)?,
            };
            return Ok(if changed.is_encoded() {
                Lend::Changed
            } else {
                Lend::ChangedParts(changed)
            });
        }
        // A slice whose elements borrow is lent element by element into elements the export
        // holds for the call.
        if let TyKind::Ref(_, borrowed, _) = ty.kind()
            && let TyKind::Slice(element) = borrowed.kind()
            && self.holds_borrow(*element)
        {
            return self.lent(*element, walked).map(|()| Lend::LentElements);
        }
        // What a shared reference refers to is lent itself where it borrows, and the export
        // holds it for the reference it hands the function.
        if let TyKind::Ref(_, borrowed, _) = ty.kind()
            && self.holds_borrow(*borrowed)
        {
            return self.lent(*borrowed, walked).map(|()| Lend::Referenced);
        }
        if self.borrows_beside_kept(ty) {
            self.lent(ty, walked)?;
            // Handed by value, what is owned beside a borrow would be the function's to drop,
            // and the program's still.
            if let Some(owned) = owned_in(self.tcx(), ty, &mut Vec::new()) {
                return Err(Refused::of(owned, Some(Why::OwnedInBorrow)));
            }
            Ok(Lend::Lent)
        } else {
            let taken = self.taken(ty, walked, Ways::Lent)?;
            Ok(if taken.is_encoded() {
                Lend::Owned
            } else {
                Lend::Taken(taken)
            })
        }
    }

    /// Checks that `adt`, whose values the island keeps, is read as a copy of the value the
    /// handle the host writes reaches, inside what is lent behind a shared reference: one that
    /// changes through a shared reference is not, as the copy would not change with it.
    pub(super) fn kept_copy(
        &mut self,
        ty: Ty<'tcx>,
        adt: AdtDef<'tcx>,
        walked: &mut Walked,
    ) -> Result<(), Refused> {
        if !ty.is_freeze(self.tcx(), TypingEnv::fully_monomorphized()) {
            return Err(Refused::of(ty, Some(Why::Interior)));
        }
        self.kept_codec(ty, adt, walked)
    }

    /// Checks that `adt`, whose values the island keeps, crosses by its handle inside a value of
    /// another type, through a codec of its own.
    pub(super) fn kept_codec(
        &mut self,
        ty: Ty<'tcx>,
        adt: AdtDef<'tcx>,
        walked: &mut Walked,
    ) -> Result<(), Refused> {
        let tcx = self.tcx();
        if !self.handle(ty, walked) {
            return Err(Refused::of(ty, None));
        }
        let Some(symbol) = self.resolver.symbol_of(adt.did()) else {
            return Err(Refused::of(ty, None));
        };
        if let Some(crossed) =
            self.relayed(adt, symbol, |crosser| crosser.kept_codec(ty, adt, walked))
        {
            return crossed;
        }
        let key = RecordKey {
            symbol,
            writer: self.writer.clone(),
        };
        self.note(&key, walked);
        if self.records.contains_key(&key) {
            return Ok(());
        }
        let declaring = self.declaring(ty, adt)?;
        let (name, place) = match (adt.did().as_local(), &declaring) {
            (Some(_), _) => {
                let named = self.local_named(ty, adt)?;
                (named.name, named.place)
            }
            (None, Writer::Linked { .. }) if declaring == self.writer => {
                let named = self.hosted_named(ty, adt)?;
                (named.name, named.place)
            }
            // A linked type is named from the crate's root, where only a public one is.
            (None, Writer::Own | Writer::Linked { .. })
                if tcx.visibility(adt.did()).is_public() =>
            {
                let name = with_no_trimmed_paths!(with_crate_prefix!(tcx.def_path_str(adt.did())));
                (rooted(&name), self.root_place(ty)?)
            }
            (None, Writer::Own | Writer::Linked { .. }) => {
                return Err(Refused::of(ty, Some(Why::Sealed)));
            }
        };
        let own = &tcx.generics_of(adt.did()).own_params;
        let lifetimes = own
            .iter()
            .filter(|parameter| matches!(parameter.kind, GenericParamDefKind::Lifetime))
            .count();
        // One generic over types is copied at whatever they are, which no field reads.
        let (parameters, bounds) = if lifetimes == own.len() {
            (Vec::new(), Vec::new())
        } else {
            generic_parts(tcx, adt.did(), &BTreeSet::new())
        };
        self.keep(
            key,
            Record {
                name,
                parameters,
                bounds,
                through: Vec::new(),
                relays: BTreeSet::new(),
                place,
                codec: RecordCodec::Kept {
                    lifetimes,
                    copied: self.copied(ty),
                },
                uses: BTreeSet::new(),
            },
        );
        Ok(())
    }
}

/// Where a value being walked is, which says how a value the island keeps in it crosses: not at
/// all in one the export owns a copy of, or one copied out of what a reference given back shows,
/// as a copy of it behind a shared reference, or moved with what holds it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Behind {
    Owned,
    Shown,
    Shared,
    Moved,
}
