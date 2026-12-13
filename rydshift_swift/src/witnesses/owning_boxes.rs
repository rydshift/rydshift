//! The views of a box of a callable, which Swift holds as the runtime's `Owning` of it: what it
//! holds is the `Owning` again where Swift holds that callable as one, and otherwise the function
//! the `Owning` calls. Swift cannot name a function of a parameter pack as a witness's type, so
//! the module declares the witness of each such function type it views.

use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::runtime_type;
use crate::SwiftCodegen;
use crate::paths;
use crate::runtime::thrown::{panic_type, panics};
use crate::runtime::{LendingName, Runtime};
use crate::swift::{
    Argument, Declaration, Expression, Function as SwiftFunction, Param, Statement,
    Type as SwiftType,
};

/// How a view of a box reaches what it holds.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Reach {
    /// `Deref`, `AsRef` and `Borrow`: what the box holds, read.
    Shared,
    /// `DerefMut`, `AsMut` and `BorrowMut`: the place of what the box holds.
    Lent,
}

/// The name of the module's witness that views the function an `Owning` calls, the `index`th
/// it declares, as `reach` reaches it.
fn called_view_name(index: usize, reach: Reach) -> String {
    match reach {
        Reach::Shared => format!("OwningCalled{index}"),
        Reach::Lent => format!("OwningCalledMut{index}"),
    }
}

/// A static member of a witness, `name`, that takes `value`, of `taken`, and gives `body`'s.
fn member(name: &str, taken: SwiftType, output: SwiftType, body: Vec<Statement>) -> Declaration {
    Declaration::Function(SwiftFunction {
        name: name.to_owned(),
        is_static: true,
        generics: Vec::new(),
        params: vec![Param {
            escaping: true,
            label: None,
            name: "value".to_owned(),
            ty: taken,
            inout: false,
        }],
        throws: Some(panics()),
        output,
        requirements: Vec::new(),
        body: Some(body),
    })
}

impl SwiftCodegen<'_> {
    /// The witness of a view of `held` that reaches what it holds as `reach` does, where `held` is
    /// a box of a callable that Swift holds as its `Owning`; `None` for any other type.
    pub(super) fn owning_box_view(
        &self,
        held: &Type,
        reach: Reach,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        let Type::Std(StdType::Box, arguments) = held else {
            return None;
        };
        let contents = arguments.first()?;
        self.is_owning(held)
            .then(|| self.owning_box_witness(held, contents, reach, span))
    }

    /// The witness of a view of `held`, a box of the callable `contents` held as its `Owning`.
    fn owning_box_witness(
        &self,
        held: &Type,
        contents: &Type,
        reach: Reach,
        span: SpanId,
    ) -> Option<SwiftType> {
        let boxed = self.swift_type(held, Some(span))?;
        // What the box holds is the same `Owning` where Swift holds that callable as one.
        if self.swift_type(contents, Some(span))? == boxed {
            let runtime = match reach {
                Reach::Shared => Runtime::Itself,
                Reach::Lent => Runtime::Lending(LendingName::Held),
            };
            return Some(runtime_type(runtime, vec![boxed]));
        }
        let index = self.called_view(&boxed, span)?;
        let mut path = paths::namespace(self.module);
        path.push(called_view_name(index, reach));
        Some(SwiftType::Named {
            path,
            arguments: Vec::new(),
        })
    }

    /// The index of the witnesses that view the function `owning`, an `Owning`, calls, declared
    /// the first time it is viewed.
    fn called_view(&self, owning: &SwiftType, span: SpanId) -> Option<usize> {
        if let Some(index) = self
            .called_views
            .borrow()
            .iter()
            .position(|(viewed, _)| viewed == owning)
        {
            return Some(index);
        }
        let SwiftType::Named { arguments, .. } = owning else {
            self.error(
                span,
                "rydshift: a box of a callable held as other than an `Owning`",
            );
            return None;
        };
        let Some((output, params)) = arguments.split_last() else {
            self.error(span, "rydshift: an `Owning` without what it gives");
            return None;
        };
        let function = SwiftType::Function {
            params: params.to_vec(),
            throws: Some(Box::new(panic_type())),
            output: Box::new(output.clone()),
        };
        let index = self.called_views.borrow().len();
        let mut shared = paths::namespace(self.module);
        shared.push(called_view_name(index, Reach::Shared));
        let shared = SwiftType::Named {
            path: shared,
            arguments: Vec::new(),
        };
        let declarations = vec![
            shared_view(index, owning, &function),
            lent_view(index, owning, &function, shared),
        ];
        self.called_views
            .borrow_mut()
            .push((owning.clone(), declarations));
        Some(index)
    }

    /// The witnesses of the views of functions `Owning`s call, which the module declares.
    pub(crate) fn called_view_declarations(&self) -> Vec<Declaration> {
        self.called_views
            .take()
            .into_iter()
            .flat_map(|(_, declarations)| declarations)
            .collect()
    }
}

