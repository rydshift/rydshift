//! The `Ord` witness of the key of an ordered collection that crosses to an island, from its type
//! alone: the driver lets only a key the standard library compares cross (`compared_plainly`), so
//! the witness is the one `standard.rs` gives for each of those types' impls.

use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{Witnessed, runtime_type};
use crate::SwiftCodegen;
use crate::runtime::{MODULE, Runtime};
use crate::swift::Type as SwiftType;
use crate::types;

const ORD: &str = "Ord";

impl SwiftCodegen<'_> {
    /// The witness of `Ord` of `key`, which the standard library compares.
    pub(crate) fn key_ord_witness(&self, key: &Type, span: SpanId) -> Option<SwiftType> {
        let inner = |ty: &Type| self.key_ord_witness(ty, span);
        Some(match key {
            Type::Int(int) => SwiftType::Named {
                path: vec![MODULE.to_owned(), Runtime::Integer.as_str().to_owned()],
                arguments: vec![types::integer(*int)],
            }
            .member(ORD, Vec::new()),
            Type::Bool => self.primitive_witness(Runtime::Boolean, key, Witnessed::Ord, span)?,
            Type::Char => self.primitive_witness(Runtime::Char, key, Witnessed::Ord, span)?,
            Type::Unit => self.primitive_witness(Runtime::Unit, key, Witnessed::Ord, span)?,
            Type::Tuple(fields) => match fields.as_slice() {
                [] => self.primitive_witness(Runtime::Unit, key, Witnessed::Ord, span)?,
                [field] => Runtime::Tuple1
                    .ty(vec![self.swift_type(field, Some(span))?])
                    .member(ORD, vec![inner(field)?]),
                _ => runtime_type(
                    Runtime::TupleOrd,
                    fields.iter().map(inner).collect::<Option<_>>()?,
                ),
            },
            Type::Array { element, .. } => Runtime::Arrays
                .ty(vec![self.swift_type(element, Some(span))?])
                .member(ORD, vec![inner(element)?]),
            Type::Std(StdType::String, _) => {
                runtime_type(Runtime::RustString, Vec::new()).member(ORD, Vec::new())
            }
            Type::Std(StdType::Vec | StdType::Box, arguments) => {
                let Some(held) = arguments.first() else {
                    return self.unordered(span);
                };
                self.swift_type(key, Some(span))?
                    .member(ORD, vec![inner(held)?])
            }
            Type::Std(StdType::Option, arguments) => {
                let Some(payload) = arguments.first() else {
                    return self.unordered(span);
                };
                Runtime::Option
                    .ty(vec![self.swift_type(payload, Some(span))?])
                    .member(ORD, vec![inner(payload)?])
            }
            Type::Never
            | Type::Str
            | Type::Float(_)
            | Type::Slice(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(_, _)
            | Type::Host(_) => return self.unordered(span),
        })
    }

    fn unordered<T>(&self, span: SpanId) -> Option<T> {
        self.error(
            span,
            "rydshift: the key of an ordered collection that crosses to an island is compared by code of the program",
        );
        None
    }
}
