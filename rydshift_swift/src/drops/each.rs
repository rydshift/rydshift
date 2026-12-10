//! Sequential drop chaining (`drop_each`) with unwinding guards.

use crate::runtime::Runtime;
use crate::runtime::thrown::{panic_type, panics};
use crate::swift::throws::may_throw;
use crate::swift::{Catch, Expression, Statement, Type as SwiftType};

/// Runs each of `drops` in order, and once one panics, the rest as the panic unwinds: each but the
/// last in a `do` whose `catch` runs those after it through the runtime's `unwinding`.
pub(crate) fn drop_each(drops: Vec<Vec<Statement>>) -> Vec<Statement> {
    let drops: Vec<Vec<Statement>> = drops.into_iter().filter(|drop| !drop.is_empty()).collect();
    let mut statements = Vec::new();
    let mut remaining = drops.as_slice();
    while let Some((drop, after)) = remaining.split_first() {
        remaining = after;
        let rest: Vec<Statement> = after.iter().flatten().cloned().collect();
        if rest.is_empty() || !may_throw(drop) {
            statements.extend(drop.iter().cloned());
            continue;
        }
        statements.push(Statement::Do {
            label: None,
            body: drop.clone(),
            catch: Some(Catch {
                name: "dropping".to_owned(),
                thrown: panic_type(),
                body: vec![
                    Statement::Expression(Runtime::Panics.value().member("unwinding").call(vec![
                        Expression::name("dropping"),
                        Expression::Closure {
                            params: Vec::new(),
                            throws: Some(panics()),
                            output: SwiftType::unit(),
                            body: rest,
                        },
                    ])),
                    Statement::Throw(Expression::name("dropping")),
                ],
            }),
        });
    }
    statements
}