/// `Deref`, `AsRef` and `Borrow` of a box of a callable held as `owning`: its `function`.
fn shared_view(index: usize, owning: &SwiftType, function: &SwiftType) -> Declaration {
    let read = || {
        vec![Statement::Return(Some(
            Expression::name("value").member("function"),
        ))]
    };
    Declaration::Witness {
        name: called_view_name(index, Reach::Shared),
        generics: Vec::new(),
        conforms: vec![
            Runtime::AsRefWitness.ty(Vec::new()),
            Runtime::BorrowWitness.ty(Vec::new()),
            Runtime::DerefWitness.ty(Vec::new()),
        ],
        requirements: Vec::new(),
        members: vec![
            Declaration::TypeAlias {
                name: "Value".to_owned(),
                ty: owning.clone(),
            },
            Declaration::TypeAlias {
                name: "Target".to_owned(),
                ty: function.clone(),
            },
            Declaration::TypeAlias {
                name: "Borrowed".to_owned(),
                ty: function.clone(),
            },
            member("asRef", owning.clone(), function.clone(), read()),
            member("borrow", owning.clone(), function.clone(), read()),
            member("deref", owning.clone(), function.clone(), read()),
        ],
    }
}

/// `DerefMut`, `AsMut` and `BorrowMut` of a box of a callable held as `owning`: the place of its
/// `function`, which a write through gives the box a new function to call.
fn lent_view(
    index: usize,
    owning: &SwiftType,
    function: &SwiftType,
    shared: SwiftType,
) -> Declaration {
    let lent = Runtime::MutRef.ty(vec![function.clone()]);
    let taken = Runtime::MutRef.ty(vec![owning.clone()]);
    let place = || {
        let reached = Expression::name("value").member("value");
        vec![Statement::Return(Some(Runtime::MutRef.value().call_with(
            vec![
                Argument {
                    label: Some("get".to_owned()),
                    value: Expression::Closure {
                        params: Vec::new(),
                        throws: None,
                        output: function.clone(),
                        body: vec![Statement::Return(Some(reached.clone().member("function")))],
                    },
                },
                Argument {
                    label: Some("set".to_owned()),
                    value: Expression::Closure {
                        params: vec![("written".to_owned(), function.clone())],
                        throws: None,
                        output: SwiftType::unit(),
                        body: vec![Statement::Assign {
                            target: reached.member("function"),
                            value: Expression::name("written"),
                        }],
                    },
                },
            ],
        )))]
    };
    Declaration::Witness {
        name: called_view_name(index, Reach::Lent),
        generics: Vec::new(),
        conforms: vec![
            Runtime::AsMutWitness.ty(Vec::new()),
            Runtime::BorrowMutWitness.ty(Vec::new()),
            Runtime::DerefMutWitness.ty(Vec::new()),
        ],
        requirements: Vec::new(),
        members: vec![
            Declaration::TypeAlias {
                name: "Value".to_owned(),
                ty: owning.clone(),
            },
            Declaration::TypeAlias {
                name: "Lent".to_owned(),
                ty: lent.clone(),
            },
            Declaration::TypeAlias {
                name: "Bound0".to_owned(),
                ty: shared,
            },
            member("asMut", taken.clone(), lent.clone(), place()),
            member("borrowMut", taken.clone(), lent.clone(), place()),
            member("derefMut", taken, lent, place()),
        ],
    }
}
