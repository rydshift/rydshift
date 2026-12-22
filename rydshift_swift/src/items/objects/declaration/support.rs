//! Requirements and implementations shared by the object conformers.

use super::super::layout::LAYOUT_FIELD;
use super::{COUNTED, GLUE, Holder, VALUE_FIELD, format_method_name, param, witness_value};
use crate::drops::glues::VALUE;
use crate::items::objects::shape::{Formatted, Receiver};
use crate::items::objects::{ERROR_HELD, ErrorMethod, IDENTITY_FIELD};
use crate::runtime::Runtime;
use crate::runtime::dyn_witness::DynWitness;
use crate::runtime::thrown::{panic_type, panics};
use crate::swift::{
    Argument, Expression, Function as SwiftFunction, Generic, Param, Statement, Type as SwiftType,
};

pub(super) fn glue_type() -> SwiftType {
    SwiftType::Function {
        params: Vec::new(),
        throws: Some(Box::new(panic_type())),
        output: Box::new(SwiftType::unit()),
    }
}

pub(super) fn counted_receiver(receiver: Receiver) -> (Vec<Generic>, Vec<Param>) {
    match receiver {
        Receiver::Counted => (
            vec![Generic {
                name: super::COUNTED_OBJECT.to_owned(),
                conforms: None,
            }],
            vec![param(
                super::COUNTED,
                Runtime::Rc.ty(vec![SwiftType::named(super::COUNTED_OBJECT, &[])]),
            )],
        ),
        Receiver::Shared
        | Receiver::Kept
        | Receiver::Mutable
        | Receiver::Passed
        | Receiver::Boxed => (Vec::new(), Vec::new()),
    }
}

pub(super) fn receiver(holder: Holder, kind: Receiver, value: SwiftType) -> Option<Expression> {
    let held = Expression::SelfValue.member(VALUE_FIELD);
    match (holder, kind) {
        (Holder::Boxed | Holder::Placed | Holder::Lent, Receiver::Counted) => {
            let shared = receiver(holder, Receiver::Shared, value.clone())?;
            Some(
                Expression::TypeName(Runtime::Rc.ty(vec![value]))
                    .member("handedOn")
                    .call_with(vec![
                        Argument::unlabelled(shared),
                        Argument {
                            label: Some("from".to_owned()),
                            value: Expression::name(COUNTED),
                        },
                    ]),
            )
        }
        (Holder::Boxed, Receiver::Shared) | (Holder::Placed, Receiver::Shared) => {
            Some(held.member(VALUE_FIELD))
        }
        (Holder::Lent, Receiver::Shared) => Some(held),
        // A kept receiver is the place of the value, at where the object says it lies.
        (Holder::Lent, Receiver::Kept) => Some(placed_here(
            Runtime::MutRef.value().call_labelled("holding", held),
        )),
        (Holder::Placed, Receiver::Kept) => Some(placed_here(held)),
        (Holder::Boxed, Receiver::Kept) => Some(placed_here(mutable_box_reference(value))),
        (Holder::Boxed, Receiver::Mutable) => Some(mutable_box_reference(value)),
        (Holder::Placed, Receiver::Mutable) => Some(held),
        (Holder::Lent, Receiver::Mutable | Receiver::Passed) => None,
        // The place of the value, which the box or the reference holds.
        (Holder::Boxed | Holder::Placed, Receiver::Passed) => {
            Some(Expression::InOut(Box::new(held.member(VALUE_FIELD))))
        }
        (Holder::Boxed, Receiver::Boxed) => Some(held),
        // An object that owns a box through a view of its place, as one made at its impl's types
        // holds it (`made_value.rs`), hands a box of what the view reads, which the call consumes
        // as it consumes the object, whose glue then never runs.
        (Holder::Placed, Receiver::Boxed) => {
            Some(Runtime::Box.value().call(vec![held.member(VALUE_FIELD)]))
        }
        (Holder::Lent, Receiver::Boxed) => None,
    }
}

/// `reference` at where the object's value lies.
fn placed_here(reference: Expression) -> Expression {
    reference.member(super::placed::PLACED).call_labelled(
        "at",
        Expression::SelfValue.member(super::placed::PLACE_ADDRESS),
    )
}

