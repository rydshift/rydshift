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

    /// The Swift type of a function of `params` giving `output`, which may panic.
    pub(crate) fn function_type(
        &self,
        params: &[Type],
        output: &Type,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        let mut swift_params = Vec::new();
        for param in params {
            swift_params.push(self.swift_type(param, span)?);
        }
        Some(SwiftType::Function {
            params: swift_params,
            throws: Some(Box::new(panic_type())),
            output: Box::new(self.swift_type(output, span)?),
        })
    }
}
