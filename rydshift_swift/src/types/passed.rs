//! The Swift types of what a call passes: an `inout` pointee, and a function value.

use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::runtime::thrown::panic_type;
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    /// The Swift value a call passes for an `inout` Rust pointee. A slice's mutable view is the
    /// value passed, while every sized pointee is written as the pointee itself.
    pub(crate) fn swift_inout_type(
        &self,
        pointee: &Type,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        if let Type::Slice(element) = pointee {
            Some(Runtime::MutSlice.ty(vec![self.swift_type(element, span)?]))
        } else {
            self.swift_type(pointee, span)
        }
    }

    /// `write`, which writes the type of a callable: one an island takes is the program's, called as
    /// the program calls it.
    pub(crate) fn called_by_program<Made>(&self, write: impl FnOnce() -> Made) -> Made {
        let outer = self.island_signature.replace(false);
        let made = write();
        self.island_signature.set(outer);
        made
    }

    /// The Swift type of a function of `params` giving `output`, which may panic.
    pub(crate) fn function_type(
        &self,
        params: &[Type],
        output: &Type,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        self.called_by_program(|| {
            let swift_params: Option<Vec<SwiftType>> = params
                .iter()
                .map(|param| self.swift_type(param, span))
                .collect();
            Some(SwiftType::Function {
                params: swift_params?,
                throws: Some(Box::new(panic_type())),
                output: Box::new(self.swift_type(output, span)?),
            })
        })
    }
}
