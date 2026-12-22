//! Constants and statics, each the function that gives its value.

use oxc_ast::ast::{BinaryOperator, Expression, Statement};
use rydshift_ir::item::{Constant, ConstantKind, ConstantRead, ThreadLocalInit};
use rydshift_ir::places::Keeping;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::{Function as JsFunction, Visibility};
use super::super::runtime::RuntimeValue;
use super::super::runtime::javascript::ReferenceField;
use super::super::runtime::locals::LocalKeyMember;

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    /// A constant or a static as the function that gives its value. A function declaration is
    /// there before any code of its module runs, so a module that reaches it during a cycle of
    /// imports finds it whole: Rust has no order of loading. A constant that is a new value at
    /// each use is computed by each call; any other, and a static, is computed once and kept in
    /// a cell that likewise exists before anything runs. A `static mut` gives that cell, which
    /// is read and written in place. A `thread_local!` is kept the same way, as its key.
    pub fn constant_declaration(&self, constant: &'ir Constant) -> Vec<Statement<'a>> {
        self.within_item(constant.symbol, || self.constant_statements(constant))
    }

    /// `() => value`: `constant`, an associated constant of a generic impl, computed where the
    /// impl's record is made, whose factory has the impl's parameters and the records of its
    /// bounds the value reads. The code around keeps its own locals.
    pub(crate) fn constant_thunk(&self, constant: &'ir Constant) -> Expression<'a> {
        let locals = self.locals.take();
        let drop_flags = self.drop_flags.take();
        let part_flags = self.part_flags.take();
        let matched = self.matched_alternatives.take();
        let outer_body = self.body.replace(Some(&constant.body));
        let mut value = None;
        let mut body = self.within_item(constant.symbol, || {
            self.collect(|| value = Some(self.expression(&constant.body.value)))
        });
        let value = value.unwrap_or_else(|| {
            self.rejected(
                constant.body.value.span,
                "rydshift: constant value is missing",
            )
        });
        self.body.set(outer_body);
        self.locals.replace(locals);
        self.drop_flags.replace(drop_flags);
        self.part_flags.replace(part_flags);
        self.matched_alternatives.replace(matched);
        body.push(self.js.ret(Some(value)));
        self.js
            .generic_arrow(&[], Vec::new(), self.compile_type(&constant.ty), body)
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
        // An addressed reference is made as the `Ref` of where its referent lies.
        let computed = self.collect(|| {
            value = Some(if self.addressed_reference(&constant.ty) {
                self.compile_addressed(&constant.body.value, Keeping::Elsewhere)
            } else {
                self.expression(&constant.body.value)
            });
        });
        let value = match value {
            Some(value) => value,
            None => self.rejected(
                constant.body.value.span,
                "rydshift: constant value is missing",
            ),
        };
        let (computed, value) = match constant.kind {
            ConstantKind::ThreadLocal(init) => (
                Vec::new(),
                self.thread_local_key(constant, init, computed, value),
            ),
            ConstantKind::Const(_) | ConstantKind::Static { .. } => (computed, value),
        };
        let visibility = if exported {
            Visibility::Exported
        } else {
            Visibility::Local
        };
        let mut statements = Vec::new();
        let mutable = matches!(constant.kind, ConstantKind::Static { mutable: true, .. });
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

    /// A `thread_local!`'s key: the runtime's `LocalKey` of the initializer, which makes the
    /// thread's value the first time it is read, and of the value's glue where it has any,
    /// which drops it as the main thread ends.
    fn thread_local_key(
        &self,
        constant: &'ir Constant,
        init: ThreadLocalInit,
        computed: Vec<Statement<'a>>,
        value: Expression<'a>,
    ) -> Expression<'a> {
        let js = &self.js;
        let held = if let Type::Std(StdType::LocalKey, held) = &constant.ty {
            held.first()
        } else {
            None
        };
        let output = held.map(|held| self.compile_type(held));
        let glue = held.and_then(|held| self.drop_function(held));
        let mut initializer = computed;
        initializer.push(js.ret(Some(value)));
        // A key of a `const { .. }` value with glue makes it before a `set` replaces it.
        let member = match (init, glue.is_some()) {
            (ThreadLocalInit::Const, true) => LocalKeyMember::NewConstant,
            (ThreadLocalInit::Lazy, _) | (ThreadLocalInit::Const, false) => LocalKeyMember::New,
        };
        js.call(
            self.runtime_member(RuntimeValue::LocalKey, member.as_str()),
            std::iter::once(js.arrow(Vec::new(), output, initializer)).chain(glue),
        )
    }

    /// What the function of a static gives: its value, or the cell a `static mut` is held in.
    pub(crate) fn static_cell(&self, symbol: SymbolId, span: SpanId) -> Expression<'a> {
        self.js.call(self.symbol(symbol, span), [])
    }
}
