//! How what a function gives back crosses, and the values in it that stay in the island.

use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::{IsRigid, Region, Ty, TyKind, TypingEnv, Unnormalized};
use rydshift_ir::island::classification::crossing::{Given, Lend};
use rydshift_ir::island::classification::records::Ways;
use rydshift_ir::island::classification::refusals::Why;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::StdAssociatedType;

use super::records::holds_borrow;
use super::{Crosser, LONGEST_TUPLE, Refused, Walked, is_global_allocator, os_text};
use crate::resolve::paths::std_path;
use crate::resolve::selection::std_trait_def;

impl<'tcx> Crosser<'_, 'tcx> {
    /// Whether `ty` is a type whose values stay in an island: the type, when one can be held
    /// by a handle, and why not when it cannot.
    pub(super) fn handle(&self, ty: Ty<'tcx>, walked: &mut Walked) -> Option<Result<(), Refused>> {
        let TyKind::Adt(adt, _) = ty.kind() else {
            return None;
        };
        let symbol = self.resolver.symbol_of(adt.did())?;
        Some(match self.handles.get(&symbol)? {
            Ok(_) => {
                walked.handles.insert(symbol);
                Ok(())
            }
            Err(why) => Err(Refused::of(ty, Some(why.clone()))),
        })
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
        if let Some(handle) = self.handle(ty, walked) {
            return handle.map(|()| Given::Handle);
        }
        match ty.kind() {
            TyKind::Ref(_, _, mutability) if mutability.is_mut() => Err(Refused::of(ty, None)),
            TyKind::Ref(_, borrowed, _) => {
                if let Some(handle) = self.handle(*borrowed, walked) {
                    return handle.map(|()| Given::Shown);
                }
                // An error trait object stays where it is, for the host to format.
                if self.error_object(*borrowed) {
                    return Ok(Given::ShownError);
                }
                // A slice of values the island keeps stays where it is.
                if let TyKind::Slice(element) = borrowed.kind()
                    && let Some(handle) = self.handle(*element, walked)
                {
                    return handle.map(|()| Given::ShownElements);
                }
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
                    _ if holds_borrow(tcx, ty, &mut Vec::new()) => {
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

    /// Checks that no value the island keeps, among what `def` gives back, is generic over a
    /// lifetime of a parameter lent as bytes, as `lends` lends them: such a value may borrow
    /// what the export holds, which is gone once the call returns. So may a reference to an
    /// error trait object, which stays in the island, and one to what holds an `io::Error`,
    /// given back as a reference to the error's payload. A reference to a value the island keeps,
    /// or to a slice of them, borrows nothing lent as bytes, which never holds one.
    pub(super) fn borrows_lent(&self, def: LocalDefId, lends: &[Lend]) -> Result<(), Refused> {
        let tcx = self.tcx();
        let declared = tcx
            .fn_sig(def)
            .instantiate_identity()
            .skip_normalization()
            .skip_binder();
        let lent: Vec<Region<'tcx>> = declared
            .inputs()
            .iter()
            .zip(lends)
            .filter(|(_, lend)| !matches!(lend, Lend::Handle(_) | Lend::Elements(_)))
            .flat_map(|(input, _)| input.walk().filter_map(|part| part.as_region()))
            .filter(|region| !region.is_static())
            .collect();
        let output = declared.output();
        output
            .walk()
            .filter_map(|part| part.as_type())
            .filter_map(|part| {
                let why = match part.kind() {
                    TyKind::Ref(_, borrowed, _) if self.error_object(*borrowed) => Why::BorrowsLent,
                    TyKind::Ref(_, borrowed, _) if self.holds_io_error(*borrowed) => Why::ShowsLent,
                    _ if self
                        .handle(part, &mut Walked::default())
                        .is_some_and(|handle| handle.is_ok()) =>
                    {
                        Why::BorrowsLent
                    }
                    _ => return None,
                };
                Some((part, why))
            })
            .find(|(kept, _)| {
                kept.walk()
                    .filter_map(|part| part.as_region())
                    .any(|region| lent.contains(&region))
            })
            .map_or(Ok(()), |(kept, why)| {
                Err(Refused::of(
                    tcx.erase_and_anonymize_regions(kept),
                    Some(why),
                ))
            })
    }

    /// Whether `ty` holds an `io::Error` at any depth, in what it is generic over or in the
    /// fields of a struct or an enum.
    fn holds_io_error(&self, ty: Ty<'tcx>) -> bool {
        self.holds_io_error_within(ty, &mut Vec::new())
    }

    fn holds_io_error_within(&self, ty: Ty<'tcx>, seen: &mut Vec<Ty<'tcx>>) -> bool {
        if seen.contains(&ty) {
            return false;
        }
        seen.push(ty);
        let tcx = self.tcx();
        ty.walk().filter_map(|part| part.as_type()).any(|part| {
            if self.std_type(part) == Some(StdType::IoError) {
                return true;
            }
            match part.kind() {
                TyKind::Adt(adt, arguments) if self.std_type(part).is_none() => {
                    adt.all_fields().any(|field| {
                        self.holds_io_error_within(
                            field.ty(tcx, arguments).skip_normalization(),
                            seen,
                        )
                    })
                }
                _ => false,
            }
        })
    }

    /// Whether `ty` is `dyn Error`, with no trait but auto traits beside it.
    fn error_object(&self, ty: Ty<'tcx>) -> bool {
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
