//! The names const parameters are handed under.

use std::rc::Rc;

use rydshift_ir::generics::{GenericParamId, ParamOwner, Placeholder};

use crate::TsCodegen;
use crate::names::{NameScope, is_constant_taken};

/// A const parameter is a value the function is handed under the name Rust gives it, with
/// underscores after it while the module binds that name for something else. One that stands for a
/// constant glue is handed has a name of its own.
fn const_parameter(id: &GenericParamId, module: Option<&NameScope>) -> String {
    let mut name = id.name.clone();
    let placed = id.owner == ParamOwner::Placeholder(Placeholder::GlueConstant);
    while !placed && (is_constant_taken(&name) || module.is_some_and(|scope| scope.contains(&name)))
    {
        name.push('_');
    }
    name
}

impl TsCodegen<'_, '_> {
    /// The name of the const parameter `id` in the module being written: in a constant computed at
    /// other arguments, what its item's parameter is given.
    pub(crate) fn const_parameter(&self, id: &GenericParamId) -> String {
        if let Some(given) = self.given_constants.borrow().get(id) {
            return given.clone();
        }
        const_parameter(id, self.naming.scopes.get(&self.module.id).map(Rc::as_ref))
    }
}
