//! Constants and statics, each the function that gives its value.

use oxc_ast::ast::{BinaryOperator, Expression, Statement};
use rydshift_ir::item::{Constant, ConstantKind, ConstantRead};
use rydshift_ir::symbol::{SpanId, SymbolId};

use super::super::TsCodegen;
use super::super::js::{Function as JsFunction, Visibility};
use super::super::runtime::javascript::ReferenceField;

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    /// A constant or a static as the function that gives its value. A function declaration is
    /// there before any code of its module runs, so a module that reaches it during a cycle of
    /// imports finds it whole: Rust has no order of loading. A constant that is a new value at
    /// each use is computed by each call; any other, and a static, is computed once and kept in
    /// a cell that likewise exists before anything runs. A `static mut` gives that cell, which
    /// is read and written in place.
    pub fn constant_declaration(&self, constant: &'ir Constant) -> Vec<Statement<'a>> {
        self.within_item(constant.symbol, || self.constant_statements(constant))
    }

    fn constant_statements(&self, constant: &'ir Constant) -> Vec<Statement<'a>> {
        let Some(name) = self.naming.symbols.get(&constant.symbol) else {
            return Vec::new();
        };
        let js = &self.js;
        self.start_function_names();
        self.start_body(&constant.body);
        let exported = self.naming.exports.contains(&constant.symbol);
        let mut value = None;
        let computed = self.collect(|| value = Some(self.expression(&constant.body.value)));
        let value = match value {
            Some(value) => value,
            None => self.rejected(
                constant.body.value.span,
                "rydshift: constant value is missing",
            ),
        };
        let visibility = if exported {
            Visibility::Exported
        } else {
            Visibility::Local
        };
        let mut statements = Vec::new();
        let mutable = constant.kind == ConstantKind::Static { mutable: true };
        let held = ReferenceField::Value.as_str();
        let cell_type = || {
            js.ty_object(vec![(
                held.to_owned(),
                self.compile_type(&constant.ty),
                false,
            )])
        };
        let body = if constant.kind == ConstantKind::Const(ConstantRead::Fresh) {
            let mut body = computed;
            body.push(js.ret(Some(value)));
            body
        } else {
            let cell = self
                .names
                .borrow_mut()
                .fresh(&format!("{}Cell", name.binding));
            statements.push(js.var_decl(&cell, js.ty_union(vec![cell_type(), js.ty_undefined()])));
            let mut fill = computed;
            fill.push(js.expr_stmt(js.assign(
                js.target_ident(&cell),
                js.object([(held.to_owned(), value)]),
            )));
            vec![
                js.if_stmt(
                    js.binary(
                        js.ident(&cell),
                        BinaryOperator::StrictEquality,
                        js.undefined(),
                    ),
                    fill,
                    None,
                ),
                js.ret(Some(if mutable {
                    js.ident(&cell)
                } else {
                    js.member(js.ident(&cell), held)
                })),
            ]
        };
        statements.push(js.function_decl(
            &name.binding,
            visibility,
            JsFunction {
                type_params: Vec::new(),
                params: Vec::new(),
                return_type: if mutable {
                    cell_type()
                } else {
                    self.compile_type(&constant.ty)
                },
                body,
            },
        ));
        statements
    }

    /// What the function of a static gives: its value, or the cell a `static mut` is held in.
    pub(crate) fn static_cell(&self, symbol: SymbolId, span: SpanId) -> Expression<'a> {
        self.js.call(self.symbol(symbol, span), [])
    }
}
