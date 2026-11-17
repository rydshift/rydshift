//! What a witness of an iterator trait says of the provided methods its impl writes its own of,
//! which a call through a bound asks before calling the requirement (`OwnedProvided`).

use crate::runtime::Runtime;
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Literal, Param, Statement,
    Type as SwiftType,
};

/// The name of the function `declared` is, on the main actor or not.
pub(super) fn declared_name(declared: &Declaration) -> Option<String> {
    if let Declaration::Function(function) = declared {
        return Some(function.name.clone());
    }
    if let Declaration::MainActor(inner) = declared {
        return declared_name(inner);
    }
    None
}

/// The member of a witness that says which of `owned`, provided methods, its impl writes its own
/// of.
pub(super) fn owns(owned: &[String]) -> Declaration {
    let method = "method";
    let asked = owned
        .iter()
        .map(|name| Expression::Binary {
            operator: "==",
            lhs: Box::new(Expression::name(method)),
            rhs: Box::new(Expression::Implicit(name.clone())),
        })
        .reduce(|either, or| Expression::Binary {
            operator: "||",
            lhs: Box::new(either),
            rhs: Box::new(or),
        })
        .unwrap_or(Expression::Literal(Literal::Bool(false)));
    Declaration::Function(SwiftFunction {
        name: "owns".to_owned(),
        is_static: true,
        generics: Vec::new(),
        params: vec![Param {
            label: None,
            name: method.to_owned(),
            ty: Runtime::OwnedProvided.ty(Vec::new()),
            inout: false,
            escaping: true,
        }],
        throws: None,
        output: SwiftType::named("Swift", &["Bool"]),
        requirements: Vec::new(),
        body: Some(vec![Statement::Return(Some(asked))]),
    })
}