pub(super) fn mutable_box_reference(value: SwiftType) -> Expression {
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
        throws: Some(panics()),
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
        throws: Some(panics()),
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
        output: Runtime::Dyn(DynWitness::Any).ty(Vec::new()),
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
    let made = Runtime::Dyn(DynWitness::Any).value().call_with(vec![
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
        Argument::unlabelled(Expression::SelfValue.member(LAYOUT_FIELD)),
    ]);
    let mut function = any_requirement();
    function.body = Some(vec![Statement::Return(Some(made))]);
    function
}

pub(super) fn error_requirement(method: ErrorMethod) -> SwiftFunction {
    SwiftFunction {
        name: method.requirement().to_owned(),
        is_static: false,
        generics: Vec::new(),
        params: Vec::new(),
        throws: Some(panics()),
        output: method.output(),
        requirements: Vec::new(),
        body: None,
    }
}

/// The requirements of an object of a trait that stands on `Error`: each of its methods, and what
/// a `dyn Error` made of the object downcasts by.
pub(super) fn error_requirements() -> [SwiftFunction; 4] {
    let [source, description, cause] = ErrorMethod::ALL.map(error_requirement);
    let held = SwiftFunction {
        name: ERROR_HELD.to_owned(),
        is_static: false,
        generics: Vec::new(),
        params: Vec::new(),
        throws: None,
        output: Runtime::Dyn(DynWitness::Error)
            .ty(Vec::new())
            .member("Held", Vec::new()),
        requirements: Vec::new(),
        body: None,
    };
    [source, description, cause, held]
}

/// `errorHeld` of an object that holds its value as `holder` says, by `witness`: the identity it
/// keeps, and a shared borrow of the value or the place it lends.
pub(super) fn error_held_implementation(holder: Holder, witness: SwiftType) -> SwiftFunction {
    let value = Expression::SelfValue.member(VALUE_FIELD);
    let (label, held) = match holder {
        Holder::Boxed => ("place", mutable_box_reference(witness_value(&witness))),
        Holder::Placed => ("place", value),
        Holder::Lent => ("shared", value),
    };
    let made = Runtime::Dyn(DynWitness::Error)
        .value()
        .member("Held")
        .call_with(vec![
            Argument::unlabelled(Expression::SelfValue.member(IDENTITY_FIELD)),
            Argument {
                label: Some(label.to_owned()),
                value: held,
            },
        ]);
    let [.., mut function] = error_requirements();
    function.body = Some(vec![Statement::Return(Some(made))]);
    function
}

/// What `method` gives of the value `holder` holds, by `witness`, the impl of `Error` its impl
/// stands on.
pub(super) fn error_implementation(
    method: ErrorMethod,
    holder: Holder,
    witness: SwiftType,
) -> SwiftFunction {
    let called_on = receiver(holder, Receiver::Shared, witness_value(&witness))
        .unwrap_or(Expression::SelfValue.member(VALUE_FIELD));
    let mut function = error_requirement(method);
    function.body = Some(vec![Statement::Return(Some(
        Expression::TypeName(witness)
            .member(method.method())
            .call(vec![called_on])
            .tried(),
    ))]);
    function
}

pub(super) fn iterator_requirement(name: &str, item: &str) -> SwiftFunction {
    SwiftFunction {
        name: name.to_owned(),
        is_static: false,
        generics: Vec::new(),
        params: Vec::new(),
        throws: None,
        output: Runtime::Iter.ty(vec![SwiftType::named(item, &[])]),
        requirements: Vec::new(),
        body: None,
    }
}

/// Which iterator of the value an object holds a member makes.
#[derive(Clone, Copy)]
pub(super) enum ObjectIterator {
    /// The value behind a `&mut`, which hands it what Rust's `&mut` impl hands it.
    Borrowed,
    /// The value itself, borrowed in place, whose own methods are reached where they are called.
    Held,
    /// The value, taken by value and dropped once it ends.
    Owning,
}

impl ObjectIterator {
    pub(super) const ALL: [ObjectIterator; 3] = [
        ObjectIterator::Borrowed,
        ObjectIterator::Held,
        ObjectIterator::Owning,
    ];

    /// The member that makes it.
    pub(super) const fn member(self) -> &'static str {
        match self {
            ObjectIterator::Borrowed => "borrowedIterator",
            ObjectIterator::Held => "heldIterator",
            ObjectIterator::Owning => "owningIterator",
        }
    }
}

