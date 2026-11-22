//! The members of a forwarding enum that open the impl's witness: each requirement, which calls
//! the impl's own, and each witness its protocol names, which gives the impl's.

use super::leaves::opened_leaf;
use super::{Beside, FORWARDED, OPENED};
use crate::items::recast::{Remade, recast_through};
use crate::items::traits::erased_associated::erased_result;
use crate::swift::{
    Argument, Declaration, Expression, Function, Generic, Param, Statement, Type as SwiftType,
};

/// The member of `beside`'s enum, a witness of `parent`, that gives `member`, the witness of
/// `protocol` the impl's witness names, as `name`: the impl's witness opened, and its own.
pub(super) fn opening(
    name: &str,
    parent: &SwiftType,
    beside: &Beside,
    member: &str,
    protocol: &SwiftType,
) -> Declaration {
    let result = erased_result(protocol.clone());
    let open = Function {
        name: "opened".to_owned(),
        is_static: false,
        generics: vec![Generic {
            name: OPENED.to_owned(),
            conforms: Some(parent.clone()),
        }],
        params: vec![Param {
            label: None,
            name: "witness".to_owned(),
            ty: SwiftType::Metatype(Box::new(SwiftType::named(OPENED, &[]))),
            inout: false,
            escaping: true,
        }],
        throws: None,
        output: result.clone(),
        requirements: Vec::new(),
        body: Some(vec![Statement::Return(Some(Expression::Metatype(
            SwiftType::named(OPENED, &[member]),
        )))]),
    };
    Declaration::StaticComputed {
        name: name.to_owned(),
        ty: result,
        get: vec![
            Statement::Local(open),
            Statement::Return(Some(
                Expression::name("opened")
                    .call(vec![Expression::TypeName(beside.ty()).member(FORWARDED)]),
            )),
        ],
    }
}

/// `function`, a requirement of `protocol`, with the body that opens the impl's witness and calls
/// its own: each parameter read back as `at_opened` writes its type, a witness `handed` names
/// handed as what it names, and what it gives made the type `expanded` writes, the enum's. None where a value of the two crosses in no shape
/// `recast` makes.
pub(super) fn forwarded_function(
    function: &Function,
    protocol: &SwiftType,
    expanded: &impl Fn(&SwiftType) -> SwiftType,
    at_opened: &impl Fn(&SwiftType) -> SwiftType,
    handed: &[(String, Expression)],
    remade: &dyn Remade,
) -> Option<Function> {
    let mut body = Vec::new();
    let mut arguments = Vec::new();
    for (position, param) in function.params.iter().enumerate() {
        let ours = expanded(&param.ty);
        let theirs = at_opened(&param.ty);
        let value = Expression::name(&param.name);
        let adapted = handed
            .iter()
            .find(|(name, _)| *name == param.name)
            .map(|(_, adapter)| adapter.clone());
        let argument = if let Some(adapter) = adapted {
            adapter
        } else if param.inout && ours != theirs {
            let held = format!("held{position}");
            body.push(Statement::Var {
                name: held.clone(),
                ty: Some(theirs.clone()),
                value: Some(recast_through(
                    value.clone(),
                    &ours,
                    &theirs,
                    &opened_leaf,
                    remade,
                )?),
            });
            body.push(Statement::Defer(vec![Statement::Assign {
                target: value,
                value: recast_through(
                    Expression::name(&held),
                    &theirs,
                    &ours,
                    &opened_leaf,
                    remade,
                )?,
            }]));
            Expression::InOut(Box::new(Expression::name(&held)))
        } else if param.inout {
            Expression::InOut(Box::new(value))
        } else {
            recast_through(value, &ours, &theirs, &opened_leaf, remade)?
        };
        arguments.push(Argument {
            label: param.label.clone(),
            value: argument,
        });
    }
    let call = Expression::TypeName(SwiftType::named(OPENED, &[]))
        .member(&function.name)
        .call_with(arguments);
    let call = if function.throws.is_some() {
        call.tried()
    } else {
        call
    };
    let given_type = at_opened(&function.output);
    let ours = expanded(&function.output);
    if given_type == ours {
        body.push(Statement::Return(Some(call)));
    } else {
        body.push(Statement::Let {
            name: "given".to_owned(),
            ty: Some(given_type.clone()),
            value: Some(call),
        });
        body.push(Statement::Return(Some(recast_through(
            Expression::name("given"),
            &given_type,
            &ours,
            &opened_leaf,
            remade,
        )?)));
    }
    let open = Function {
        name: "opened".to_owned(),
        is_static: false,
        generics: vec![Generic {
            name: OPENED.to_owned(),
            conforms: Some(protocol.clone()),
        }],
        params: vec![Param {
            label: None,
            name: "witness".to_owned(),
            ty: SwiftType::Metatype(Box::new(SwiftType::named(OPENED, &[]))),
            inout: false,
            escaping: true,
        }],
        throws: function.throws.clone(),
        output: function.output.clone(),
        requirements: Vec::new(),
        body: Some(body),
    };
    let opened_call = Expression::name("opened").call(vec![
        Expression::TypeName(SwiftType::Conforming).member(FORWARDED),
    ]);
    let opened_call = if function.throws.is_some() {
        opened_call.tried()
    } else {
        opened_call
    };
    Some(Function {
        body: Some(vec![
            Statement::Local(open),
            Statement::Return(Some(opened_call)),
        ]),
        ..function.clone()
    })
}
