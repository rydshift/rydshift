//! A call of `proc_macro` that is handed no value of a type of which none exists: a static of the
//! runtime's `ProcMacro`, which does what the function does without the compiler's bridge, which a
//! translated program never has.

use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::proc_macro::{FloatLiteral, ProcMacroBehavior, ProcMacroFunction};
use rydshift_ir::symbol::SpanId;

use super::library::called::{Called, Panics};
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn proc_macro_call(
        &mut self,
        function: ProcMacroFunction,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let values = self.operands(arguments.iter(), out)?;
        let (name, panics) = match function.behavior() {
            ProcMacroBehavior::Unavailable => ("isAvailable", Panics::Never),
            ProcMacroBehavior::EmptyStream => ("newStream", Panics::Never),
            ProcMacroBehavior::StreamIsEmpty => ("isEmpty", Panics::Never),
            ProcMacroBehavior::ExpandFails => ("expandExpr", Panics::Never),
            ProcMacroBehavior::IntoTrees => ("intoIter", Panics::Never),
            ProcMacroBehavior::Bridge => ("bridge", Panics::May),
            ProcMacroBehavior::PunctNew => ("punctNew", Panics::May),
            ProcMacroBehavior::FloatLiteral(literal) => (
                match literal {
                    FloatLiteral::F32Unsuffixed => "f32Unsuffixed",
                    FloatLiteral::F32Suffixed => "f32Suffixed",
                    FloatLiteral::F64Unsuffixed => "f64Unsuffixed",
                    FloatLiteral::F64Suffixed => "f64Suffixed",
                },
                Panics::May,
            ),
        };
        self.runtime_call_values(Called::Made(Runtime::ProcMacro, name), panics, values, span)
    }
}
