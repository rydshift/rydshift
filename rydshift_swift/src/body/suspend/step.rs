//! An async body's machine's own methods: `step`, which runs the method of the state the machine
//! is in for each poll, and `drop_owned`, which drops what the body owns.

use crate::runtime::Runtime;
use crate::runtime::cancellation::cancels;
use crate::runtime::thrown::{panic_type, panics};
use crate::swift::{
    Catch, Expression as SwiftExpression, Function, Literal, Param, Statement, Thrown,
    Type as SwiftType,
};

/// Where an async body's steps run.
#[derive(Clone, Copy)]
pub(super) enum Runs {
    AnyThread,
    /// On the main actor, as the function the body is of does.
    MainActor,
}

/// The names `step` binds and reads, each the lowering's own, so none is a name of the body's.
pub(super) struct StepNames {
    /// How many states the machine has: one per method its body is split into.
    pub(super) states: usize,
    pub(super) state: String,
    /// The machine's field of the resumption.
    pub(super) resumed: String,
    /// `step`'s parameter: the resumption of this poll.
    pub(super) resumption: String,
    pub(super) ended: String,
    pub(super) panic: String,
    pub(super) value: String,
    /// The machine as `OnMainActor` hands it to a body of the main actor's, and its class.
    pub(super) machine: String,
    pub(super) class: String,
}

/// The machine's `step`: the resumption of the poll saved for the body, the method of the state
/// the machine is in run, and what it ends as made the poll's result. A step that panics drops
/// what the machine owns and goes on unwinding.
pub(super) fn machine_step(
    names: &StepNames,
    output: SwiftType,
    ended_type: SwiftType,
    runs: Runs,
) -> Function {
    // A body of the main actor's reaches the machine through what `OnMainActor` hands it.
    let receiver = match runs {
        Runs::AnyThread => SwiftExpression::SelfValue,
        Runs::MainActor => SwiftExpression::name(&names.machine),
    };
    let mut cases = Vec::new();
    for state in 0..names.states {
        cases.push((
            Literal::Integer {
                magnitude: u128::try_from(state).unwrap_or(u128::MAX),
                negative: false,
            },
            vec![Statement::Assign {
                target: SwiftExpression::name(&names.ended),
                value: receiver
                    .clone()
                    .member(&format!("resume_{state}"))
                    .call(Vec::new())
                    .tried_as(Thrown::Cancellation),
            }],
        ));
    }
    let impossible =
        SwiftExpression::path("Swift", &["fatalError"]).call(vec![SwiftExpression::Literal(
            Literal::String("an async machine resumed from an unknown state".to_owned()),
        )]);
    let ran = Statement::Do {
        label: None,
        body: vec![Statement::Switch {
            value: receiver.clone().member(&names.state),
            cases,
            default: vec![Statement::Expression(impossible.clone())],
        }],
        catch: Some(Catch {
            name: names.panic.clone(),
            thrown: panic_type(),
            body: vec![Statement::Throw(
                Runtime::Panics.value().member("unwound").call(vec![
                    SwiftExpression::name(&names.panic),
                    SwiftExpression::Closure {
                        params: Vec::new(),
                        throws: Some(panics()),
                        output: SwiftType::unit(),
                        body: vec![Statement::Expression(
                            receiver
                                .clone()
                                .member("drop_owned")
                                .call(Vec::new())
                                .tried(),
                        )],
                    },
                ]),
            )],
        }),
    };
    let poll = Runtime::Poll.ty(vec![output]);
    let ended = || SwiftExpression::Forced(Box::new(SwiftExpression::name(&names.ended)));
    let mut body = vec![
        Statement::Assign {
            target: receiver.clone().member(&names.resumed),
            value: SwiftExpression::name(&names.resumption),
        },
        Statement::Var {
            name: names.ended.clone(),
            ty: Some(SwiftType::Named {
                path: vec!["Swift".to_owned(), "Optional".to_owned()],
                arguments: vec![ended_type],
            }),
            value: Some(SwiftExpression::Literal(Literal::Nil)),
        },
        ran,
        Statement::IfCase {
            case: "ready".to_owned(),
            bindings: vec![Some(names.value.clone())],
            value: ended(),
            then: vec![
                Statement::Expression(
                    receiver
                        .clone()
                        .member("drop_owned")
                        .call(Vec::new())
                        .tried(),
                ),
                Statement::Return(Some(
                    SwiftExpression::TypeName(poll.clone())
                        .member("ready")
                        .call(vec![SwiftExpression::name(&names.value)]),
                )),
            ],
        },
        Statement::IfCase {
            case: "pending".to_owned(),
            bindings: Vec::new(),
            value: ended(),
            then: vec![Statement::Return(Some(
                SwiftExpression::TypeName(poll.clone()).member("pending"),
            ))],
        },
        Statement::Expression(impossible),
    ];
    if let Runs::MainActor = runs {
        body = vec![Statement::Return(Some(
            Runtime::OnMainActor
                .value()
                .member("run")
                .call(vec![
                    SwiftExpression::SelfValue,
                    SwiftExpression::name(&names.resumption),
                    SwiftExpression::Closure {
                        params: vec![
                            (
                                names.machine.clone(),
                                SwiftType::Named {
                                    path: vec![names.class.clone()],
                                    arguments: Vec::new(),
                                },
                            ),
                            (names.resumption.clone(), Runtime::Resumption.ty(Vec::new())),
                        ],
                        throws: Some(cancels()),
                        output: poll.clone(),
                        body,
                    }
                    .contextual(),
                ])
                .tried_as(Thrown::Cancellation),
        ))];
    }
    Function {
        name: "step".to_owned(),
        is_static: false,
        generics: Vec::new(),
        params: vec![Param {
            escaping: true,
            label: None,
            name: names.resumption.clone(),
            ty: Runtime::Resumption.ty(Vec::new()),
            inout: false,
        }],
        throws: Some(cancels()),
        output: poll,
        requirements: Vec::new(),
        body: Some(body),
    }
}

pub(super) fn drop_machine(body: Vec<Statement>) -> Function {
    Function {
        name: "drop_owned".to_owned(),
        is_static: false,
        generics: Vec::new(),
        params: Vec::new(),
        throws: Some(panics()),
        output: SwiftType::unit(),
        requirements: Vec::new(),
        body: Some(body),
    }
}
