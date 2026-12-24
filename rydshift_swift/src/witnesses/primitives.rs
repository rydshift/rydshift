//! The witnesses of the standard library's impls of its primitive types: the runtime's, of the
//! type the runtime formats them by.

use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{Witnessed, runtime_type};
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    /// The witness of `witnessed` for the primitive `ty`, whose formatting is the runtime's
    /// `runtime`.
    pub(super) fn primitive_witness(
        &self,
        runtime: Runtime,
        ty: &Type,
        witnessed: Witnessed,
        span: SpanId,
    ) -> Option<SwiftType> {
        match witnessed {
            Witnessed::Format(FmtTrait::Display | FmtTrait::Debug) => {
                Some(runtime_type(runtime, Vec::new()).member(witnessed.name(), Vec::new()))
            }
            Witnessed::Clone | Witnessed::Copy => Some(runtime_type(
                Runtime::Copied,
                vec![self.swift_type(ty, Some(span))?],
            )),
            // Swift orders scalars by their values, as Rust orders `char`s; a `bool`, a unit and
            // text are ordered by the runtime's.
            Witnessed::PartialOrd | Witnessed::Ord
                if runtime == Runtime::Str
                    || runtime == Runtime::Boolean
                    || runtime == Runtime::Unit =>
            {
                Some(runtime_type(runtime, Vec::new()).member(witnessed.name(), Vec::new()))
            }
            // A `char`'s `Ord` is the runtime's, whose `clamp` is `char`'s own.
            Witnessed::Ord if runtime == Runtime::Char => {
                Some(runtime_type(runtime, Vec::new()).member(witnessed.name(), Vec::new()))
            }
            Witnessed::PartialOrd if runtime == Runtime::Char => Some(runtime_type(
                Runtime::Ordered,
                vec![self.swift_type(ty, Some(span))?],
            )),
            Witnessed::PartialOrd | Witnessed::Ord => {
                self.error(
                    span,
                    "rydshift: a primitive without an ordering impl reached its ordering witness",
                );
                None
            }
            // A unit, which Swift does not compare, is equal to every other.
            Witnessed::PartialEq if runtime == Runtime::Unit => {
                Some(runtime_type(runtime, Vec::new()).member(witnessed.name(), Vec::new()))
            }
            Witnessed::PartialEq => Some(runtime_type(
                Runtime::Primitive,
                vec![self.swift_type(ty, Some(span))?],
            )),
            Witnessed::Hash => {
                Some(runtime_type(runtime, Vec::new()).member(witnessed.name(), Vec::new()))
            }
            Witnessed::Format(_) | Witnessed::Hasher => {
                self.error(
                    span,
                    "rydshift: a primitive without this formatting or `Hasher` impl reached its witness",
                );
                None
            }
        }
    }

    /// The witness of `witnessed` for the text `ty` where the crate reads where text lies: its
    /// `to_string` and a string's clone copy the text into storage of its own
    /// (`string/OwnedBytes.swift`). `None` for any other, or where the crate reads none.
    pub(super) fn placed_text_witness(&self, witnessed: Witnessed, ty: &Type) -> Option<SwiftType> {
        let display = witnessed == Witnessed::Format(FmtTrait::Display);
        let runtime = if *ty == Type::Str && display {
            Runtime::Str
        } else if matches!(ty, Type::Std(StdType::String, _))
            && (display || witnessed == Witnessed::Clone)
        {
            Runtime::RustString
        } else {
            return None;
        };
        if !self.places_viewed_text() {
            return None;
        }
        let name = format!("Placed{}", witnessed.name());
        Some(runtime_type(runtime, Vec::new()).member(&name, Vec::new()))
    }
}
