//! The runtime's values and types as a module names them: each imported under its name, unless
//! an item of the module has it.

use oxc_ast::ast::{Expression as JsExpression, TSType};

use super::RuntimeValue;
use super::types::RuntimeType;
use crate::TsCodegen;

impl<'a> TsCodegen<'_, 'a> {
    /// The name this module binds a runtime export under: its own, unless an item of the module
    /// has it.
    pub(crate) fn runtime_local(&self, name: &'static str) -> &str {
        self.naming
            .runtime_aliases
            .get(&(self.module.id, name))
            .map_or(name, String::as_str)
    }

    /// A runtime value, imported under its name.
    pub(crate) fn runtime(&self, value: RuntimeValue) -> JsExpression<'a> {
        self.runtime_values.borrow_mut().insert(value);
        self.js.ident(self.runtime_local(value.as_str()))
    }

    /// `Namespace.member`.
    pub(crate) fn runtime_member(&self, namespace: RuntimeValue, member: &str) -> JsExpression<'a> {
        self.js.member(self.runtime(namespace), member)
    }

    /// A runtime type, imported under its name.
    pub(crate) fn runtime_type(&self, ty: RuntimeType) -> TSType<'a> {
        self.runtime_types.borrow_mut().insert(ty);
        self.js.ty_ref(self.runtime_local(ty.as_str()), Vec::new())
    }

    /// The name a runtime type is imported under, as a declaration that names it is written.
    pub(crate) fn runtime_type_name(&self, ty: RuntimeType) -> String {
        self.runtime_types.borrow_mut().insert(ty);
        self.runtime_local(ty.as_str()).to_owned()
    }

    pub(crate) fn runtime_type_with_arguments(
        &self,
        ty: RuntimeType,
        arguments: Vec<TSType<'a>>,
    ) -> TSType<'a> {
        self.runtime_types.borrow_mut().insert(ty);
        self.js.ty_ref(self.runtime_local(ty.as_str()), arguments)
    }
}
