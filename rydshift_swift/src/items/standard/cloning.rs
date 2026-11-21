//! The `cloneFrom` of a witness of a `Clone` impl of the crate's that writes no `clone_from`.

use rydshift_ir::item::Impl;
use rydshift_ir::symbol::SpanId;

use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{
    Argument, Declaration, Expression, Function as SwiftFunction, Param, Statement, Type,
};

impl SwiftCodegen<'_> {
    /// `CloneWitness.cloneFrom` of an impl that writes none, of a type with glue: the clone of the
    /// source in the place, and what the place held dropped.
    pub(super) fn clone_from_member(
        &self,
        implementation: &Impl,
        place: SpanId,
    ) -> Option<Declaration> {
        let value_type = self.swift_type(&implementation.self_ty, Some(place))?;
        let glue = self.dropping_closure(&implementation.self_ty, place)?;
        let param = |name: &str, label: Option<&str>, ty: Type, inout: bool| Param {
            escaping: true,
            label: label.map(str::to_owned),
            name: name.to_owned(),
            ty,
            inout,
        };
        let made = Expression::name("Self")
            .member("clone")
            .call_with(vec![
                Argument::unlabelled(Expression::name("source")),
                Argument {
                    label: Some("at".to_owned()),
                    value: Expression::name("location"),
                },
            ])
            .tried();
        Some(Declaration::Function(SwiftFunction {
            name: "cloneFrom".to_owned(),
            is_static: true,
            generics: Vec::new(),
            params: vec![
                param("value", None, value_type.clone(), true),
                param("source", None, value_type.clone(), false),
                param(
                    "location",
                    Some("at"),
                    Runtime::Location.ty(Vec::new()),
                    false,
                ),
            ],
            throws: Some(panics()),
            output: Type::unit(),
            requirements: Vec::new(),
            body: Some(vec![
                Statement::Let {
                    name: "made".to_owned(),
                    ty: None,
                    value: Some(made),
                },
                Statement::Let {
                    name: "held".to_owned(),
                    ty: None,
                    value: Some(Expression::name("value")),
                },
                Statement::Assign {
                    target: Expression::name("value"),
                    value: Expression::name("made"),
                },
                // Bound first: a closure on a line of its own is a trailing closure of the line
                // before.
                Statement::Let {
                    name: "dropping".to_owned(),
                    ty: None,
                    value: Some(glue),
                },
                Statement::Expression(
                    Expression::name("dropping")
                        .call(vec![Expression::name("held")])
                        .tried(),
                ),
            ]),
        }))
    }
}
