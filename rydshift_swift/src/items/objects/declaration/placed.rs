//! What a trait object's conformer says of where the value it was made of lies, which a pointer
//! to the object has as its address, and of its vtable, which such a pointer is compared by
//! after that: one for each impl, the witness the conformer is generic at.

use super::Holder;
use crate::runtime::Runtime;
use crate::swift::{Declaration, Expression, Function, Param, Statement, Type as SwiftType};

/// The member that says where the value lies.
pub(crate) const PLACE_ADDRESS: &str = "placeAddress";

/// The method that gives the conformer at another place.
pub(crate) const PLACED: &str = "placed";

/// `PlaceAddress?`.
fn optional_address() -> SwiftType {
    SwiftType::Named {
        path: vec!["Swift".to_owned(), "Optional".to_owned()],
        arguments: vec![Runtime::PlaceAddress.ty(Vec::new())],
    }
}

/// The conformer's members of where its value lies and of its vtable. A box's value lies in
/// the box; a place's or a loan's where it was made of, which `placed(at:)` gives.
pub(super) fn placed_members(holder: Holder, witness: &SwiftType) -> Vec<Declaration> {
    let vtable = Declaration::Computed {
        name: "rustVtable".to_owned(),
        ty: SwiftType::named("Swift", &["UInt"]),
        get: vec![Statement::Return(Some(
            Expression::TypeName(SwiftType::named("Swift", &["UInt"])).call_labelled(
                "bitPattern",
                Expression::TypeName(SwiftType::named("Swift", &["ObjectIdentifier"]))
                    .call(vec![Expression::Metatype(witness.clone())]),
            ),
        ))],
        set: None,
    };
    match holder {
        Holder::Boxed => vec![
            Declaration::Computed {
                name: PLACE_ADDRESS.to_owned(),
                ty: optional_address(),
                get: vec![Statement::Return(Some(
                    Expression::TypeName(Runtime::PlaceAddress.ty(Vec::new()))
                        .call(vec![Expression::SelfValue.member(super::VALUE_FIELD)]),
                ))],
                set: None,
            },
            vtable,
        ],
        Holder::Placed | Holder::Lent => vec![
            Declaration::Stored {
                name: PLACE_ADDRESS.to_owned(),
                ty: optional_address(),
            },
            Declaration::Function(Function {
                name: PLACED.to_owned(),
                is_static: false,
                generics: Vec::new(),
                params: vec![Param {
                    label: Some("at".to_owned()),
                    name: "address".to_owned(),
                    ty: optional_address(),
                    inout: false,
                    escaping: false,
                }],
                throws: None,
                output: SwiftType::named("Self", &[]),
                requirements: Vec::new(),
                body: Some(vec![
                    Statement::Var {
                        name: "placed".to_owned(),
                        ty: None,
                        value: Some(Expression::SelfValue),
                    },
                    Statement::Assign {
                        target: Expression::name("placed").member(PLACE_ADDRESS),
                        value: Expression::name("address"),
                    },
                    Statement::Return(Some(Expression::name("placed"))),
                ]),
            }),
            vtable,
        ],
    }
}

/// The statement of an initializer that says the value lies nowhere a pointer was made of.
pub(super) fn unplaced_assignment() -> Statement {
    Statement::Assign {
        target: Expression::SelfValue.member(PLACE_ADDRESS),
        value: Expression::Literal(crate::swift::Literal::Nil),
    }
}

/// The members of a conformer that holds another object, which forward to that object's.
pub(crate) fn forwarded_placed_members(original: &str) -> Vec<Declaration> {
    let of_object = |member: &str| {
        Expression::TypeName(Runtime::RawPointers.ty(Vec::new()))
            .member(member)
            .call_labelled("ofObject", Expression::SelfValue.member(original))
    };
    vec![
        Declaration::Computed {
            name: PLACE_ADDRESS.to_owned(),
            ty: optional_address(),
            get: vec![Statement::Return(Some(of_object(PLACE_ADDRESS)))],
            set: None,
        },
        Declaration::Computed {
            name: "rustVtable".to_owned(),
            ty: SwiftType::named("Swift", &["UInt"]),
            get: vec![Statement::Return(Some(of_object("vtable")))],
            set: None,
        },
    ]
}
