//! `waker_fn`: a waker that calls a closure, which the runtime's `Waker` takes as a function of no
//! arguments, and the glue that drops what the closure holds with the last of its wakers.

use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::runtime::thrown::{panic_type, panics};
use crate::swift::{Argument, Expression as SwiftExpression, Statement, Type as SwiftType};

impl Lowering<'_, '_> {
    /// What the runtime's `Waker` is made with of `wakeup`, the closure of type `held`: what it
    /// calls, and what drops the closure. An `Owning`, or a function that takes the locations a
    /// call reports, is called from a function of no arguments, handed the library's location,
    /// and dropped by what that function was made of.
    pub(super) fn waker_calling(
        &mut self,
        wakeup: SwiftExpression,
        held: Option<&Type>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Vec<Argument>> {
        let labelled = |label: &str, value: SwiftExpression| Argument {
            label: Some(label.to_owned()),
            value,
        };
        let Some(held) = held else {
            return Some(vec![labelled("calling", wakeup)]);
        };
        let owning = self.module.is_owning(held);
        let located = self.module.takes_locations(held);
        if !owning && !located {
            let mut arguments = vec![labelled("calling", wakeup)];
            arguments.extend(
                self.glue_drop(held, span)?
                    .map(|dropping| labelled("dropping", dropping)),
            );
            return Some(arguments);
        }
        let target = if self.settled(&wakeup) {
            wakeup
        } else {
            self.spill(wakeup, out)
        };
        let library = || Runtime::Location.value().member("libraryCall");
        let locations = if located {
            vec![library(), library()]
        } else {
            Vec::new()
        };
        let called = if owning {
            target.clone().member("call").call(locations)
        } else {
            target.clone().call(locations)
        };
        let calling = SwiftExpression::Closure {
            params: Vec::new(),
            throws: Some(panics()),
            output: SwiftType::unit(),
            body: vec![Statement::Expression(called.tried())],
        };
        let mut arguments = vec![labelled("calling", calling)];
        if let Some(glue) = self.glue_drop(held, span)? {
            let dropped = self.fresh("dropped");
            arguments.push(labelled(
                "dropping",
                SwiftExpression::Closure {
                    params: vec![(
                        dropped,
                        SwiftType::Function {
                            params: Vec::new(),
                            throws: Some(Box::new(panic_type())),
                            output: Box::new(SwiftType::unit()),
                        },
                    )],
                    throws: Some(panics()),
                    output: SwiftType::unit(),
                    body: vec![Statement::Expression(glue.call(vec![target]).tried())],
                },
            ));
        }
        Some(arguments)
    }
}
