//! The types of a worker's messages, read where the worker is spawned.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, GenericArgsRef, Ty, TyKind, Unnormalized};
use rustc_span::Span;
use rydshift_ir::host::web::WorkerEntry;
use rydshift_ir::std_item::StdType;

use crate::resolve::body::BodyResolver;
use crate::resolve::paths::std_path;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The types of the messages of a worker spawned with the type arguments `generic_args`:
    /// what it is sent, then what it sends. The function it runs is the one the value handed
    /// is, which the module written beside each place a function becomes one names
    /// (`WorkerEntry::reified`).
    pub(super) fn worker_entry(
        &self,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Option<WorkerEntry> {
        let resolver = self.resolver;
        let mut messages = generic_args.types();
        let (Some(sent), Some(answered)) = (messages.next(), messages.next()) else {
            resolver.error(span, "rydshift: a worker without the types of its messages");
            return None;
        };
        for message in [sent, answered] {
            if let Some(part) = self.uncopied(message, &mut Vec::new()) {
                let whole = if part == message {
                    String::new()
                } else {
                    format!(", in `{message}`")
                };
                resolver.error(
                    span,
                    format!(
                        "rydshift: a worker's messages cross as bytes, and `{part}` has none{whole}"
                    ),
                );
                return None;
            }
        }
        Some(WorkerEntry {
            sent: self.ty(sent, span),
            answered: self.ty(answered, span),
        })
    }

    /// The part of `ty` that has no bytes to cross as, if one: what the codec of a message
    /// writes is a scalar, text, a vector, an option, a result, a tuple, a box, or a struct or
    /// an enum of the crate made of those. A decoded value has the ordinary runtime shape, so
    /// generated drop glue can run its destructor.
    fn uncopied(&self, ty: Ty<'tcx>, within: &mut Vec<DefId>) -> Option<Ty<'tcx>> {
        let tcx = self.resolver.tcx;
        let ty = tcx
            .try_normalize_erasing_regions(self.typing_env, Unnormalized::new_wip(ty))
            .unwrap_or(ty);
        match ty.kind() {
            TyKind::Bool
            | TyKind::Char
            | TyKind::Int(_)
            | TyKind::Uint(_)
            | TyKind::Float(_)
            | TyKind::Str => None,
            TyKind::Tuple(fields) => fields.iter().find_map(|field| self.uncopied(field, within)),
            TyKind::Ref(_, pointee, ty::Mutability::Not) => self.uncopied(*pointee, within),
            TyKind::Slice(element) | TyKind::Array(element, _) => self.uncopied(*element, within),
            TyKind::Adt(adt, args) => match StdType::parse(&std_path(tcx, adt.did())) {
                Some(StdType::String | StdType::FmtError) => None,
                // What it holds, not the allocator a vector or a box also names.
                Some(StdType::Vec | StdType::Option | StdType::Box) => args
                    .types()
                    .next()
                    .and_then(|held| self.uncopied(held, within)),
                Some(StdType::HashMap) => {
                    let parts: Vec<Ty<'tcx>> = args.types().collect();
                    match parts.as_slice() {
                        [key, value, state, _allocator]
                            if self.random_state(*state) && self.fixed_map_key(*key) =>
                        {
                            self.uncopied(*key, within)
                                .or_else(|| self.uncopied(*value, within))
                        }
                        _ => Some(ty),
                    }
                }
                Some(StdType::Result) => args
                    .types()
                    .take(2)
                    .find_map(|held| self.uncopied(held, within)),
                _ if adt.did().is_local() && !within.contains(&adt.did()) => {
                    within.push(adt.did());
                    let part = adt.all_fields().find_map(|field| {
                        self.uncopied(field.ty(tcx, args).skip_normalization(), within)
                    });
                    let _left = within.pop();
                    part
                }
                _ => Some(ty),
            },
            _ => Some(ty),
        }
    }

    /// Whether the TypeScript runtime has fixed `Hash` and `PartialEq` records for `ty`.
    fn fixed_map_key(&self, ty: Ty<'tcx>) -> bool {
        let tcx = self.resolver.tcx;
        let ty = tcx
            .try_normalize_erasing_regions(self.typing_env, Unnormalized::new_wip(ty))
            .unwrap_or(ty)
            .peel_refs();
        match ty.kind() {
            TyKind::Bool | TyKind::Char | TyKind::Int(_) | TyKind::Uint(_) | TyKind::Str => true,
            TyKind::Adt(adt, _) => {
                StdType::parse(&std_path(tcx, adt.did())) == Some(StdType::String)
            }
            _ => false,
        }
    }

    fn random_state(&self, ty: Ty<'tcx>) -> bool {
        let tcx = self.resolver.tcx;
        let ty = tcx
            .try_normalize_erasing_regions(self.typing_env, Unnormalized::new_wip(ty))
            .unwrap_or(ty);
        matches!(ty.kind(), TyKind::Adt(adt, _) if StdType::parse(&std_path(tcx, adt.did())) == Some(StdType::RandomState))
    }
}
