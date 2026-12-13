//! The runtime's witnesses of `fmt::Write`: a `String`, a `Formatter`, and Rust's impl for
//! `&mut W`, `W`'s through the reference.

use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;
use crate::types;

impl SwiftCodegen<'_> {
    /// The witness of the standard impl of `fmt::Write` `proof` selects.
    pub(super) fn fmt_write_witness(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let written = &proof.trait_ref.self_ty;
        match written {
            Type::Std(StdType::String | StdType::Formatter, _) => Some(
                self.swift_type(written, Some(span))?
                    .member("FmtWrite", Vec::new()),
            ),
            Type::Reference {
                mutable: true,
                pointee,
            } => {
                let Some(inner) = proof.nested.first() else {
                    self.error(
                        span,
                        "rydshift: a mutable writer's impl lacks its writer's impl",
                    );
                    return None;
                };
                // A borrow Swift holds as the object it refers to writes as the object does.
                if types::mutable_reference_is_object(pointee) {
                    return self.witness_type(inner, span);
                }
                Some(
                    Runtime::MutRef
                        .ty(vec![self.swift_type(pointee, Some(span))?])
                        .member("FmtWrite", vec![self.witness_type(inner, span)?]),
                )
            }
            Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Str
            | Type::Never
            | Type::Unit
            | Type::RawPointer { .. }
            | Type::Reference { mutable: false, .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::TraitObject(_)
            | Type::Host(_) => {
                self.error(span, "rydshift: an unknown standard fmt::Write impl");
                None
            }
        }
    }
}
