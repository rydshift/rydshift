//! `Cow` of anything but `str`: what it borrows or what owns one, which the runtime tells apart.
//! A `Cow` of `str` is its text.

use oxc_ast::ast::Expression as JsExpression;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::javascript::AdtField;
use super::super::types::boxed_mutable_reference;
use crate::ir::constructor::TaggedVariant;
use crate::ir::expression::Expression;
use crate::ir::std_item::StdType;
use crate::ir::std_item::library::LibraryFunction;
use crate::ir::symbol::SpanId;
use crate::ir::types::Type;

/// What a method of `Cow` is.
pub(in crate::codegen::typescript) enum CowMember {
    /// A function of the runtime's `Cow`.
    Runtime(&'static str),
    /// The value it is called on: `to_mut` of a `Cow` of `str`, which is its `String`.
    Itself,
}

impl<'a> TsCodegen<'_, 'a> {
    /// The runtime's form of `function`, a method of `Cow`, called on `arguments`: none for a
    /// function of no `Cow`, or for `into_owned` of text, which copies the text.
    pub(in crate::codegen::typescript) fn cow_member(
        &self,
        function: LibraryFunction,
        arguments: &[&Expression],
    ) -> Option<CowMember> {
        if !matches!(
            function,
            LibraryFunction::CowIntoOwned | LibraryFunction::CowToMut
        ) {
            return None;
        }
        let cow = arguments.first().map(|cow| cow.ty.peel_references())?;
        let Type::Std(StdType::Cow, parts) = cow else {
            return (function == LibraryFunction::CowToMut).then_some(CowMember::Itself);
        };
        Some(CowMember::Runtime(
            if function == LibraryFunction::CowIntoOwned {
                "intoOwned"
            } else if parts
                .get(1)
                .is_some_and(|owned| boxed_mutable_reference(owned, self.index))
            {
                "toMutRef"
            } else {
                "toMut"
            },
        ))
    }

    /// `Deref` of a `Cow`: what it borrows or owns, which it holds alike.
    pub(super) fn cow_deref(&self, arguments: &[&Expression], span: SpanId) -> JsExpression<'a> {
        match self.operands(arguments).into_iter().next() {
            Some(cow) => self
                .js
                .call(self.runtime_member(RuntimeValue::Cow, "deref"), [cow]),
            None => self.rejected(span, "rydshift: `deref` without its `Cow`"),
        }
    }

    /// `Cow::from` of `source`: a vector is owned, and a borrow of a slice, an array or a vector
    /// is borrowed.
    pub(super) fn cow_from(
        &self,
        source: &Type,
        arguments: &[&Expression],
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(value) = self.operands(arguments).into_iter().next() else {
            return self.rejected(span, "rydshift: `Cow::from` without its value");
        };
        let variant = if matches!(source, Type::Std(StdType::Vec, _)) {
            TaggedVariant::CowOwned
        } else {
            TaggedVariant::CowBorrowed
        };
        self.js.object([
            (
                AdtField::Tag.as_str().to_string(),
                self.js.string(variant.tag()),
            ),
            ("0".to_string(), value),
        ])
    }
}
