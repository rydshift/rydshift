//! What a call of a binding newer than the oldest version the build runs on gives, made where
//! Swift knows the platform has it, and the token that proves the platform does.

use rydshift_ir::expression::Expression;
use rydshift_ir::host::swift::{Availability, Since, SwiftCall};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::APPLE;
use super::call::Lowered;
use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

impl Lowering<'_, '_> {
    /// What `lowered` gives once made: where it is newer than the oldest version the build runs
    /// on, it is made where Swift knows the platform has it, which the binding's token proves.
    pub(super) fn given_where_available(
        &mut self,
        lowered: Lowered,
        call: &SwiftCall,
        expression: &Expression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let platform = self.module.context.program.platform;
        let Some(version) = self.module.newer(call.availability) else {
            return self.finished(lowered, &call.output, &expression.ty, span, out);
        };
        let mut then = Vec::new();
        // A call that gives `()` is run for what it does, and nothing carries its value out.
        let given = if expression.ty == Type::Unit {
            self.finished(lowered, &call.output, &expression.ty, span, &mut then)?;
            SwiftExpression::Tuple(Vec::new())
        } else {
            let swift_type = self.named_ty(&expression.ty, span)?;
            let name = self.fresh("available");
            out.push(Statement::Let {
                name: name.clone(),
                ty: Some(swift_type),
                value: None,
            });
            let value = self.finished(lowered, &call.output, &expression.ty, span, &mut then)?;
            then.push(Statement::Assign {
                target: SwiftExpression::name(&name),
                value,
            });
            SwiftExpression::Name(name)
        };
        out.push(Statement::IfAvailable {
            platform: platform.swift_name(),
            version: version.to_string(),
            then,
            otherwise: vec![Statement::Expression(
                SwiftExpression::TypeName(SwiftType::named(APPLE, &["Bridge"]))
                    .member("unavailable")
                    .call(Vec::new()),
            )],
        });
        Some(given)
    }

    /// The token proving what has `proved`, where the platform the program runs on has it.
    pub(super) fn detected(
        &mut self,
        proved: Availability,
        out: &mut Vec<Statement>,
    ) -> SwiftExpression {
        let token = SwiftType::named(APPLE, &["Available"]);
        let optional = SwiftType::Named {
            path: vec!["Swift".to_owned(), "Optional".to_owned()],
            arguments: vec![token.clone()],
        };
        let some = SwiftExpression::TypeName(optional.clone())
            .member("some")
            .call(vec![SwiftExpression::TypeName(token).call(Vec::new())]);
        let none = SwiftExpression::TypeName(optional.clone()).member("none");
        let platform = self.module.context.program.platform;
        if proved.on(platform) == Since::Never {
            return none;
        }
        let Some(version) = self.module.newer(proved) else {
            return some;
        };
        let name = self.fresh("detected");
        out.push(Statement::Let {
            name: name.clone(),
            ty: Some(optional),
            value: None,
        });
        out.push(Statement::IfAvailable {
            platform: platform.swift_name(),
            version: version.to_string(),
            then: vec![Statement::Assign {
                target: SwiftExpression::name(&name),
                value: some,
            }],
            otherwise: vec![Statement::Assign {
                target: SwiftExpression::name(&name),
                value: none,
            }],
        });
        SwiftExpression::Name(name)
    }
}
