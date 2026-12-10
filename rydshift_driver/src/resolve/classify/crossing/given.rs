//! How what a function gives back crosses, and the values in it that stay in the island.

use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::{IsRigid, Region, Ty, TyKind, TypingEnv, Unnormalized};
use rydshift_ir::island::classification::crossing::{Given, Lend};
use rydshift_ir::island::classification::records::Ways;
use rydshift_ir::island::classification::refusals::Why;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::StdAssociatedType;

use super::{Crosser, LONGEST_TUPLE, Refused, Walked, is_global_allocator, os_text};
use crate::resolve::paths::std_path;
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
    /// the island keeps, or a reference to one, is given by itself or as a part of an option, a
    /// result, a tuple, a vector, a box or an array, each moved into a box of its own.
    pub(super) fn given(&mut self, ty: Ty<'tcx>, walked: &mut Walked) -> Result<Given, Refused> {
        let tcx = self.tcx();
        if self.handle(ty, walked) {
            return Ok(Given::Handle);
        }
        match ty.kind() {
            TyKind::Ref(_, _, mutability) if mutability.is_mut() => Err(Refused::of(ty, None)),
            TyKind::Ref(_, borrowed, _) => {
                if self.handle(*borrowed, walked) {
                    return Ok(Given::Shown);
                }
                // An error trait object stays where it is, for the host to format.
                if self.error_object(*borrowed) {
                    return Ok(Given::ShownError);
                }
                // A slice of values the island keeps stays where it is.
                if let TyKind::Slice(element) = borrowed.kind()
                    && self.handle(*element, walked)
                {
                    return Ok(Given::ShownElements);
                }
                self.addressed(ty, *borrowed)?;
                // The program reads what the reference refers to and holds none of it: a shared
                // allocation in it is shown, which the island holds still.
                match borrowed.kind() {
                    TyKind::Str => Ok(()),
                    TyKind::Slice(element) => self.encoded(*element, walked),
                    _ if os_text(tcx, *borrowed) => Ok(()),
                    _ => self.encoded(*borrowed, walked),
                }
                .map(|()| Given::Encoded)
            }
            TyKind::Tuple(fields) if fields.len() <= LONGEST_TUPLE => {
                let fields = fields
                    .iter()
                    .map(|field| self.given(field, walked))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(if fields.iter().all(Given::is_encoded) {
                    Given::Encoded
                } else {
                    Given::Tuple(fields)
                })
            }
            TyKind::Array(element, length) => {
                if length.try_to_target_usize(tcx).is_none() {
                    return Err(Refused::of(ty, Some(Why::UnknownLength)));
                }
                Ok(match self.given(*element, walked)? {
                    Given::Encoded => Given::Encoded,
                    element => Given::Array(Box::new(element)),
                })
            }
            TyKind::Adt(adt, arguments) => {
                let mut arguments = arguments.types();
                let mut next = |crosser: &mut Self| match arguments.next() {
                    Some(argument) => crosser.given(argument, walked),
                    None => Err(Refused::of(ty, None)),
                };
                match StdType::parse(&std_path(tcx, adt.did())) {
                    Some(StdType::Cow) => self.cow(ty, walked).map(|()| Given::Encoded),
                    Some(StdType::IoError) => {
                        self.payloads_crossing(walked);
                        Ok(Given::Encoded)
                    }
                    Some(StdType::FromUtf8Error) => Ok(Given::Encoded),
                    Some(StdType::Option) => {
                        let value = next(self)?;
                        Ok(if value.is_encoded() {
                            Given::Encoded
                        } else {
                            Given::Option(Box::new(value))
                        })
                    }
                    Some(StdType::Result) => {
                        let (value, failure) = (next(self)?, next(self)?);
                        Ok(if value.is_encoded() && failure.is_encoded() {
                            Given::Encoded
                        } else {
                            Given::Result(Box::new(value), Box::new(failure))
                        })
                    }
                    Some(StdType::ControlFlow) => {
                        let (broken, continued) = (next(self)?, next(self)?);
                        Ok(if broken.is_encoded() && continued.is_encoded() {
                            Given::Encoded
                        } else {
                            Given::ControlFlow(Box::new(broken), Box::new(continued))
                        })
                    }
                    // What makes room for the elements must be the codec's own.
                    Some(standard @ (StdType::Vec | StdType::Box)) => {
                        // A box holds text or a slice as their bytes.
                        let element = match arguments.next().map(|held| (held, held.kind())) {
                            Some((_, TyKind::Str)) if standard == StdType::Box => Given::Encoded,
                            Some((_, TyKind::Slice(element))) if standard == StdType::Box => {
                                self.encoded(*element, walked)?;
                                Given::Encoded
                            }
                            Some((held, _)) => self.given(held, walked)?,
                            None => return Err(Refused::of(ty, None)),
                        };
                        if arguments
                            .next()
                            .is_some_and(|allocator| !is_global_allocator(tcx, allocator))
                        {
                            return Err(Refused::of(ty, None));
                        }
                        Ok(match (element, standard) {
                            (Given::Encoded, _) => Given::Encoded,
                            (element, StdType::Box) => Given::Box(Box::new(element)),
                            (element, _) => Given::Vec(Box::new(element)),
                        })
                    }
                    // A struct or an enum that borrows, at any depth, is written field by field,
                    // each as what it borrows. One that cannot be could be kept in the island.
                    _ if self.holds_borrow(ty) => {
                        let TyKind::Adt(_, all) = ty.kind() else {
                            return Err(Refused::of(ty, None));
                        };
                        self.borrowing_record(ty, *adt, all, walked, Ways::Given)
                            .map(|()| Given::Encoded)
                            .map_err(|refused| refused.seeding(self.holdable(*adt)))
                    }
                    _ => self.value(ty, walked, Ways::Given).map(|()| Given::Encoded),
                }
            }
            _ => self.value(ty, walked, Ways::Given).map(|()| Given::Encoded),
        }
    }

    /// Keeps what each value the island keeps, among what `def` gives back, may borrow of the
    /// parameters lent as bytes, as `lends` lends them, for as long as the value lives: what the
    /// export holds is otherwise gone once the call returns. What is lent shared is kept by the
    /// values the call gives (`Lend::Kept`); what is changed and written back, and what holds an
    /// `io::Error`, whose payload is the host's for the call alone, cannot be. A reference to an
    /// error trait object, which stays in the island, or to what holds an `io::Error`, may borrow
    /// nothing lent as bytes. A reference to a value the island keeps, or to a slice of them,
    /// borrows through the reference, which may point into bytes it was lent, as a value made of
    /// them by a cast of its pointer does; one to a borrow of such a value borrows the export's
    /// borrow through its outer references. Nor is what holds a value the island keeps kept so:
    /// it is lent as a copy, which no handle may stand for.
    pub(super) fn keep_lent(&self, def: LocalDefId, lends: &mut [Lend]) -> Result<(), Refused> {
        let tcx = self.tcx();
        let declared = tcx
            .fn_sig(def)
            .instantiate_identity()
            .skip_normalization()
            .skip_binder();
        let regions = |ty: Ty<'tcx>| -> Vec<Region<'tcx>> {
            ty.walk()
                .filter_map(|part| part.as_region())
                .filter(|region| !region.is_static())
                .collect()
        };
        for part in declared.output().walk().filter_map(|part| part.as_type()) {
            let borrowing = match part.kind() {
                TyKind::Ref(_, borrowed, _) if self.error_object(*borrowed) => {
                    Borrowing::Never(Why::BorrowsLent)
                }
                TyKind::Ref(_, borrowed, _) if self.holds_io_error(*borrowed) => {
                    Borrowing::Never(Why::ShowsLent)
                }
                TyKind::Ref(_, borrowed, _) if self.kept_behind(*borrowed) => Borrowing::Kept,
                _ if self.handle(part, &mut Walked::default()) => Borrowing::Kept,
                _ => continue,
            };
            let borrowed = regions(part);
            for (input, lend) in declared.inputs().iter().zip(lends.iter_mut()) {
                // A reference to a borrow of a value the island keeps borrows the export's
                // borrow through its outer references alone.
                let lent = match lend {
                    Lend::Handle(_) | Lend::Elements(_) => Vec::new(),
                    Lend::HandleReferenced(through) => outer_regions(*input, *through),
                    Lend::Owned
                    | Lend::Lent
                    | Lend::Referenced
                    | Lend::LentElements
                    | Lend::Kept
                    | Lend::Changed
                    | Lend::Formatter
                    | Lend::Proxy { .. } => regions(*input),
                };
                if !lent.iter().any(|region| borrowed.contains(region)) {
                    continue;
                }
                let why = match &borrowing {
                    Borrowing::Kept => match lend {
                        Lend::Lent | Lend::Kept
                            if !self.holds_io_error(*input) && !self.holds_kept(*input) =>
                        {
                            *lend = Lend::Kept;
                            continue;
                        }
                        Lend::Owned
                        | Lend::Lent
                        | Lend::Referenced
                        | Lend::LentElements
                        | Lend::Kept
                        | Lend::Changed
                        | Lend::Handle(_)
                        | Lend::HandleReferenced(_)
                        | Lend::Elements(_)
                        | Lend::Formatter
                        | Lend::Proxy { .. } => Why::BorrowsLent,
                    },
                    Borrowing::Never(why) => why.clone(),
                };
                return Err(Refused::of(
                    tcx.erase_and_anonymize_regions(part),
                    Some(why),
                ));
            }
        }
        Ok(())
    }

    /// Whether `ty` is a value the island keeps, or a slice of them, which a reference reaches
    /// where they are.
    fn kept_behind(&self, ty: Ty<'tcx>) -> bool {
        let held = match ty.kind() {
            TyKind::Slice(element) => *element,
            _ => ty,
        };
        self.handle(held, &mut Walked::default())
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
                TyKind::Adt(adt, arguments) if self.std_type(part).is_none() => {
                    adt.all_fields().any(|field| {
                        self.holds_within(
                            field.ty(tcx, arguments).skip_normalization(),
                            seen,
                            found,
                        )
                    })
                }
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
    /// or owns: what `ToOwned` of what it borrows makes.
    fn cow(&mut self, ty: Ty<'tcx>, walked: &mut Walked) -> Result<(), Refused> {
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
        self.encoded(
            Ty::new_imm_ref(tcx, tcx.lifetimes.re_erased, borrowed),
            walked,
        )?;
        self.encoded(owned, walked)
    }

    /// Checks that `ty`, a part of what a function gives back, crosses as bytes.
    pub(super) fn encoded(&mut self, ty: Ty<'tcx>, walked: &mut Walked) -> Result<(), Refused> {
        if self.given(ty, walked)?.is_encoded() {
            Ok(())
        } else {
            Err(Refused::of(ty, Some(Why::Held)))
        }
    }
}

/// What a part of what an island function gives back may borrow of what it was lent as bytes.
enum Borrowing {
    /// What it borrows is kept for as long as it lives.
    Kept,
    /// It may borrow none of it, for the reason given.
    Never(Why),
}

/// The regions of the outermost `through` shared references of `ty`, in order.
fn outer_regions(ty: Ty<'_>, through: u32) -> Vec<Region<'_>> {
    let mut regions = Vec::new();
    let mut current = ty;
    for _ in 0..through {
        let TyKind::Ref(region, inner, _) = current.kind() else {
            break;
        };
        if !region.is_static() {
            regions.push(*region);
        }
        current = *inner;
    }
    regions
}
