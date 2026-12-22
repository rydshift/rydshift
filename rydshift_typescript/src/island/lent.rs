//! An argument a call lends the island to change: written as what it refers to, and read back
//! into the place it names once the call ends.

use oxc_ast::ast::{Expression as JsExpression, Statement};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::island::IslandMember;
use super::super::runtime::island_codecs::CodecMethod;
use super::super::runtime::javascript::ReferenceField;
use super::super::runtime::library::library_member;
use super::super::runtime::vec::VecMethod;
use super::proxied::{CallProxies, SLOT_MOVING};

impl<'a> TsCodegen<'_, 'a> {
    /// How the argument `name`, a mutable reference to a `pointee`, is written for the
    /// island and read back from `changed`. A reference to a value is a reference object,
    /// whose value is read and set; one to an object is the object, which is given the
    /// fields of what comes back; one to a slice is the slice, whose elements are.
    pub(super) fn lent_to_change(
        &self,
        pointee: &Type,
        name: &str,
        changed: &str,
        span: SpanId,
        proxies: Option<&CallProxies<'_>>,
    ) -> Lent<'a> {
        // A value of a slot it holds is the island's for the call, and comes back with it.
        let codec = || self.call_wire(proxies, SLOT_MOVING, pointee, span);
        let back = self.codec_call(codec(), CodecMethod::Decode, [self.js.ident(changed)]);
        if let Type::Slice(_) = pointee {
            let (namespace, copy) = library_member(LibraryFunction::SliceCopyFromSlice);
            return Lent {
                codec: codec(),
                value: self.js.ident(name),
                back: Some(self.js.expr_stmt(self.js.call(
                    self.runtime_member(namespace, copy),
                    [self.js.ident(name), back],
                ))),
            };
        }
        if self.reference_is_boxed(pointee) {
            let held = ReferenceField::Value.as_str();
            // Text crosses with where its reference says it lies.
            let (codec, value) = if *pointee == Type::Str && self.places_pieces() {
                (
                    self.runtime_member(RuntimeValue::Island, IslandMember::PlacedText.as_str()),
                    self.js.ident(name),
                )
            } else {
                (codec(), self.js.member(self.js.ident(name), held))
            };
            return Lent {
                codec,
                value,
                back: Some(
                    self.js.expr_stmt(
                        self.js
                            .assign(self.js.target_member(self.js.ident(name), held), back),
                    ),
                ),
            };
        }
        // A vector keeps its capacity beside it, which the island may have grown.
        let assign = if matches!(pointee, Type::Std(StdType::Vec, _)) {
            self.runtime_member(RuntimeValue::Vec, VecMethod::Adopt.as_str())
        } else {
            self.runtime(RuntimeValue::AssignInPlace)
        };
        Lent {
            codec: codec(),
            value: self.js.ident(name),
            back: Some(
                self.js
                    .expr_stmt(self.js.call(assign, [self.js.ident(name), back])),
            ),
        }
    }
}

/// An argument of a call in bytes: the codec that writes it, the value that is written, and
/// the statement that reads it back when it was lent to be changed.
pub(super) struct Lent<'a> {
    pub(super) codec: JsExpression<'a>,
    pub(super) value: JsExpression<'a>,
    pub(super) back: Option<Statement<'a>>,
}
