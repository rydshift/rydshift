//! The concrete layout retained by a trait object.

use crate::runtime::{LayoutName, Runtime};
use crate::swift::{Expression, Function, Statement};

pub(super) const LAYOUT: &str = "rustLayout";
pub(super) const LAYOUT_FIELD: &str = "layout";

pub(super) fn layout_requirement() -> Function {
    Function {
        name: LAYOUT.to_owned(),
        is_static: false,
        generics: Vec::new(),
        params: Vec::new(),
        throws: None,
        output: Runtime::Layout(LayoutName::RustLayout).ty(Vec::new()),
        requirements: Vec::new(),
        body: None,
    }
}

pub(super) fn layout_implementation() -> Function {
    let mut function = layout_requirement();
    function.body = Some(vec![Statement::Return(Some(
        Expression::SelfValue.member(LAYOUT_FIELD),
    ))]);
    function
}
