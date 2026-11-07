//! Parameters and the items of `for` loops: a local that holds the value, and a pattern that
//! may take it apart. What the pattern binds is dropped before what is left of the value.

use oxc_ast::ast::{Expression as JsExpression, Statement};
use rydshift_ir::item::Param;
use rydshift_ir::symbol::LocalId;

use super::{DropFlagState, TsCodegen};
use crate::names::value_case;

impl<'a> TsCodegen<'_, 'a> {
    /// The statements of a function or a closure whose parameters are bound to their output
    /// names: their flags and the patterns that take them apart, then `body`.
    /// Each parameter's pattern's bindings are dropped before what is left of the parameter,
    /// and the parameters from the last to the first.
    pub(crate) fn bind_parameters(
        &self,
        params: &[Param],
        body: impl FnOnce(),
    ) -> Vec<Statement<'a>> {
        // The flags are declared before anything is compiled, so that every move finds them.
        let mut statements: Vec<Statement<'a>> = params
            .iter()
            .flat_map(|param| self.binder_flags(param))
            .collect();
        // A pattern that always matches cannot panic: every binding is made before the `try`s
        // whose `finally`s drop them, so a panic of what follows drops every parameter.
        let mut bound = Vec::with_capacity(params.len());
        for param in params {
            let mut locals = Vec::new();
            statements.extend(self.collect(|| locals = self.destructure(param)));
            bound.push((param.local, locals));
        }
        self.root_temporary_holders.borrow_mut().push(Vec::new());
        let mut inner = self.collect(body);
        let root = self
            .root_temporary_holders
            .borrow_mut()
            .pop()
            .unwrap_or_default();
        if !root.is_empty() {
            let wrapped = self.collect(|| self.push_dropping(root, inner));
            inner = wrapped;
        }
        for (local, locals) in bound.into_iter().rev() {
            inner = self.wrap_local_drops(&locals, inner);
            inner = self.wrap_local_drops(&[local], inner);
        }
        statements.extend(inner);
        statements
    }

    /// One iteration of a `for` loop that binds `item` to `value`: the item, the pattern that
    /// takes it apart, then `body`. What the pattern binds is dropped first, then what is left
    /// of the item.
    pub(crate) fn bind_item(
        &self,
        item: &Param,
        value: JsExpression<'a>,
        body: impl FnOnce(),
    ) -> Vec<Statement<'a>> {
        let mut statements = Vec::new();
        if let Some(declared) = self.body.get().and_then(|body| body.local(item.local)) {
            let name = self.bind_local(item.local, &value_case(&declared.name));
            statements.push(self.js.let_decl(
                &name,
                Some(self.compile_type(&declared.ty)),
                Some(value),
                !declared.mutable,
            ));
        }
        statements.extend(self.binder_flags(item));
        let mut bound = Vec::new();
        let mut binding = self.collect(|| bound = self.destructure(item));
        let body = self.collect(body);
        binding.extend(self.wrap_local_drops(&bound, body));
        statements.extend(self.wrap_local_drops(&[item.local], binding));
        statements
    }

    /// The flags of a binder's local, which holds its value from the start.
    fn binder_flags(&self, binder: &Param) -> Vec<Statement<'a>> {
        self.register_drop_flag(binder.local, DropFlagState::Live)
            .into_iter()
            .chain(self.register_part_flags(binder.local))
            .collect()
    }

    /// Binds a binder's pattern from its local, which loses what the pattern takes, and returns
    /// the locals the pattern binds.
    fn destructure(&self, binder: &Param) -> Vec<LocalId> {
        let Some(pattern) = &binder.pattern else {
            return Vec::new();
        };
        let value = self.compile_expr(&binder.scrutinee());
        self.bind_pattern_value(pattern, value);
        let mut bound = Vec::new();
        self.pattern_drop_locals(pattern, &mut bound);
        bound
    }
}