/// Which iterator traits the value of an object of a trait with an iterator supertrait is stepped
/// by: the impls of them its impl stands on.
pub(super) enum IteratorClass {
    Plain(SwiftType),
    Back(SwiftType),
    Exact(SwiftType),
    BackExact(SwiftType, SwiftType),
}

impl IteratorClass {
    /// The impl of `Iterator`.
    fn iterator(&self) -> SwiftType {
        match self {
            IteratorClass::Plain(witness) => witness.clone(),
            IteratorClass::Back(witness)
            | IteratorClass::Exact(witness)
            | IteratorClass::BackExact(witness, _) => witness.clone().member("Bound0", Vec::new()),
        }
    }

    /// The runtime's iterator of the value in its place, or owned, stepped by those impls.
    fn runtime(&self, owning: bool) -> SwiftType {
        let (runtime, witnesses) = match self {
            IteratorClass::Plain(witness) => (
                if owning {
                    Runtime::SteppedOwning
                } else {
                    Runtime::Borrowed
                },
                vec![witness.clone()],
            ),
            IteratorClass::Back(witness) => (
                if owning {
                    Runtime::SteppedBack
                } else {
                    Runtime::BorrowedBack
                },
                vec![witness.clone()],
            ),
            IteratorClass::Exact(witness) => (
                if owning {
                    Runtime::SteppedExact
                } else {
                    Runtime::BorrowedExact
                },
                vec![witness.clone()],
            ),
            IteratorClass::BackExact(back, exact) => (
                if owning {
                    Runtime::SteppedBackExact
                } else {
                    Runtime::BorrowedBackExact
                },
                vec![back.clone(), exact.clone()],
            ),
        };
        runtime.ty(witnesses)
    }
}

pub(super) fn iterator_implementation(
    made_iterator: ObjectIterator,
    holder: Holder,
    class: &IteratorClass,
    item: &str,
) -> SwiftFunction {
    let witness = class.iterator();
    let value = Expression::SelfValue.member(VALUE_FIELD);
    // A borrow that is the value itself reaches its own methods where they are called.
    let borrowed = |place: Expression| {
        let witnessed = Expression::TypeName(class.runtime(false));
        match made_iterator {
            ObjectIterator::Held => witnessed.call_with(vec![
                Argument::unlabelled(place),
                Argument {
                    label: Some("reachesOwn".to_owned()),
                    value: Expression::Literal(crate::swift::Literal::Bool(true)),
                },
            ]),
            ObjectIterator::Borrowed | ObjectIterator::Owning => witnessed.call(vec![place]),
        }
    };
    let owning = matches!(made_iterator, ObjectIterator::Owning);
    let made = match (holder, owning) {
        (Holder::Boxed, true) => {
            let dropped = "dropped".to_owned();
            let drop = Expression::Closure {
                params: vec![(dropped.clone(), witness.clone().member(VALUE, Vec::new()))],
                throws: Some(panics()),
                output: SwiftType::unit(),
                body: vec![Statement::Expression(
                    Expression::TypeName(witness.clone())
                        .member("_dropValue")
                        .call(vec![Expression::name(&dropped)])
                        .tried(),
                )],
            };
            Some(
                Expression::TypeName(class.runtime(true))
                    .call(vec![value.member(VALUE_FIELD), drop]),
            )
        }
        (Holder::Boxed, false) => Some(borrowed(mutable_box_reference(witness_value(&witness)))),
        (Holder::Placed, false) => Some(borrowed(value)),
        (Holder::Placed | Holder::Lent, true) | (Holder::Lent, false) => None,
    };
    // Through its vtable a trait object reaches only the methods that do not need `Self: Sized`.
    let made =
        made.map(|made| Expression::TypeName(Runtime::ObjectSafe.ty(Vec::new())).call(vec![made]));
    let body = made.map_or_else(
        || {
            vec![Statement::Expression(
                Expression::path("Swift", &["fatalError"]).call(vec![Expression::Literal(
                    crate::swift::Literal::String(
                        "an iterator object used through a pointer that cannot provide its receiver"
                            .to_owned(),
                    ),
                )]),
            )]
        },
        |made| vec![Statement::Return(Some(made))],
    );
    let mut function = iterator_requirement(made_iterator.member(), item);
    function.body = Some(body);
    function
}
