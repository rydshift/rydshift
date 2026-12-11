//! The witnesses of the standard library's for pointers: a function pointer's equality, by the
//! address the runtime's `FnPointer` holds beside its function, and a raw pointer's impls and a
//! reference's `fmt::Pointer`, by the address of the object, or the value an island keeps, it
//! points at.

use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Captures, Type};

use crate::SwiftCodegen;
use crate::body::pointers::VALUE_ADDRESS;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;
use crate::types::Addressing;
use crate::witnesses::{Witnessed, runtime_type};

impl SwiftCodegen<'_> {
    /// The witness of `witnessed` of `ty` where it is a function pointer's `PartialEq`, a raw
    /// pointer's, or a reference's `fmt::Pointer`; `Some(None)` for any other.
    pub(super) fn pointer_witness(
        &self,
        witnessed: Witnessed,
        ty: &Type,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        match ty {
            Type::Function {
                captures: Captures::Pointer,
                ..
            } if witnessed == Witnessed::PartialEq => {
                let SwiftType::Named { arguments, .. } = self.swift_type(ty, Some(span))? else {
                    self.error(
                        span,
                        "rydshift: a function pointer written as other than the runtime's `FnPointer`",
                    );
                    return None;
                };
                Some(Some(runtime_type(Runtime::FnPointerEq, arguments)))
            }
            Type::RawPointer { pointee, .. } => {
                let witness = match witnessed {
                    Witnessed::Clone | Witnessed::Copy => {
                        runtime_type(Runtime::Copied, vec![self.swift_type(ty, Some(span))?])
                    }
                    Witnessed::PartialEq
                    | Witnessed::PartialOrd
                    | Witnessed::Ord
                    | Witnessed::Hash
                    | Witnessed::Format(FmtTrait::Debug | FmtTrait::Pointer) => {
                        self.addressed(pointee, span)?;
                        Runtime::RawPointers
                            .ty(Vec::new())
                            .member("Thin", vec![self.pointer_kind(pointee, Some(span))?])
                    }
                    Witnessed::Format(_) | Witnessed::Hasher => {
                        self.error(
                            span,
                            "rydshift: rustc selected a standard witness for a trait the type does not implement",
                        );
                        return None;
                    }
                };
                Some(Some(witness))
            }
            Type::Reference { pointee, .. }
                if witnessed == Witnessed::Format(FmtTrait::Pointer) =>
            {
                let witness = match self.pointer_addressing(pointee) {
                    Some(Addressing::Object) => "Referenced",
                    Some(Addressing::Kept) => "KeptReferenced",
                    Some(Addressing::Dynamic) => {
                        self.context.addresses.borrow_mut().read(pointee);
                        "DynamicReferenced"
                    }
                    // A shared reference to a value Swift holds by value is a copy of it.
                    Some(Addressing::Erased | Addressing::Valued) | None => {
                        self.error(span, VALUE_ADDRESS);
                        return None;
                    }
                };
                Some(Some(Runtime::RawPointers.ty(Vec::new()).member(
                    witness,
                    vec![self.swift_type(pointee, Some(span))?],
                )))
            }
            _ => Some(None),
        }
    }
}
