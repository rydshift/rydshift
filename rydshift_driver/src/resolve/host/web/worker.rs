//! A worker's function and the types of its messages, read where the worker is spawned.

use rustc_hir::def_id::DefId;
use rustc_middle::thir::{ExprId, ExprKind};
use rustc_middle::ty::{self, GenericArgsRef, Ty, TyKind, Unnormalized};
use rustc_span::Span;
use rydshift_ir::host::web::WorkerEntry;
use rydshift_ir::std_item::StdType;

use crate::resolve::body::BodyResolver;
use crate::resolve::calls::CallOperands;
use crate::resolve::paths::std_path;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The function a worker spawned with `operands` runs, and the types of its messages,
    /// which `generic_args` gives: what it is sent, then what it sends.
    pub(super) fn worker_entry(
        &self,
        operands: &CallOperands<'_>,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Option<WorkerEntry> {
        let resolver = self.resolver;
        let tcx = resolver.tcx;
        let entry = match operands {
            CallOperands::Thir(arguments) => arguments
                .get(1)
                .and_then(|argument| self.named_function(*argument)),
            CallOperands::Resolved(_) => None,
        };
        let Some(entry) = entry else {
            resolver.error(
                span,
                "rydshift: a worker runs a function of the crate, named where the worker is spawned",
            );
            return None;
        };
        // The worker's module is written beside the module of its function, which it imports.
        let Some(local) = entry.as_local() else {
            resolver.error(
                span,
                "rydshift: a worker runs a function of the crate that spawns it",
            );
            return None;
        };
        if !tcx.effective_visibilities(()).is_reachable(local) {
            resolver.error(
                span,
                format!(
                    "rydshift: `{}` runs in a worker, whose module imports it: it is public",
                    tcx.def_path_str(entry)
                ),
            );
            return None;
        }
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
            entry: resolver.symbol_of(entry)?,
            sent: self.ty(sent, span),
            answered: self.ty(answered, span),
        })
    }

    /// The function `argument` names, through what only passes it on.
    fn named_function(&self, argument: ExprId) -> Option<DefId> {
        let expression = &self.thir[argument];
        match &expression.kind {
            ExprKind::Scope { value, .. } | ExprKind::PointerCoercion { source: value, .. } => {
                self.named_function(*value)
            }
            _ => match expression.ty.kind() {
                TyKind::FnDef(function, _) => Some(*function),
                _ => None,
            },
        }
    }

    /// The part of `ty` that has no bytes to cross as, if one: what the codec of a message
    /// writes is a scalar, text, a vector, an option, a result, a tuple, a box, or a struct or
    /// an enum of the crate made of those, with no destructor and no parameters.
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
                Some(StdType::String) => None,
                // What it holds, not the allocator a vector or a box also names.
                Some(StdType::Vec | StdType::Option | StdType::Box) => args
                    .types()
                    .next()
                    .and_then(|held| self.uncopied(held, within)),
                Some(StdType::Result) => args
                    .types()
                    .take(2)
                    .find_map(|held| self.uncopied(held, within)),
                _ if adt.did().is_local()
                    && args.is_empty()
                    && !adt.has_dtor(tcx)
                    && !within.contains(&adt.did()) =>
                {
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
}
