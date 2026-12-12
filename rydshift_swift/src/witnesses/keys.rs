//! The witness of `Ord`, `Hash` or `PartialEq` of the key of a collection that crosses to an
//! island, from its type alone: the driver lets only a key the standard library compares and
//! hashes cross (`compared_plainly`), so the witness is the one `standard.rs` gives for each of
//! those types' impls.

use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{Witnessed, runtime_type};
use crate::SwiftCodegen;
use crate::runtime::{MODULE, Runtime};
use crate::swift::Type as SwiftType;
use crate::types;

impl SwiftCodegen<'_> {
    /// The witness of `witnessed`, `Ord`, `Hash` or `PartialEq`, of `key`, which the standard
    /// library compares and hashes.
    pub(crate) fn key_witness(
        &self,
        witnessed: Witnessed,
        key: &Type,
        span: SpanId,
    ) -> Option<SwiftType> {
        let name = witnessed.name();
        let inner = |ty: &Type| self.key_witness(witnessed, ty, span);
        Some(match key {
            Type::Int(int) => SwiftType::Named {
                path: vec![MODULE.to_owned(), Runtime::Integer.as_str().to_owned()],
                arguments: vec![types::integer(*int)],
            }
            .member(name, Vec::new()),
            Type::Bool => self.primitive_witness(Runtime::Boolean, key, witnessed, span)?,
            Type::Char => self.primitive_witness(Runtime::Char, key, witnessed, span)?,
            Type::Unit => self.primitive_witness(Runtime::Unit, key, witnessed, span)?,
            Type::Tuple(fields) => match fields.as_slice() {
                [] => self.primitive_witness(Runtime::Unit, key, witnessed, span)?,
                [field] => Runtime::Tuple1
                    .ty(vec![self.swift_type(field, Some(span))?])
                    .member(name, vec![inner(field)?]),
                _ => runtime_type(
                    tuple_runtime(witnessed).or_else(|| self.uncompared(span))?,
                    fields.iter().map(inner).collect::<Option<_>>()?,
                ),
            },
            Type::Array { element, .. } => Runtime::Arrays
                .ty(vec![self.swift_type(element, Some(span))?])
                .member(name, vec![inner(element)?]),
            Type::Std(StdType::String, _) => {
                runtime_type(Runtime::RustString, Vec::new()).member(name, Vec::new())
            }
            Type::Std(
                StdType::Duration
                | StdType::IpAddr
                | StdType::Ipv4Addr
                | StdType::Ipv6Addr
                | StdType::SocketAddr
                | StdType::SocketAddrV4
                | StdType::SocketAddrV6,
                _,
            ) => self.swift_type(key, Some(span))?.member(name, Vec::new()),
            Type::Std(StdType::Vec | StdType::Box, arguments) => {
                let Some(held) = arguments.first() else {
                    return self.uncompared(span);
                };
                self.swift_type(key, Some(span))?
                    .member(name, vec![inner(held)?])
            }
            Type::Std(StdType::Option, arguments) => {
                let Some(payload) = arguments.first() else {
                    return self.uncompared(span);
                };
                Runtime::Option
                    .ty(vec![self.swift_type(payload, Some(span))?])
                    .member(name, vec![inner(payload)?])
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
            | Type::Host(_) => return self.uncompared(span),
        })
    }

    fn uncompared<T>(&self, span: SpanId) -> Option<T> {
        self.error(
            span,
            "rydshift: the key of a collection that crosses to an island is compared or hashed by code of the program",
        );
        None
    }
}

/// The runtime's witness of `witnessed` of a tuple of more than one field, of those a key has.
fn tuple_runtime(witnessed: Witnessed) -> Option<Runtime> {
    match witnessed {
        Witnessed::Ord => Some(Runtime::TupleOrd),
        Witnessed::Hash => Some(Runtime::TupleHash),
        Witnessed::PartialEq => Some(Runtime::TuplePartialEq),
        Witnessed::Format(_)
        | Witnessed::Clone
        | Witnessed::Copy
        | Witnessed::PartialOrd
        | Witnessed::Hasher => None,
    }
}
