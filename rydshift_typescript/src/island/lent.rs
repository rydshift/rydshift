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

    /// Names the argument about to be written to `call`, whose changes go home once the last value
    /// the call gives that borrows it is dropped: the name of the number it is named by.
    pub(super) fn home_named(&self, call: &str, chunk: &mut Vec<Statement<'a>>) -> String {
        let home = self.names.borrow_mut().fresh("home");
        let named = self.js.call(
            self.island_member(IslandMember::HomeNamed),
            [self.island_instance(), self.js.ident(call)],
        );
        chunk.push(self.js.let_decl(&home, None, Some(named), true));
        home
    }

    /// Takes the places the argument just written to `call` lends to change inside another type:
    /// what reads them back from `changed` after the call, none where they go home as `home` names.
    pub(super) fn nested_changes(
        &self,
        call: &str,
        changed: &str,
        home: Option<String>,
        chunk: &mut Vec<Statement<'a>>,
    ) -> Option<Statement<'a>> {
        let taken = self.js.call(
            self.island_member(IslandMember::Changes),
            [self.js.ident(call)],
        );
        if let Some(home) = home {
            chunk.push(self.js.expr_stmt(self.js.call(
                self.island_member(IslandMember::ChangesGoHome),
                [self.island_instance(), self.js.ident(&home), taken],
            )));
            return None;
        }
        let places = self.names.borrow_mut().fresh("places");
        chunk.push(self.js.let_decl(&places, None, Some(taken), true));
        Some(self.js.expr_stmt(self.js.call(
            self.island_member(IslandMember::Changed),
            [self.js.ident(&places), self.js.ident(changed)],
        )))
    }
}

/// An argument of a call in bytes: the codec that writes it, the value that is written, and
/// the statement that reads it back when it was lent to be changed.
pub(super) struct Lent<'a> {
    pub(super) codec: JsExpression<'a>,
    pub(super) value: JsExpression<'a>,
    pub(super) back: Option<Statement<'a>>,
}
