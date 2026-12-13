//! The payloads of `io::Error` that cross as their values: the structs and enums of the crate's
//! an error may hold, each walked both ways wherever an error crosses. One that crosses does so
//! as its value, so the side that holds the error holds the payload as its very type; one that
//! does not stays where it was made, held by its handle.

use rustc_middle::ty::{TraitRef, Ty, TyKind, TypingEnv, Upcast};
use rustc_span::sym;
use rydshift_ir::call::TypeIdentity;
use rydshift_ir::island::classification::records::{Ways, Writer};
use rydshift_ir::std_item::StdTrait;

use super::lending::Behind;
use super::proxies::values::is_values_module;
use super::{Crosser, Walked};
use crate::resolve::selection::{holds, std_trait_def};

impl<'tcx> Crosser<'_, 'tcx> {
    /// Walks each type of the crate an `io::Error` that crosses may hold as its payload, where
    /// this crate's codec reads the error: the table that reads one is the crate's own.
    pub(super) fn payloads_crossing(&mut self, walked: &mut Walked) {
        if self.writer != Writer::Own {
            return;
        }
        for ty in self.payload_types() {
            let TyKind::Adt(adt, _) = ty.kind() else {
                continue;
            };
            let Some(symbol) = self.resolver.symbol_of(adt.did()) else {
                continue;
            };
            let mut crossed = Walked::default();
            // One that cannot cross as its value is held by its handle, as any payload is.
            let value = self.where_it_is(Behind::Owned, |crosser| {
                crosser.value(ty, &mut crossed, Ways::Both)
            });
            if value.is_err() {
                continue;
            }
            walked.records.extend(crossed.records);
            walked.handles.extend(crossed.handles);
            if walked.pointer_sized.is_none() {
                walked.pointer_sized = crossed.pointer_sized;
            }
            self.payloads
                .insert(symbol, TypeIdentity(self.tcx().type_id_hash(ty).as_u128()));
        }
    }

    /// The structs and enums of the crate an `io::Error` may hold as its payload: those of no
    /// parameters that implement `Error` and may be sent and shared between threads, as
    /// `io::Error::new` requires.
    fn payload_types(&mut self) -> Vec<Ty<'tcx>> {
        if let Some(found) = &self.payload_types {
            return found.clone();
        }
        let tcx = self.tcx();
        let typing_env = TypingEnv::fully_monomorphized();
        let traits = [
            std_trait_def(tcx, StdTrait::Error),
            tcx.get_diagnostic_item(sym::Send),
            tcx.get_diagnostic_item(sym::Sync),
        ];
        let found: Vec<Ty<'tcx>> = match traits {
            [Some(error), Some(send), Some(sync)] => tcx
                .trait_impls_of(error)
                .non_blanket_impls()
                .values()
                .flatten()
                .filter_map(|implementation| implementation.as_local())
                .map(|implementation| {
                    tcx.type_of(implementation)
                        .instantiate_identity()
                        .skip_normalization()
                })
                // An island value's type stands for a value of the island's, which an error the
                // island makes holds as that value's own type.
                .filter(|ty| {
                    matches!(ty.kind(), TyKind::Adt(adt, arguments)
                    if arguments.is_empty()
                        && adt.did().as_local().is_some_and(|local| {
                            !is_values_module(tcx, tcx.local_parent(local))
                        }))
                })
                .filter(|ty| {
                    [send, sync].into_iter().all(|bound| {
                        holds(
                            tcx,
                            typing_env,
                            TraitRef::new(tcx, bound, [*ty]).upcast(tcx),
                        )
                    })
                })
                .collect(),
            _ => Vec::new(),
        };
        self.payload_types = Some(found.clone());
        found
    }
}
