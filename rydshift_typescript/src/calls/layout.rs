//! Rust memory-layout queries.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::c_str::CStrType;
use rydshift_ir::std_item::layout::LayoutFunction;
use rydshift_ir::std_item::path::PathType;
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
                let member = if function == LayoutFunction::Size {
                    "size"
                } else {
                    "align"
                };
                self.held_layout_size(self.js.member(layout, member))
            }
            LayoutFunction::FromSizeAlign => {
                let (Some(size), Some(align)) = (values.next(), values.next()) else {
                    return self.rejected(
                        span,
                        "rydshift: Layout::from_size_align without its size and alignment",
                    );
                };
                self.js.call(
                    self.runtime_member(RuntimeValue::Layouts, "fromSizeAlign"),
                    [size, align],
                )
            }
            LayoutFunction::Enclosing => {
                let (Some(tail), Some(offset), Some(align), Some(packed)) =
                    (values.next(), values.next(), values.next(), values.next())
                else {
                    return self.rejected(span, "rydshift: an enclosing layout without its parts");
                };
                self.js.call(
                    self.runtime_member(RuntimeValue::Layouts, "enclosingLayout"),
                    [tail, offset, align, packed],
                )
            }
            LayoutFunction::SizeOfVal | LayoutFunction::AlignOfVal | LayoutFunction::ForValue => {
                let Some(value) = values.next() else {
                    return self.rejected(span, "rydshift: a layout query without its value");
                };
                let referred = arguments
                    .first()
                    .map(|argument| argument.ty.peel_references());
                // A trait object carries the layout of what it was made of.
                if let Some(Type::TraitObject(_)) = referred {
                    let layout = self.js.call(
                        self.runtime_member(RuntimeValue::Dyn, DynRecord::Layout.as_str()),
                        [value],
                    );
                    return self.measured(function, layout);
                }
                let Some(layout) = self.site_layouts(layouts, span).into_iter().next() else {
                    return self.rejected(span, "rydshift: a layout query without its type layout");
                };
                // A value of a type generic code takes may be a trait object, unsized, whose
                // layout is that of what it was made of.
                if let Some(Type::Parameter(_) | Type::Projection { .. }) = referred {
                    let layout = self.js.call(
                        self.runtime_member(RuntimeValue::Dyn, DynRecord::LayoutOfValue.as_str()),
                        [layout, value],
                    );
                    return self.measured(function, layout);
                }
                // A slice's or text's size is its length times its element's, whose layout
                // the site hands.
                if let Some(namespace) = referred.and_then(unsized_namespace) {
                    let length = self.js.call(self.runtime_member(namespace, "len"), [value]);
                    let layout = self.js.call(
                        self.runtime_member(RuntimeValue::Layouts, "unsizedLayout"),
                        [layout, length],
                    );
                    return self.measured(function, layout);
                }
                // The reference is evaluated, and what it refers to is not read.
                let measured = self.measured(function, layout);
                if is_inert(&value) {
                    measured
                } else {
                    self.js.sequence([value, measured])
                }
            }
            LayoutFunction::SizeOf
            | LayoutFunction::AlignOf
            | LayoutFunction::OffsetOf
            | LayoutFunction::NeedsDrop
            | LayoutFunction::New
            | LayoutFunction::Array
            | LayoutFunction::TypeName
            | LayoutFunction::TypeNameOfVal => {
                let Some(layout) = self.site_layouts(layouts, span).into_iter().next() else {
                    return self.rejected(span, "rydshift: a layout query without its type layout");
                };
                match function {
                    LayoutFunction::SizeOf => self.held_layout_size(self.js.member(layout, "size")),
                    LayoutFunction::AlignOf => {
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
                    LayoutFunction::Size
                    | LayoutFunction::Align
                    | LayoutFunction::Enclosing
                    | LayoutFunction::FromSizeAlign
                    | LayoutFunction::SizeOfVal
                    | LayoutFunction::AlignOfVal
                    | LayoutFunction::ForValue => {
                        self.rejected(span, "rydshift: a mismatched type layout query")
                    }
                }
            }
        }
    }

    /// What `function`, a measure of a value, gives of the value's `layout`: its size, its
    /// alignment, or the `Layout` of the two.
    fn measured(&self, function: LayoutFunction, layout: JsExpression<'a>) -> JsExpression<'a> {
        match function {
            LayoutFunction::SizeOfVal => self.held_layout_size(self.js.member(layout, "size")),
            LayoutFunction::AlignOfVal => self.held_layout_size(self.js.member(layout, "align")),
            LayoutFunction::ForValue
            | LayoutFunction::SizeOf
            | LayoutFunction::AlignOf
            | LayoutFunction::OffsetOf
            | LayoutFunction::NeedsDrop
            | LayoutFunction::New
            | LayoutFunction::Array
            | LayoutFunction::Size
            | LayoutFunction::Align
            | LayoutFunction::Enclosing
            | LayoutFunction::FromSizeAlign
            | LayoutFunction::TypeName
            | LayoutFunction::TypeNameOfVal => self.js.call(
                self.runtime_member(RuntimeValue::Layouts, "queriedLayout"),
                [layout],
            ),
        }
    }
}

/// The runtime namespace whose `len` gives the length, in elements, of a value of `ty`, where it
/// is a slice or text: operating-system text, a path and a C string, nul and all, are bytes.
fn unsized_namespace(ty: &Type) -> Option<RuntimeValue> {
    match ty {
        Type::Slice(_) => Some(RuntimeValue::Vec),
        Type::Str => Some(RuntimeValue::Str),
        Type::Std(StdType::Path(PathType::OsStr | PathType::Path), _)
        | Type::Std(StdType::CStr(CStrType::CStr), _) => Some(RuntimeValue::OsStr),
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
