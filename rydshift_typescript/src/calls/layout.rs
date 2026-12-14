//! Rust memory-layout queries.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::layout::LayoutFunction;
use rydshift_ir::symbol::SpanId;

use super::super::TsCodegen;
use super::super::expressions::properties::is_inert;
use super::super::runtime::RuntimeValue;
use super::super::runtime::dynamic::DynRecord;
use super::super::runtime::vec::SortLayoutField;
use crate::decisions::IntegerHolding;
use rydshift_ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    fn held_layout_size(&self, value: JsExpression<'a>) -> JsExpression<'a> {
        match self.program.integers {
            IntegerHolding::Exact => value,
            IntegerHolding::Bigint => self.js.call(self.js.ident("BigInt"), [value]),
            IntegerHolding::Number => self.js.call(self.js.ident("Number"), [value]),
        }
    }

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
                    | LayoutFunction::NeedsDrop
                    | LayoutFunction::New
                    | LayoutFunction::Array
                    | LayoutFunction::TypeName
                    | LayoutFunction::TypeNameOfVal => {
                        return self.rejected(span, "rydshift: a mismatched Layout query");
                    }
                };
                self.held_layout_size(self.js.member(layout, member))
            }
            LayoutFunction::SizeOf
            | LayoutFunction::SizeOfVal
            | LayoutFunction::AlignOf
            | LayoutFunction::AlignOfVal
            | LayoutFunction::OffsetOf
            | LayoutFunction::NeedsDrop
            | LayoutFunction::New
            | LayoutFunction::Array
            | LayoutFunction::TypeName
            | LayoutFunction::TypeNameOfVal => {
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
                    let layout = self.js.call(
                        self.runtime_member(RuntimeValue::Dyn, DynRecord::Layout.as_str()),
                        [value],
                    );
                    return self.held_layout_size(self.js.member(layout, member));
                }
                let Some(layout) = self.site_layouts(layouts, span).into_iter().next() else {
                    return self.rejected(span, "rydshift: a layout query without its type layout");
                };
                // A value of a type generic code takes may be a trait object, unsized, whose
                // layout is that of what it was made of.
                if matches!(
                    function,
                    LayoutFunction::SizeOfVal | LayoutFunction::AlignOfVal
                ) && matches!(
                    arguments
                        .first()
                        .map(|argument| argument.ty.peel_references()),
                    Some(Type::Parameter(_) | Type::Projection { .. })
                ) {
                    let Some(value) = values.next() else {
                        return self.rejected(span, "rydshift: a layout query without its value");
                    };
                    let member = if function == LayoutFunction::SizeOfVal {
                        "size"
                    } else {
                        "align"
                    };
                    let layout = self.js.call(
                        self.runtime_member(RuntimeValue::Dyn, DynRecord::LayoutOfValue.as_str()),
                        [layout, value],
                    );
                    return self.held_layout_size(self.js.member(layout, member));
                }
                // A slice's or text's size is its length times its element's.
                if function == LayoutFunction::SizeOfVal
                    && let Some(namespace) = arguments
                        .first()
                        .and_then(|argument| unsized_namespace(argument.ty.peel_references()))
                {
                    let Some(value) = values.next() else {
                        return self.rejected(span, "rydshift: a layout query without its value");
                    };
                    let length = self.js.call(self.runtime_member(namespace, "len"), [value]);
                    return self.held_layout_size(self.js.call(
                        self.runtime_member(RuntimeValue::Layouts, "unsizedSize"),
                        [layout, length],
                    ));
                }
                match function {
                    LayoutFunction::SizeOf | LayoutFunction::SizeOfVal => {
                        self.held_layout_size(self.js.member(layout, "size"))
                    }
                    LayoutFunction::AlignOf | LayoutFunction::AlignOfVal => {
                        self.held_layout_size(self.js.member(layout, "align"))
                    }
                    LayoutFunction::New => self.js.call(
                        self.runtime_member(RuntimeValue::Layouts, "queriedLayout"),
                        [layout],
                    ),
                    LayoutFunction::Array => {
                        let Some(count) = values.next() else {
                            return self.rejected(
                                span,
                                "rydshift: Layout::array without its element count",
                            );
                        };
                        self.js.call(
                            self.runtime_member(RuntimeValue::Layouts, "queriedArray"),
                            [layout, count],
                        )
                    }
                    LayoutFunction::OffsetOf => {
                        let Some(variant) = values.next() else {
                            return self.rejected(span, "rydshift: offset_of without a variant");
                        };
                        let Some(field) = values.next() else {
                            return self.rejected(span, "rydshift: offset_of without a field");
                        };
                        let offset = self.js.call(
                            self.runtime_member(RuntimeValue::Layouts, "fieldOffset"),
                            [layout, variant, field],
                        );
                        self.held_layout_size(offset)
                    }
                    LayoutFunction::NeedsDrop => self
                        .js
                        .not(self.js.member(layout, SortLayoutField::DropFree.as_str())),
                    LayoutFunction::TypeName => {
                        self.js.member(layout, SortLayoutField::Name.as_str())
                    }
                    // The reference is evaluated, and what it refers to is not read.
                    LayoutFunction::TypeNameOfVal => {
                        let Some(value) = values.next() else {
                            return self
                                .rejected(span, "rydshift: `type_name_of_val` without its value");
                        };
                        let name = self.js.member(layout, SortLayoutField::Name.as_str());
                        if is_inert(&value) {
                            name
                        } else {
                            self.js.sequence([value, name])
                        }
                    }
                    LayoutFunction::Size | LayoutFunction::Align => {
                        self.rejected(span, "rydshift: a mismatched type layout query")
                    }
                }
            }
        }
    }
}

/// The runtime namespace whose `len` gives the length, in elements, of a value of `ty`, where it
/// is a slice or text.
fn unsized_namespace(ty: &Type) -> Option<RuntimeValue> {
    match ty {
        Type::Slice(_) => Some(RuntimeValue::Vec),
        Type::Str => Some(RuntimeValue::Str),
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
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Host(_) => None,
    }
}
