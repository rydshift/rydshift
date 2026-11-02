//! Requirements and implementations shared by the object conformers.

use super::{GLUE, Holder, VALUE_FIELD, format_method_name, param, witness_value};
use crate::drops::glues::VALUE;
use crate::items::objects::shape::{Formatted, Receiver};
use crate::runtime::{Runtime, panic_type};
use crate::swift::{
    Argument, Declaration, Expression, Function as SwiftFunction, Statement, Type as SwiftType,
};

pub(super) fn receiver(holder: Holder, kind: Receiver, value: SwiftType) -> Option<Expression> {
    let held = Expression::SelfValue.member(VALUE_FIELD);
    match (holder, kind) {
        (Holder::Boxed, Receiver::Shared) | (Holder::Placed, Receiver::Shared) => {
            Some(held.member(VALUE_FIELD))
        }
        (Holder::Lent, Receiver::Shared) => Some(held),
        (Holder::Boxed, Receiver::Mutable) => Some(mutable_box_reference(value)),
        (Holder::Placed, Receiver::Mutable) => Some(held),
        (Holder::Lent, Receiver::Mutable) => None,
        (Holder::Boxed, Receiver::Boxed) => Some(held),
        (Holder::Placed | Holder::Lent, Receiver::Boxed) => None,
    }
}

fn mutable_box_reference(value: SwiftType) -> Expression {
    Expression::Call {
        callee: Box::new(Runtime::MutRef.value()),
        arguments: vec![
            Argument {
                label: Some("get".to_owned()),
                value: Expression::Closure {
                    params: Vec::new(),
                    throws: None,
                    output: value.clone(),
                    body: vec![Statement::Return(Some(
                        Expression::SelfValue
                            .member(VALUE_FIELD)
                            .member(VALUE_FIELD),
                    ))],
                },
            },
            Argument {
                label: Some("set".to_owned()),
                value: Expression::Closure {
                    params: vec![("newValue".to_owned(), value)],
                    throws: None,
                    output: SwiftType::unit(),
                    body: vec![Statement::Assign {
                        target: Expression::SelfValue
                            .member(VALUE_FIELD)
                            .member(VALUE_FIELD),
                        value: Expression::name("newValue"),
                    }],
                },
            },
        ],
    }
}

pub(super) fn drop_requirement() -> SwiftFunction {
    SwiftFunction {
        name: "drop".to_owned(),
        is_static: false,
        generics: Vec::new(),
        params: Vec::new(),
        throws: Some(panic_type()),
        output: SwiftType::unit(),
        requirements: Vec::new(),
        body: None,
    }
}

pub(super) fn drop_implementation() -> SwiftFunction {
    let mut function = drop_requirement();
    function.body = Some(vec![Statement::Expression(
        Expression::SelfValue.member(GLUE).call(Vec::new()).tried(),
    )]);
    function
}

pub(super) fn format_requirement(formatted: Formatted) -> SwiftFunction {
    SwiftFunction {
        name: format_method_name(formatted).to_owned(),
        is_static: false,
        generics: Vec::new(),
        params: vec![param("formatter", Runtime::Formatter.ty(Vec::new()))],
        throws: Some(panic_type()),
        output: Runtime::FmtResult.ty(Vec::new()),
        requirements: Vec::new(),
        body: None,
    }
}

pub(super) fn format_implementation(
    formatted: Formatted,
    holder: Holder,
    witness: SwiftType,
) -> SwiftFunction {
    let called_on = receiver(holder, Receiver::Shared, witness_value(&witness))
        .unwrap_or(Expression::SelfValue.member(VALUE_FIELD));
    let mut function = format_requirement(formatted);
    function.body = Some(vec![Statement::Return(Some(
        Expression::TypeName(witness)
            .member("fmt")
            .call(vec![called_on, Expression::name("formatter")])
            .tried(),
    ))]);
    function
}

pub(super) fn any_requirement() -> SwiftFunction {
    SwiftFunction {
        name: "dynAny".to_owned(),
        is_static: false,
        generics: Vec::new(),
        params: Vec::new(),
        throws: None,
        output: Runtime::DynAny.ty(Vec::new()),
        requirements: Vec::new(),
        body: None,
    }
}

pub(super) fn any_implementation(holder: Holder, witness: SwiftType) -> SwiftFunction {
    let value = Expression::SelfValue.member(VALUE_FIELD);
    let (label, held) = match holder {
        Holder::Boxed => ("place", mutable_box_reference(witness_value(&witness))),
        Holder::Placed => ("place", value),
        Holder::Lent => ("shared", value),
    };
    let made = Runtime::DynAny.value().call_with(vec![
        Argument::unlabelled(
            Expression::TypeName(witness)
                .member("typeId")
                .call(Vec::new()),
        ),
        Argument {
            label: Some(label.to_owned()),
            value: held,
        },
        Argument::unlabelled(Expression::SelfValue.member(GLUE)),
    ]);
    let mut function = any_requirement();
    function.body = Some(vec![Statement::Return(Some(made))]);
    function
}

pub(super) fn format_witness(
    formatted: Formatted,
    object: &SwiftType,
    shape: &super::super::shape::ObjectShape<'_>,
) -> Declaration {
    Declaration::Witness {
        name: formatted.witness().to_owned(),
        generics: shape
            .associated
            .iter()
            .map(|associated| crate::swift::Generic {
                name: associated.name.clone(),
                conforms: None,
            })
            .collect(),
        conforms: vec![formatted.protocol().ty(Vec::new())],
        requirements: Vec::new(),
        members: vec![
            Declaration::TypeAlias {
                name: VALUE.to_owned(),
                ty: object.clone(),
            },
            Declaration::Function(SwiftFunction {
                name: "fmt".to_owned(),
                is_static: true,
                generics: Vec::new(),
                params: vec![
                    param("value", object.clone()),
                    param("formatter", Runtime::Formatter.ty(Vec::new())),
                ],
                throws: Some(panic_type()),
                output: Runtime::FmtResult.ty(Vec::new()),
                requirements: Vec::new(),
                body: Some(vec![Statement::Return(Some(
                    Expression::name("value")
                        .member(format_method_name(formatted))
                        .call(vec![Expression::name("formatter")])
                        .tried(),
                ))]),
            }),
        ],
    }
}
