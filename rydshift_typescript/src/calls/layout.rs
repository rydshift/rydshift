//! Rust memory-layout queries.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::layout::LayoutFunction;
use rydshift_ir::symbol::SpanId;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::dynamic::DynField;
use rydshift_ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn layout_call(
        &self,
        function: LayoutFunction,
        layouts: Option<LayoutSite>,
        arguments: &[&Expression],
        span: SpanId,
        mut values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        match function {
            LayoutFunction::Size | LayoutFunction::Align => {
                let Some(layout) = values.next() else {
                    return self.rejected(span, "rydshift: a Layout query without its layout");
                };
                let member = match function {
                    LayoutFunction::Size => "size",
                    LayoutFunction::Align => "align",
                    LayoutFunction::SizeOf
                    | LayoutFunction::SizeOfVal
                    | LayoutFunction::AlignOf
                    | LayoutFunction::AlignOfVal
                    | LayoutFunction::OffsetOf
                    | LayoutFunction::New => {
                        return self.rejected(span, "rydshift: a mismatched Layout query");
                    }
                };
                self.js.member(layout, member)
            }
            LayoutFunction::SizeOf
            | LayoutFunction::SizeOfVal
            | LayoutFunction::AlignOf
            | LayoutFunction::AlignOfVal
            | LayoutFunction::OffsetOf
            | LayoutFunction::New => {
                if matches!(
                    function,
                    LayoutFunction::SizeOfVal | LayoutFunction::AlignOfVal
                ) && matches!(
                    arguments
                        .first()
                        .map(|argument| argument.ty.peel_references()),
                    Some(Type::TraitObject(_))
                ) {
                    let Some(value) = values.next() else {
                        return self
                            .rejected(span, "rydshift: a dynamic layout query without its value");
                    };
                    let member = if function == LayoutFunction::SizeOfVal {
                        "size"
                    } else {
                        "align"
                    };
                    return self
                        .js
                        .member(self.js.member(value, DynField::Layout.as_str()), member);
                }
                let Some(layout) = self.site_layouts(layouts, span).into_iter().next() else {
                    return self.rejected(span, "rydshift: a layout query without its type layout");
                };
                match function {
                    LayoutFunction::SizeOf | LayoutFunction::SizeOfVal => {
                        self.js.member(layout, "size")
                    }
                    LayoutFunction::AlignOf | LayoutFunction::AlignOfVal => {
                        self.js.member(layout, "align")
                    }
                    LayoutFunction::New => layout,
                    LayoutFunction::OffsetOf => {
                        let Some(variant) = values.next() else {
                            return self.rejected(span, "rydshift: offset_of without a variant");
                        };
                        let Some(field) = values.next() else {
                            return self.rejected(span, "rydshift: offset_of without a field");
                        };
                        self.js.call(
                            self.runtime_member(RuntimeValue::Layouts, "fieldOffset"),
                            [layout, variant, field],
                        )
                    }
                    LayoutFunction::Size | LayoutFunction::Align => {
                        self.rejected(span, "rydshift: a mismatched type layout query")
                    }
                }
            }
        }
    }
}
