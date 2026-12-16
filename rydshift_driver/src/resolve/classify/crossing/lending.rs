//! How an export lends what a function takes: a value it reads and holds for the call, a value
//! the island keeps by its handle, or a borrow of one, and what is behind a shared reference,
//! where a value the island keeps is read as a copy of it.

use std::collections::BTreeSet;

use rustc_middle::ty::print::{with_crate_prefix, with_no_trimmed_paths};
use rustc_middle::ty::{AdtDef, GenericParamDefKind, TraitRef, Ty, TyKind, TypingEnv, Upcast};
use rydshift_ir::adt::Pointer;
use rydshift_ir::island::classification::crossing::{Access, Borrowed, HeldFor, Lend};
use rydshift_ir::island::classification::records::{
    KeptValue, Record, RecordCodec, RecordKey, Ways, Writer,
};
use rydshift_ir::island::classification::refusals::Why;
use rydshift_ir::island::classification::shape::Shape;
use rydshift_ir::island::shim::rooted::rooted;
use rydshift_ir::std_item::{StdTrait, StdType};

use super::lived::{lives_for_the_run, run_lived};
use super::records::named::generic_parts;
use super::{Crosser, Refused, Walked, is_global_allocator, is_marker, os_text};
use crate::resolve::selection::{holds, std_trait_def};

