//! How what a function gives back crosses, and the values in it that stay in the island.

use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::{Region, Ty, TyKind};
use rydshift_ir::island::classification::{Given, Lend, Why};
use rydshift_ir::std_item::StdType;

use super::{Crosser, LONGEST_TUPLE, Refused, Walked, borrows, os_text};
use crate::resolve::paths::std_path;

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
    /// the island keeps, or a reference to one, is given by itself or as the value of an
    /// option or a result.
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
            TyKind::Tuple(fields) if fields.len() <= LONGEST_TUPLE => fields
                .iter()
                .try_for_each(|field| self.encoded(field, walked))
                .map(|()| Given::Encoded),
            TyKind::Array(element, _) if borrows(ty) => {
                self.encoded(*element, walked).map(|()| Given::Encoded)
            }
            TyKind::Adt(adt, arguments) => {
                let mut arguments = arguments.types();
                let mut next = |crosser: &mut Self| match arguments.next() {
                    Some(argument) => crosser.given(argument, walked),
                    None => Err(Refused::of(ty, None)),
                };
                match StdType::parse(&std_path(tcx, adt.did())) {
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
                    Some(StdType::Vec | StdType::Box) if borrows(ty) => match next(self)? {
                        Given::Encoded => Ok(Given::Encoded),
                        Given::Handle
                        | Given::Shown
                        | Given::ShownElements
                        | Given::Option(_)
                        | Given::Result(..) => Err(Refused::of(ty, Some(Why::Held))),
                    },
                    _ if borrows(ty) => Err(Refused::of(ty, None).seeding(self.holdable(*adt))),
                    _ => self.value(ty, walked).map(|()| Given::Encoded),
                }
            }
            _ => self.value(ty, walked).map(|()| Given::Encoded),
        }
    }

    /// Checks that no value the island keeps, among what `def` gives back, is generic over a
    /// lifetime of a parameter lent as bytes, as `lends` lends them: such a value may borrow
    /// what the export holds, which is gone once the call returns. A reference to a value the
    /// island keeps, or to a slice of them, borrows nothing lent as bytes, which never holds
    /// one.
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
            .filter(|part| {
                let mut walked = Walked::default();
                self.handle(*part, &mut walked)
                    .is_some_and(|handle| handle.is_ok())
            })
            .find(|handle| {
                handle
                    .walk()
                    .filter_map(|part| part.as_region())
                    .any(|region| lent.contains(&region))
            })
            .map_or(Ok(()), |handle| {
                Err(Refused::of(
                    tcx.erase_and_anonymize_regions(handle),
                    Some(Why::BorrowsLent),
                ))
            })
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
