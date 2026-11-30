//! What an Apple binding gives, converted from what Swift gives: at once, thrown, or awaited.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::Ty;
use rustc_span::Span;
use rydshift_ir::host::swift::{Completion, Conversion};

use crate::resolve::body::BodyResolver;
use crate::resolve::host::attribute::{AppleBinding, AppleOperation};

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// How what the operation of `binding`, the binding `def_id`, gives crosses back as
    /// `output`, the Rust type the binding gives.
    pub(super) fn given(
        &self,
        binding: &AppleBinding,
        def_id: DefId,
        output: Ty<'tcx>,
        span: Span,
    ) -> Option<Conversion> {
        let resolver = self.resolver;
        // What Swift gives is copied into Rust's representation, and borrows nothing.
        if output.is_ref() {
            resolver.error(
                span,
                format!("rydshift: an Apple binding gives `{output}`, a borrow: what Swift gives is copied, and given as a value"),
            );
            return None;
        }
        // What Swift awaits is given as the future of it, whose first poll starts the call.
        let (output, declared) = match binding.completion {
            Completion::Returned => (output, resolver.declared_generic(def_id, None)),
            Completion::Awaited => {
                let Some(awaited) = self.awaited_of(output) else {
                    resolver.error(
                        span,
                        "rydshift: a binding Swift awaits gives `Pending` of what the operation gives",
                    );
                    return None;
                };
                let declared = resolver
                    .declared_generic(def_id, None)
                    .and_then(|declared| self.awaited_of(declared));
                (awaited, declared)
            }
        };
        // A detection gives Rust's own value of what it detects.
        match binding.operation {
            AppleOperation::Detect(_) | AppleOperation::DetectAvailable => {
                return Some(Conversion::Same);
            }
            AppleOperation::Initializer(_)
            | AppleOperation::Method(_)
            | AppleOperation::StaticMethod(_)
            | AppleOperation::Function { .. }
            | AppleOperation::Property { .. }
            | AppleOperation::StaticProperty { .. }
            | AppleOperation::Subscript { .. }
            | AppleOperation::Upcast
            | AppleOperation::Downcast
            | AppleOperation::Identical
            | AppleOperation::Identity => {}
        }
        if !binding.throws {
            return match declared {
                Some(declared) => resolver.declared_conversion(def_id, declared, span),
                None => resolver.swift_conversion(output, span),
            };
        }
        let Some(value) = self.thrown(output) else {
            resolver.error(
                span,
                "rydshift: an Apple binding that throws gives `Result<T, Error>`, `Error` what it throws",
            );
            return None;
        };
        Some(Conversion::Throws(Box::new(
            resolver.swift_conversion(value, span)?,
        )))
    }
}