impl<'tcx> Crosser<'_, 'tcx> {
    /// Checks that a value of type `ty` is one an export can lend: what a reference refers to is
    /// read into a place the export holds, and what holds references is made around them. A
    /// value the island keeps is lent behind a reference where it is kept.
    pub(super) fn lent(&mut self, ty: Ty<'tcx>, walked: &mut Walked) -> Result<(), Refused> {
        let tcx = self.tcx();
        if run_lived(ty) || !self.borrows_beside_kept(ty) {
            return self.value(ty, walked, Ways::Lent);
        }
        match ty.kind() {
            TyKind::Ref(_, borrowed, mutability) => {
                let held = match borrowed.kind() {
                    TyKind::Slice(element) => *element,
                    _ => *borrowed,
                };
                match held.kind() {
                    TyKind::Str => Ok(()),
                    _ if os_text(tcx, held) && !mutability.is_mut() => Ok(()),
                    // So are the elements of a slice of them.
                    TyKind::Adt(adt, _) if self.handle(held, walked) => {
                        self.kept_codec(held, *adt, walked)
                    }
                    _ if mutability.is_mut() => {
                        self.where_it_is(Behind::Moved, |crosser| crosser.changed(held, walked))
                    }
                    _ => self.where_it_is(Behind::Shared, |crosser| crosser.lent(held, walked)),
                }
            }
            TyKind::Tuple(fields) => {
                self.tuple(fields.len());
                fields.iter().try_for_each(|field| self.lent(field, walked))
            }
            TyKind::Array(element, length) => match length.try_to_target_usize(tcx) {
                Some(_) => self.lent(*element, walked),
                None => Err(Refused::of(ty, Some(Why::UnknownLength))),
            },
            TyKind::Adt(adt, arguments) => match self.std_type(ty) {
                Some(
                    StdType::Option
                    | StdType::Poll
                    | StdType::Result
                    | StdType::ControlFlow
                    | StdType::Vec
                    | StdType::Box
                    | StdType::VecDeque
                    | StdType::LinkedList
                    | StdType::BinaryHeap
                    | StdType::BTreeMap
                    | StdType::BTreeSet
                    | StdType::HashMap
                    | StdType::HashSet
                    | StdType::Range
                    | StdType::RangeInclusive
                    | StdType::RangeFrom
                    | StdType::RangeTo
                    | StdType::RangeToInclusive
                    | StdType::Bound
                    | StdType::Reverse
                    | StdType::Wrapping
                    | StdType::Saturating,
                ) => arguments
                    .types()
                    .filter(|argument| !is_global_allocator(tcx, *argument))
                    .try_for_each(|argument| match argument.kind() {
                        TyKind::Slice(element) => self.lent(*element, walked),
                        // A box of one only a pointer knows the size of is where it is kept.
                        TyKind::Adt(adt, _)
                            if self.std_type(ty) == Some(StdType::Box)
                                && self.handle(argument, walked) =>
                        {
                            self.kept_codec(argument, *adt, walked)
                        }
                        _ => self.lent(argument, walked),
                    }),
                Some(
                    StdType::Cell
                    | StdType::RefCell
                    | StdType::OnceCell
                    | StdType::OnceLock
                    | StdType::Mutex
                    | StdType::RwLock
                    | StdType::Atomic,
                ) => self.value(ty, walked, Ways::Both),
                // Which it is, then what it borrows or owns.
                Some(StdType::Cow) => {
                    let (borrowed, owned) = self.cow_parts(ty)?;
                    self.lent(borrowed, walked)?;
                    self.lent(owned, walked)
                }
                Some(_) => Err(Refused::of(ty, None)),
                // A struct or an enum that borrows is lent field by field.
                None => self.borrowing_record(ty, *adt, arguments, walked, Ways::Lent),
            },
            _ => Err(Refused::of(ty, None)),
        }
    }

    /// Checks that a value of type `ty` is one an export can lend to be changed: read as any
    /// other, and given back as what the function left of it.
    fn changed(&mut self, ty: Ty<'tcx>, walked: &mut Walked) -> Result<(), Refused> {
        if self.borrows_beside_kept(ty) {
            self.lent(ty, walked)?;
            self.encoded(ty, walked)
        } else {
            self.value(ty, walked, Ways::Both)
        }
    }

    /// Whether `ty` lends anything to be changed, whose changes the export gives back.
    fn changes(&self, ty: Ty<'tcx>) -> bool {
        self.holds_within(ty, &mut Vec::new(), &|part| {
            matches!(part.kind(), TyKind::Ref(_, borrowed, mutability)
                if mutability.is_mut() && !self.handle(*borrowed, &mut Walked::default()))
        })
    }

    /// Whether `ty` borrows anything for as long as the program runs that the island does not
    /// keep once for each text read, outside the values it keeps: the export then holds what it
    /// lends for the rest of the run.
    pub(super) fn lasts(&self, ty: Ty<'tcx>, walked: &mut Walked) -> bool {
        let mut parts = ty.walk();
        let mut lasting = false;
        while let Some(part) = parts.next() {
            match part.as_type() {
                // What a cell holds crosses as the cell's value, a reference in it as the place
                // it refers to, which each side keeps by its number for as long as it is reached.
                Some(part)
                    if run_lived(part)
                        || is_marker(part)
                        || self.is_cell(part)
                        || self.handle(part, walked) =>
                {
                    parts.skip_current_subtree();
                }
                Some(part) => {
                    if let TyKind::Adt(adt, _) = part.kind() {
                        lasting |= self.lasting_records.contains(&adt.did());
                    }
                }
                None => {
                    lasting |= part.as_region().is_some_and(|region| region.is_static());
                }
            }
        }
        lasting
    }

    /// Whether a cell in `ty` holds what borrows for as long as the program runs.
    fn lasts_in_cell(&self, ty: Ty<'tcx>) -> bool {
        ty.walk()
            .filter_map(|part| part.as_type())
            .filter(|part| self.is_cell(*part))
            .any(|cell| {
                cell.walk()
                    .any(|part| part.as_region().is_some_and(|region| region.is_static()))
            })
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
        if access == Access::Mutable && self.std_type(held) == Some(StdType::Formatter) {
            return Ok(Lend::Formatter);
        }
        if let TyKind::Ref(_, borrowed, mutability) = ty.kind()
            && mutability.is_mut()
        {
            // What is changed is written back.
            let changed = match borrowed.kind() {
                TyKind::Str => Shape::ENCODED,
                _ if self.borrows_beside_kept(*borrowed) => Shape::ENCODED,
                TyKind::Slice(element) => {
                    Shape::holding(self.taken(*element, walked, Ways::Both)?, Shape::Slice)
                }
                _ => self.taken(*borrowed, walked, Ways::Both)?,
            };
            if !changed.is_encoded() {
                return Ok(Lend::ChangedParts(changed));
            }
        }
        if self.borrows_beside_kept(ty) {
            self.where_it_is(Behind::Moved, |crosser| crosser.lent(ty, walked))?;
            let changed = self.changes(ty);
            let lasts = self.lasts(ty, walked);
            if changed && lasts {
                return Err(Refused::of(ty, Some(Why::Static)));
            }
            // A reference a cell holds for the rest of the run is the place it refers to, which
            // each side keeps by its number, read through what is held for as long.
            let in_cell = self.lasts_in_cell(ty);
            return Ok(Lend::Lent {
                changed,
                held: if lasts || in_cell {
                    HeldFor::Run
                } else {
                    HeldFor::Call
                },
            });
        }
        let taken = self.taken(ty, walked, Ways::Lent)?;
        Ok(if taken.is_encoded() {
            Lend::Owned
        } else {
            Lend::Taken(taken)
        })
    }

    /// Checks that `adt`, whose values the island keeps, is read as a copy of the value the
    /// handle the host writes reaches, inside what is lent behind a shared reference or shared.
    /// One that changes through a shared reference has its handle lead to the copy meanwhile,
    /// which another thread that reaches the value where it was would not know.
    pub(super) fn kept_copy(
        &mut self,
        ty: Ty<'tcx>,
        adt: AdtDef<'tcx>,
        walked: &mut Walked,
    ) -> Result<(), Refused> {
        let env = TypingEnv::fully_monomorphized();
        let follows = || {
            adt.did().is_local()
                && self.writer == Writer::Own
                && std_trait_def(self.tcx(), StdTrait::Sync).is_some_and(|sync| {
                    let bound = TraitRef::new(self.tcx(), sync, [ty]).upcast(self.tcx());
                    !holds(self.tcx(), env, bound)
                })
        };
        if !ty.is_freeze(self.tcx(), env) && !follows() {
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
        let instances = self.instance_record(ty)?;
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
                run_lived: BTreeSet::new(),
                lasting: false,
                place,
                relay: Default::default(),
                codec: RecordCodec::Kept {
                    lifetimes,
                    value: if self.copied(ty) {
                        KeptValue::Copy
                    } else if tcx
                        .type_of(adt.did())
                        .instantiate_identity()
                        .skip_normalization()
                        .is_freeze(tcx, TypingEnv::non_body_analysis(tcx, adt.did()))
                    {
                        KeptValue::Frozen
                    } else {
                        KeptValue::Changing
                    },
                    pointer: if ty.is_sized(tcx, TypingEnv::fully_monomorphized()) {
                        Pointer::Thin
                    } else {
                        Pointer::Wide
                    },
                    instances: instances.instances(),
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
