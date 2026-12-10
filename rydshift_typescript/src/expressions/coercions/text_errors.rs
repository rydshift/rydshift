//! `Box<dyn Error>` made from text, which keeps the layout of the `String` it holds, registered
//! where its module loads for a worker's message that copies one.

use oxc_allocator::{CloneIn, GetAllocator};
use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::dynamic::DynMade;

/// What the registrations of a module name a text error's layout by, apart from any place.
const TEXT_ERROR_KEY: &str = "rydshift:text-error";

impl<'a> TsCodegen<'_, 'a> {
    /// The text of `value`, a `source`, that the standard library boxes as an error of text:
    /// a `str`, a `String`, or what a `Cow<str>` owns or borrows. `value` back where `source`
    /// is none of them.
    pub(crate) fn error_text(
        &self,
        value: JsExpression<'a>,
        source: &Type,
    ) -> Result<JsExpression<'a>, JsExpression<'a>> {
        match source {
            Type::Str | Type::Std(StdType::String, _) => Ok(self.text_of(value, source)),
            Type::Std(StdType::Cow, held) if held.first() == Some(&Type::Str) => Ok(self
                .js
                .call(self.runtime_member(RuntimeValue::Cow, "intoText"), [value])),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Std(_, _)
            | Type::Parameter(_)
            | Type::Projection { .. } => Err(value),
        }
    }

    /// `Box<dyn Error>` made from text, as the runtime makes it, keeping the layout of the
    /// `String` the standard library's error of text holds, which `layout` hands.
    pub(crate) fn text_error(
        &self,
        text: JsExpression<'a>,
        layout: Option<LayoutSite>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(layout) = self.site_layouts(layout, span).into_iter().next() else {
            return self.rejected(
                span,
                "rydshift: a `Box<dyn Error>` of text without the layout of what it holds",
            );
        };
        // A module that makes one registers its layout as it loads, which a worker's message
        // that copies one restores.
        let key = TEXT_ERROR_KEY.to_owned();
        if !self.registered_objects.borrow().contains(&key) {
            self.registered_objects.borrow_mut().push(key);
            let registration = self.js.expr_stmt(self.js.call(
                self.runtime_member(RuntimeValue::Dyn, DynMade::TextErrorLayout.as_str()),
                [layout.clone_in(self.js.allocator())],
            ));
            self.object_registrations.borrow_mut().push(registration);
        }
        self.js.call(
            self.runtime_member(RuntimeValue::Dyn, DynMade::TextError.as_str()),
            [text, layout],
        )
    }
}
