//! Rust memory-layout queries.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::c_str::CStrType;
use rydshift_ir::std_item::layout::LayoutFunction;
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::items::objects::keeps_layout;
use crate::runtime::{LayoutName, Runtime};
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

fn usize(value: SwiftExpression) -> SwiftExpression {
    SwiftExpression::TypeName(SwiftType::named("Swift", &["UInt"])).call(vec![value])
}

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn layout_call(
        &mut self,
        function: LayoutFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let rust_layout =
            || SwiftExpression::TypeName(Runtime::Layout(LayoutName::RustLayout).ty(Vec::new()));
        match function {
            LayoutFunction::Size | LayoutFunction::Align => {
                let value = self.one(arguments, span, out)?;
                let member = if function == LayoutFunction::Size {
                    "size"
                } else {
                    "align"
                };
                Some(usize(value.member(member)))
            }
            LayoutFunction::FromSizeAlign => {
                let values = self.operands(arguments.iter(), out)?;
                Some(rust_layout().member("fromSizeAlign").call(values))
            }
            LayoutFunction::Enclosing => {
                let values = self.operands(arguments.iter(), out)?;
                Some(rust_layout().member("enclosing").call(values))
            }
            LayoutFunction::SizeOfVal | LayoutFunction::AlignOfVal | LayoutFunction::ForValue => {
                let referred = arguments
                    .first()
                    .map(|argument| argument.ty.peel_references());
                // An object of the crate's, or one that only holds its value, keeps the layout of
                // what it was made of.
                if let Some(Type::TraitObject(object)) = referred
                    && keeps_layout(object)
                {
                    let value = self.one(arguments, span, out)?;
                    return Some(measured(
                        function,
                        value.member("rustLayout").call(Vec::new()),
                    ));
                }
                let site = call.layouts?;
                let kind = self.module.handed_layout_kind(site, span)?;
                // A value of a type generic code takes may be a trait object, or end in an
                // unsized part, whose layout is measured of the value.
                if let Some(Type::Parameter(_) | Type::Projection { .. }) = referred {
                    let value = self.one(arguments, span, out)?;
                    let layout = rust_layout()
                        .member("ofValue")
                        .call(vec![value, SwiftExpression::Metatype(kind)]);
                    return Some(measured(function, layout));
                }
                let layout = SwiftExpression::TypeName(kind).member("rust");
                // A slice's or text's size is its length times its element's, whose layout the
                // site hands.
                if let Some(length) = self.unsized_length(arguments, span, out)? {
                    let layout = rust_layout().member("unsized").call(vec![layout, length]);
                    return Some(measured(function, layout));
                }
                // The reference is evaluated, and what it refers to is not read.
                let value = self.one(arguments, span, out)?;
                out.push(Statement::Assign {
                    target: SwiftExpression::name("_"),
                    value,
                });
                Some(measured(function, layout))
            }
            LayoutFunction::SizeOf
            | LayoutFunction::AlignOf
            | LayoutFunction::OffsetOf
            | LayoutFunction::NeedsDrop
            | LayoutFunction::New
            | LayoutFunction::Array
            | LayoutFunction::TypeName
            | LayoutFunction::TypeNameOfVal => {
                let site = call.layouts?;
                let kind = self.module.handed_layout_kind(site, span)?;
                if function == LayoutFunction::TypeName {
                    return Some(
                        SwiftExpression::TypeName(kind)
                            .member("name")
                            .call(Vec::new()),
                    );
                }
                // The reference is evaluated, and what it refers to is not read.
                if function == LayoutFunction::TypeNameOfVal {
                    let value = self.one(arguments, span, out)?;
                    out.push(Statement::Assign {
                        target: SwiftExpression::name("_"),
                        value,
                    });
                    return Some(
                        SwiftExpression::TypeName(kind)
                            .member("name")
                            .call(Vec::new()),
                    );
                }
                if function == LayoutFunction::NeedsDrop {
                    return Some(SwiftExpression::Prefix {
                        operator: "!",
                        operand: Box::new(SwiftExpression::TypeName(kind).member("dropFree")),
                    });
                }
                let layout = SwiftExpression::TypeName(kind).member("rust");
                Some(match function {
                    LayoutFunction::SizeOf => usize(layout.member("size")),
                    LayoutFunction::AlignOf => usize(layout.member("align")),
                    LayoutFunction::New => layout,
                    LayoutFunction::Array => {
                        let count = self.one(arguments, span, out)?;
                        rust_layout()
                            .member("queriedArray")
                            .call(vec![layout, count])
                    }
                    LayoutFunction::OffsetOf => {
                        let values = self.operands(arguments.iter(), out)?;
                        usize(layout.member("fieldOffset").call(values))
                    }
                    LayoutFunction::NeedsDrop
                    | LayoutFunction::Size
                    | LayoutFunction::Align
                    | LayoutFunction::Enclosing
                    | LayoutFunction::FromSizeAlign
                    | LayoutFunction::SizeOfVal
                    | LayoutFunction::AlignOfVal
                    | LayoutFunction::ForValue
                    | LayoutFunction::TypeName
                    | LayoutFunction::TypeNameOfVal => {
                        return None;
                    }
                })
            }
        }
    }

    /// The length, in elements, of the slice or text the first of `arguments` refers to:
    /// `Some(None)` where it refers to neither.
    fn unsized_length(
        &mut self,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let Some(argument) = arguments.first() else {
            return Some(None);
        };
        Some(match argument.ty.peel_references() {
            Type::Slice(_) => Some(usize(self.one(arguments, span, out)?.member("count"))),
            // Operating-system text, a path and a C string, nul and all, are vectors of bytes.
            Type::Str
            | Type::Std(StdType::Path(PathType::OsStr | PathType::Path), _)
            | Type::Std(StdType::CStr(CStrType::CStr), _) => {
                Some(self.one(arguments, span, out)?.member("len"))
            }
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
        })
    }
}

/// What `function`, a measure of a value, gives of the value's `layout`: its size, its alignment,
/// or the `Layout` of the two.
fn measured(function: LayoutFunction, layout: SwiftExpression) -> SwiftExpression {
    match function {
        LayoutFunction::SizeOfVal => usize(layout.member("size")),
        LayoutFunction::AlignOfVal => usize(layout.member("align")),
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
        | LayoutFunction::TypeNameOfVal => layout,
    }
}
