//! Cleanup around the calls and explicit drops of discarded standard-library values.

use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::runtime::thrown::panic_type;
use crate::swift::{Catch, Expression as SwiftExpression, Statement};

impl Lowering<'_, '_> {
    /// The drop of what `of` holds, of `ty`, where it is its `case`.
    pub(in crate::calls) fn dropped_case(
        &mut self,
        case: &str,
        of: &SwiftExpression,
        ty: Option<&Type>,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        let Some(ty) = ty else {
            return Some(Vec::new());
        };
        let payload = self.fresh("payload");
        let then = self
            .module
            .drop_value(ty, SwiftExpression::name(&payload), span)?;
        if then.is_empty() {
            return Some(Vec::new());
        }
        Some(vec![Statement::IfCase {
            case: case.to_owned(),
            bindings: vec![Some(payload)],
            value: of.clone(),
            then,
        }])
    }

    /// `then` where `of` is its `case`, whatever that holds.
    pub(super) fn when_case(
        case: &str,
        of: &SwiftExpression,
        then: Vec<Statement>,
    ) -> Vec<Statement> {
        if then.is_empty() {
            return Vec::new();
        }
        vec![Statement::IfCase {
            case: case.to_owned(),
            bindings: Vec::new(),
            value: of.clone(),
            then,
        }]
    }

    /// `called`, held in a constant of `ty`; its panic runs `unwinding`.
    pub(super) fn called_holding(
        &mut self,
        called: SwiftExpression,
        ty: &Type,
        unwinding: Vec<Statement>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let given = self.fresh("given");
        out.push(Statement::Let {
            name: given.clone(),
            ty: Some(self.named_ty(ty, span)?),
            value: None,
        });
        let assigned = Statement::Assign {
            target: SwiftExpression::name(&given),
            value: called,
        };
        if unwinding.is_empty() {
            out.push(assigned);
        } else {
            let panic = self.fresh("panic");
            out.push(Statement::Do {
                label: None,
                body: vec![assigned],
                catch: Some(Catch {
                    name: panic.clone(),
                    thrown: panic_type(),
                    body: self.unwinding_catch(&panic, unwinding),
                }),
            });
        }
        Some(SwiftExpression::name(&given))
    }
}
