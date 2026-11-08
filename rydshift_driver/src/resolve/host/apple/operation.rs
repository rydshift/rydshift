//! The operation Swift performs for an Apple binding: what it calls, reads or converts.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::Ty;
use rustc_span::Span;
use rydshift_ir::host::swift::{Detection, SwiftHostType, SwiftOperation};

use crate::resolve::body::BodyResolver;
use crate::resolve::host::attribute::AppleOperation;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// What Swift performs for the binding `def_id`, whose operation is `operation` and which
    /// gives `output`.
    pub(super) fn swift_operation(
        &self,
        operation: AppleOperation,
        def_id: DefId,
        output: Ty<'tcx>,
        span: Span,
    ) -> Option<SwiftOperation> {
        let owner = || self.owner(def_id, span);
        Some(match operation {
            AppleOperation::Initializer(_) => SwiftOperation::Initializer(owner()?.0),
            AppleOperation::Method(spelled) => SwiftOperation::Method(spelled.name),
            // A static method of a protocol a type conforms to itself is of the conformer.
            AppleOperation::StaticMethod(spelled) if self.of_conformer(def_id) => {
                SwiftOperation::ConformerStatic(spelled.name)
            }
            AppleOperation::StaticMethod(spelled) => SwiftOperation::StaticMethod {
                owner: owner()?.0,
                name: spelled.name,
            },
            AppleOperation::Function { module, spelled } => SwiftOperation::Function {
                module,
                name: spelled.name,
            },
            AppleOperation::Property { name, access } => SwiftOperation::Property { name, access },
            AppleOperation::StaticProperty { name, access } => SwiftOperation::StaticProperty {
                owner: owner()?.0,
                name,
                access,
            },
            AppleOperation::Subscript { access, .. } => SwiftOperation::Subscript(access),
            AppleOperation::Upcast => SwiftOperation::Upcast(self.class_of(output, span)?),
            AppleOperation::Downcast => {
                let Some(held) = self.option_of(output) else {
                    self.resolver
                        .error(span, "rydshift: a downcast gives `Option` of the class");
                    return None;
                };
                SwiftOperation::Downcast(self.class_of(held, span)?)
            }
            AppleOperation::Identical => SwiftOperation::Identical,
            AppleOperation::Identity => SwiftOperation::Identity,
            AppleOperation::Detect(detection) => SwiftOperation::Detect(detection),
            AppleOperation::DetectAvailable => {
                let Some(SwiftHostType::Available(proved)) = self
                    .option_of(output)
                    .and_then(|token| self.apple_type(token))
                else {
                    self.resolver.error(
                        span,
                        "rydshift: a detection gives `Option` of the token it detects",
                    );
                    return None;
                };
                SwiftOperation::Detect(Detection::Available(proved))
            }
        })
    }
}
