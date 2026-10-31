//! `if`s, whose condition's temporaries that name the `if`'s own scope live through `then`, and
//! are dropped before `otherwise` runs.

use rydshift_ir::expression::Expression;
use rydshift_ir::symbol::ScopeId;
use rydshift_ir::types::Type;

use super::patterns::contains_let;
use super::{Dest, Lowering};
use crate::drops::drop_each;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    /// `if condition { then } else { otherwise }`, whose condition's temporaries name `scope`.
    pub(crate) fn lower_if(
        &mut self,
        scope: Option<ScopeId>,
        condition: &'ir Expression,
        then: &'ir Expression,
        otherwise: Option<&'ir Expression>,
        dest: &Dest,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        if contains_let(condition) {
            return self.lower_if_let(scope, condition, then, otherwise, dest, out);
        }
        let span = condition.span;
        self.open_temporaries(scope);
        let mut body = Vec::new();
        let Some(tested) = self.value(condition, &mut body) else {
            let frame = self.close_temporaries(span)?;
            let ended = self.frame_drops(&frame)?;
            self.guarded_by(&frame, &ended, body, out)?;
            return None;
        };
        let mut then_statements = Vec::new();
        let then_flows = self.lower_into(then, dest, &mut then_statements);
        let then_drops = self.innermost_drops();
        let frame = self.close_temporaries(span)?;
        if then_flows.is_some() {
            then_statements.extend(drop_each(then_drops?));
        }
        let ended = self.frame_drops(&frame)?;
        let mut otherwise_statements = drop_each(ended.clone());
        let otherwise_flows = match otherwise {
            Some(otherwise) => self.lower_into(otherwise, dest, &mut otherwise_statements),
            None => self.deliver(
                SwiftExpression::Tuple(Vec::new()),
                &Type::Unit,
                dest,
                &mut otherwise_statements,
            ),
        };
        body.push(Statement::If {
            condition: tested,
            then: then_statements,
            otherwise: (!otherwise_statements.is_empty()).then_some(otherwise_statements),
        });
        self.guarded_by(&frame, &ended, body, out)?;
        then_flows.or(otherwise_flows)
    }
}
