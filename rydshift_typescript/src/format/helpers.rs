//! Small formatting runtime helpers.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Expression;
use rydshift_ir::format::{Align, Count, DebugHex, Piece};
use rydshift_ir::std_item::clone::CloneFunction;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::ops::OpsFunction;
use rydshift_ir::symbol::SpanId;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::fmt::FmtMethod;
use super::super::runtime::format_spec::{FormatField, FormatValue};
use super::super::runtime::library::library_member;
use crate::decisions::Formatting;

impl<'a> TsCodegen<'_, 'a> {
    /// `Fmt.compose(pieces, arguments, specs)`: the literal text between placeholders, the
    /// arguments, and what each placeholder asks for.
    pub fn format_arguments(
        &self,
        template: &[Piece],
        arguments: &Expression,
        span: SpanId,
    ) -> JsExpression<'a> {
        if self.templates() {
            return self.template_arguments(template, arguments, span);
        }
        let js = &self.js;
        let arguments = self.compile_expr(arguments);
        let mut literals: Vec<JsExpression<'a>> = Vec::new();
        let mut specs: Vec<JsExpression<'a>> = Vec::new();
        let mut pending = String::new();
        for piece in template {
            match piece {
                Piece::Literal(text) => pending.push_str(text),
                Piece::Placeholder(placeholder) => {
                    literals.push(js.string(&std::mem::take(&mut pending)));
                    let count = |count: Option<Count>| match count {
                        None => js.null(),
                        Some(Count::Literal(value)) => js.number(f64::from(value)),
                        Some(Count::Argument(index)) => js.object(vec![(
                            FormatField::Arg.as_str().to_string(),
                            js.number(f64::from(index)),
                        )]),
                    };
                    let align = match placeholder.align {
                        None => js.null(),
                        Some(Align::Left) => js.string(FormatValue::Left.as_str()),
                        Some(Align::Right) => js.string(FormatValue::Right.as_str()),
                        Some(Align::Center) => js.string(FormatValue::Center.as_str()),
                    };
                    let sign = if placeholder.sign_plus {
                        js.string(FormatValue::Plus.as_str())
                    } else if placeholder.sign_minus {
                        js.string(FormatValue::Minus.as_str())
                    } else {
                        js.null()
                    };
                    let debug_hex = match placeholder.debug_hex {
                        None => js.null(),
                        Some(DebugHex::Lower) => js.string(FormatValue::Lower.as_str()),
                        Some(DebugHex::Upper) => js.string(FormatValue::Upper.as_str()),
                    };
                    specs.push(js.object(vec![
                        (
                            FormatField::Arg.as_str().to_string(),
                            js.number(super::super::index_number(placeholder.argument)),
                        ),
                        (
                            FormatField::Fill.as_str().to_string(),
                            js.string(&placeholder.fill.to_string()),
                        ),
                        (FormatField::Align.as_str().to_string(), align),
                        (FormatField::Sign.as_str().to_string(), sign),
                        (
                            FormatField::Alternate.as_str().to_string(),
                            js.bool(placeholder.alternate),
                        ),
                        (
                            FormatField::ZeroPad.as_str().to_string(),
                            js.bool(placeholder.zero_pad),
                        ),
                        (
                            FormatField::Width.as_str().to_string(),
                            count(placeholder.width),
                        ),
                        (
                            FormatField::Precision.as_str().to_string(),
                            count(placeholder.precision),
                        ),
                        (FormatField::DebugHex.as_str().to_string(), debug_hex),
                    ]));
                }
            }
        }
        literals.push(js.string(&pending));
        self.fmt_call(
            FmtMethod::Compose,
            vec![js.array(literals), arguments, js.array(specs)],
        )
    }

    /// Whether `format_args!` is one template literal: as decided, except where a `String` is
    /// held as an object, whose capacity follows each write the formatter makes.
    pub(crate) fn templates(&self) -> bool {
        self.decided().formatting == Formatting::Template && !self.holds_string_objects()
    }

    /// `$Fmt.method(arguments)`.
    pub(crate) fn fmt_call(
        &self,
        method: FmtMethod,
        arguments: Vec<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.js.call(
            self.runtime_member(RuntimeValue::Fmt, method.as_str()),
            arguments,
        )
    }
}

/// Whether `item` is a method of a pointer or a wrapper, which works on the wrapper itself
/// when what it holds is a trait object. Any other function takes the pointer as a value.
pub(super) fn wrapper_method(item: StdItem) -> bool {
    match item {
        StdItem::Cell(_)
        | StdItem::Clone(CloneFunction::Clone)
        | StdItem::Ops(OpsFunction::DerefMut) => true,
        StdItem::Library(function) => matches!(
            library_member(function).0,
            RuntimeValue::Rc
                | RuntimeValue::Weak
                | RuntimeValue::Cell
                | RuntimeValue::RefCell
                | RuntimeValue::BorrowRef
                | RuntimeValue::BorrowRefMut
                | RuntimeValue::Mutex
                | RuntimeValue::RwLock
        ),
        StdItem::Any(_)
        | StdItem::Char(_)
        | StdItem::Clone(CloneFunction::CloneFrom | CloneFunction::Default)
        | StdItem::Collection(_)
        | StdItem::CollectionMethod(_)
        | StdItem::Cmp(_)
        | StdItem::Duration(_)
        | StdItem::Fmt(_)
        | StdItem::Future(_)
        | StdItem::Hint(_)
        | StdItem::Iter(_)
        | StdItem::Io(_)
        | StdItem::Layout(_)
        | StdItem::Mem(_)
        | StdItem::Net(_)
        | StdItem::Path(_)
        | StdItem::CStr(_)
        | StdItem::Env(_)
        | StdItem::Fs(_)
        | StdItem::Process(_)
        | StdItem::ProcMacro(_)
        | StdItem::SyncOnce(_)
        | StdItem::Num(_)
        | StdItem::Ops(_)
        | StdItem::OptionResult(_)
        | StdItem::Panic(_)
        | StdItem::Range(_)
        | StdItem::Slice(_)
        | StdItem::SliceRuns(_)
        | StdItem::Once(_)
        | StdItem::String(_)
        | StdItem::Vec(_)
        | StdItem::Thread(_)
        | StdItem::Sync(_)
        | StdItem::Atomic(_)
        | StdItem::Unwind(_) => false,
    }
}
