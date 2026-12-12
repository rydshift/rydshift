//! The locals an async block borrows whole of the code around it. Its steps are methods of a class
//! of its own, which reach no variable of that code: the block is made with each local it names,
//! a constant as its value and a variable as the runtime's `MutRef` of it.

use std::collections::BTreeSet;

use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::walk::visit_expression;

use crate::body::Lowering;
use crate::body::closures::Taken;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    /// Adds to `taken` each local of the code around an async block that `body` names and
    /// `taken` does not hold yet.
    pub(super) fn borrow_locals(
        &mut self,
        body: &'ir Expression,
        span: SpanId,
        out: &mut Vec<Statement>,
        taken: &mut Taken<'ir>,
    ) -> Option<()> {
        let mut named: BTreeSet<LocalId> = BTreeSet::new();
        visit_expression(body, &mut |expression| {
            if let ExpressionKind::Local(local) = &expression.kind {
                named.insert(*local);
            }
        });
        for (local, ..) in taken.copies.iter().chain(&taken.lent) {
            named.remove(local);
        }
        for local in named {
            // One only the block binds has no name yet.
            let (Some(held), Some(declared)) =
                (self.locals.get(&local).cloned(), self.body.local(local))
            else {
                continue;
            };
            let ty = self.ty(&declared.ty, span)?;
            let name = self.fresh(&declared.name);
            let placed = self.lent_locals.contains(&held);
            let (value, ty) = if placed {
                (SwiftExpression::Name(held), Runtime::MutRef.ty(vec![ty]))
            } else if self.variable(local) {
                let target = self.local_read(held);
                (
                    self.place_reference(target, &declared.ty, span)?,
                    Runtime::MutRef.ty(vec![ty]),
                )
            } else {
                (self.local_read(held), ty)
            };
            if placed || self.variable(local) {
                self.lent_locals.insert(name.clone());
            }
            out.push(Statement::Let {
                name: name.clone(),
                ty: Some(ty.clone()),
                value: Some(value),
            });
            taken.lent.push((local, name, ty));
        }
        Some(())
    }
}
