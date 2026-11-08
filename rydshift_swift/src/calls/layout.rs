//! Rust memory-layout queries.

use rydshift_ir::call::Call;
use rydshift_ir::call::TraitId;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::layout::LayoutFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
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
        match function {
            LayoutFunction::Size | LayoutFunction::Align => {
                let value = self.one(arguments, span, out)?;
                let member = match function {
                    LayoutFunction::Size => "size",
                    LayoutFunction::Align => "align",
                    LayoutFunction::SizeOf
                    | LayoutFunction::SizeOfVal
                    | LayoutFunction::AlignOf
                    | LayoutFunction::AlignOfVal
                    | LayoutFunction::OffsetOf
                    | LayoutFunction::New => return None,
                };
                Some(usize(value.member(member)))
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
                    arguments.first().map(|argument| argument.ty.peel_references()),
                    Some(Type::TraitObject(object)) if matches!(object.trait_id, TraitId::User(_))
                ) {
                    let value = self.one(arguments, span, out)?;
                    let member = if function == LayoutFunction::SizeOfVal {
                        "size"
                    } else {
                        "align"
                    };
                    return Some(usize(
                        value.member("rustLayout").call(Vec::new()).member(member),
                    ));
                }
                let site = call.layouts?;
                let kind = self.module.handed_layout_kind(site, span)?;
                let layout = SwiftExpression::TypeName(kind).member("rust");
                Some(match function {
                    LayoutFunction::SizeOf | LayoutFunction::SizeOfVal => {
                        usize(layout.member("size"))
                    }
                    LayoutFunction::AlignOf | LayoutFunction::AlignOfVal => {
                        usize(layout.member("align"))
                    }
                    LayoutFunction::New => layout,
                    LayoutFunction::OffsetOf => {
                        let values = self.operands(arguments.iter(), out)?;
                        usize(layout.member("fieldOffset").call(values))
                    }
                    LayoutFunction::Size | LayoutFunction::Align => return None,
                })
            }
        }
    }
}
