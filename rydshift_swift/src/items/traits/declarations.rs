//! Small Swift protocol declarations shared by trait lowering.

use crate::runtime::panics;
use crate::swift::{Declaration, Function as SwiftFunction, Param, Requirement, Type as SwiftType};

/// `associatedtype name where ..` of a protocol.
pub(super) fn associated_type(name: String, requirements: Vec<Requirement>) -> Declaration {
    Declaration::AssociatedType {
        name,
        conforms: None,
        requirements,
    }
}

/// A static requirement `name` of a protocol, of `params`, giving `output`.
pub(super) fn static_requirement(
    name: String,
    params: Vec<Param>,
    output: SwiftType,
) -> Declaration {
    Declaration::Function(SwiftFunction {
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
