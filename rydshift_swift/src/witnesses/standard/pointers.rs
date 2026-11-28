//! A function pointer's witnesses of the standard library's: equal to another of the same address,
//! which the runtime's `FnPointer` holds beside its function.

use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Captures, Type};

use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;
use crate::witnesses::{Witnessed, runtime_type};

impl SwiftCodegen<'_> {
    /// The witness of `witnessed` of `ty` where it is a function pointer's `PartialEq`.
    pub(super) fn pointer_witness(
        &self,
        witnessed: Witnessed,
        ty: &Type,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        if witnessed != Witnessed::PartialEq
            || !matches!(
                ty,
                Type::Function {
                    captures: Captures::Pointer,
                    ..
                }
            )
        {
            return Some(None);
        }
        let SwiftType::Named { arguments, .. } = self.swift_type(ty, Some(span))? else {
            self.error(
                span,
                "rydshift: a function pointer written as other than the runtime's `FnPointer`",
            );
            return None;
        };
        Some(Some(runtime_type(Runtime::FnPointerEq, arguments)))
    }
}
