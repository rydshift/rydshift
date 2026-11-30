//! A `let` of a value of a type only the platform knows, whose temporaries end with it: Swift names
//! the type only where it is given, so the value is given by a closure that is called at once, in
//! which what unwinds the temporaries is.

use crate::body::Lowering;
use crate::runtime::thrown::panics;
use crate::swift::{Expression, Statement, Type as SwiftType};

use super::TemporaryScopeFrame;

impl Lowering<'_, '_> {
    /// `body`, which ends in the `let` or `var` of `given`, of `ty`, as `name`, in what runs `ended`
    /// as a panic unwinds it, after the declarations of what `frame` holds.
    pub(in crate::body) fn opaque_let(
        &mut self,
        (name, ty, given): (String, SwiftType, Expression),
        frame: &TemporaryScopeFrame,
        ended: &[Vec<Statement>],
        mut body: Vec<Statement>,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let declared = body.pop();
        body.push(Statement::Return(Some(given)));
        let mut guarded = Vec::new();
        self.guarded_by(frame, ended, body, &mut guarded)?;
        let run = guarded.pop()?;
        out.extend(guarded);
        let value = Some(
            Expression::Closure {
                params: Vec::new(),
                throws: Some(panics()),
                output: ty.clone(),
                body: vec![run],
            }
            .contextual()
            .call(Vec::new())
            .tried(),
        );
        let ty = Some(ty);
        out.push(match declared {
            Some(Statement::Var { .. }) => Statement::Var { name, ty, value },
            Some(_) | None => Statement::Let { name, ty, value },
        });
        Some(())
    }
}
