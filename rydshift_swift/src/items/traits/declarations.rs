//! Small declarations shared by a trait protocol's associated members.

use crate::runtime::thrown::panics;
use crate::swift::{Declaration, Function, Param, Requirement, Type};

/// `associatedtype name where ..` of a protocol.
pub(super) fn associated_type(
    name: String,
    default: Option<Type>,
    requirements: Vec<Requirement>,
) -> Declaration {
    Declaration::AssociatedType {
        name,
        conforms: None,
        default,
        requirements,
    }
}

/// A static requirement `name` of a protocol, of `params`, giving `output`.
pub(super) fn static_requirement(name: String, params: Vec<Param>, output: Type) -> Declaration {
    Declaration::Function(Function {
        name,
        is_static: true,
        generics: Vec::new(),
        params,
        throws: Some(panics()),
        output,
        requirements: Vec::new(),
        body: None,
    })
}
