//! Calls of `proc_macro` that are handed no value of a type of which none exists: what each does
//! without the compiler's bridge, which a translated program never has.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::std_item::proc_macro::{FloatLiteral, ProcMacroBehavior, ProcMacroFunction};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;

impl<'a> TsCodegen<'_, 'a> {
    /// A call of `function` with its operands `values`.
    pub(super) fn proc_macro_call(
        &self,
        function: ProcMacroFunction,
        values: Vec<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let (namespace, name) = match function.behavior() {
            ProcMacroBehavior::Unavailable => (RuntimeValue::ProcMacro, "isAvailable"),
            ProcMacroBehavior::EmptyStream => (RuntimeValue::TokenStream, "new"),
            ProcMacroBehavior::StreamIsEmpty => (RuntimeValue::TokenStream, "isEmpty"),
            ProcMacroBehavior::ExpandFails => (RuntimeValue::TokenStream, "expandExpr"),
            ProcMacroBehavior::IntoTrees => (RuntimeValue::TokenStream, "intoIter"),
            ProcMacroBehavior::Bridge => (RuntimeValue::ProcMacro, "bridge"),
            ProcMacroBehavior::PunctNew => (RuntimeValue::ProcMacro, "punctNew"),
            ProcMacroBehavior::FloatLiteral(literal) => (
                RuntimeValue::ProcMacro,
                match literal {
                    FloatLiteral::F32Unsuffixed => "f32Unsuffixed",
                    FloatLiteral::F32Suffixed => "f32Suffixed",
                    FloatLiteral::F64Unsuffixed => "f64Unsuffixed",
                    FloatLiteral::F64Suffixed => "f64Suffixed",
                },
            ),
        };
        self.js.call(self.runtime_member(namespace, name), values)
    }
}
