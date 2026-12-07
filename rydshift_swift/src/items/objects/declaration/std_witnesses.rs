//! The witnesses of the standard library's traits an object's namespace declares: those of its
//! formatting, `Error` and `Any`, which generic code bound by them is handed for the object.

use super::{format_method_name, param};
use crate::drops::glues::VALUE;
use crate::items::objects::shape::{Formatted, ObjectShape};
use crate::items::objects::{ANY_WITNESS, ERROR_WITNESS, ErrorMethod};
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Generic, Param, Statement,
    Type as SwiftType,
};
use crate::witnesses::associated::bound_member;

pub(super) fn format_witness(
    formatted: Formatted,
    object: &SwiftType,
    shape: &ObjectShape<'_>,
) -> Declaration {
    Declaration::Witness {
        name: formatted.witness().to_owned(),
        generics: shape
            .associated
            .iter()
            .map(|associated| Generic {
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
                throws: Some(panics()),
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

/// The object's impl of `Error`, which its trait has as a supertrait: it writes the object by its
/// own `Display` and `Debug`, and gives the source, description and cause the object gives.
pub(super) fn error_witness(object: &SwiftType, shape: &ObjectShape<'_>) -> Declaration {
    let arguments: Vec<SwiftType> = shape
        .associated
        .iter()
        .map(|associated| SwiftType::named(&associated.name, &[]))
        .collect();
    let formatting = |formatted: Formatted| SwiftType::Named {
        path: vec![formatted.witness().to_owned()],
        arguments: arguments.clone(),
    };
    Declaration::Witness {
        name: ERROR_WITNESS.to_owned(),
        generics: shape
            .associated
            .iter()
            .map(|associated| Generic {
                name: associated.name.clone(),
                conforms: None,
            })
            .collect(),
        conforms: vec![Runtime::ErrorWitness.ty(Vec::new())],
        requirements: Vec::new(),
        members: vec![
            Declaration::TypeAlias {
                name: VALUE.to_owned(),
                ty: object.clone(),
            },
            Declaration::TypeAlias {
                name: bound_member(0),
                ty: formatting(Formatted::Debug),
            },
            Declaration::TypeAlias {
                name: bound_member(1),
                ty: formatting(Formatted::Display),
            },
        ]
        .into_iter()
        .chain(ErrorMethod::ALL.map(|method| {
            Declaration::Function(SwiftFunction {
                name: method.method().to_owned(),
                is_static: true,
                generics: Vec::new(),
                params: vec![param("value", object.clone())],
                throws: Some(panics()),
                output: method.output(),
                requirements: Vec::new(),
                body: Some(vec![Statement::Return(Some(
                    Expression::name("value")
                        .member(method.requirement())
                        .call(Vec::new())
                        .tried(),
                ))]),
            })
        }))
        .collect(),
    }
}

/// The object's impl of `Any`, which its trait has as a supertrait: the identity of the object's
/// type is that of the witness it is generic at, and `type_id` of an object that of the value it
/// was made of.
pub(super) fn any_witness(object: &SwiftType, shape: &ObjectShape<'_>) -> Declaration {
    let mut identity = "ObjectIdentity".to_owned();
    while shape
        .associated
        .iter()
        .any(|associated| associated.name == identity)
    {
        identity.insert_str(0, "Object");
    }
    let type_id = |params: Vec<Param>, body: Expression| {
        Declaration::Function(SwiftFunction {
            name: "typeId".to_owned(),
            is_static: true,
            generics: Vec::new(),
            params,
            throws: None,
            output: Runtime::TypeId.ty(Vec::new()),
            requirements: Vec::new(),
            body: Some(vec![Statement::Return(Some(body))]),
        })
    };
    let mut generics: Vec<Generic> = shape
        .associated
        .iter()
        .map(|associated| Generic {
            name: associated.name.clone(),
            conforms: None,
        })
        .collect();
    generics.push(Generic {
        name: identity.clone(),
        conforms: Some(Runtime::AnyWitness.ty(Vec::new())),
    });
    Declaration::Witness {
        name: ANY_WITNESS.to_owned(),
        generics,
        conforms: vec![Runtime::AnyWitness.ty(Vec::new())],
        requirements: Vec::new(),
        members: vec![
            Declaration::TypeAlias {
                name: VALUE.to_owned(),
                ty: object.clone(),
            },
            type_id(
                Vec::new(),
                Expression::TypeName(SwiftType::named(&identity, &[]))
                    .member("typeId")
                    .call(Vec::new()),
            ),
            type_id(
                vec![Param {
                    escaping: true,
                    label: Some("of".to_owned()),
                    name: "value".to_owned(),
                    ty: object.clone(),
                    inout: false,
                }],
                Expression::name("value")
                    .member("dynAny")
                    .call(Vec::new())
                    .member("typeId")
                    .call(Vec::new()),
            ),
        ],
    }
}
