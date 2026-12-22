//! What a closure or an async block borrows of the parts of locals, read into constants of its
//! own where it is made.

use rydshift_ir::expression::{Capture, ExpressionKind};
use rydshift_ir::places::Keeping;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::Lowering;
use super::super::references::without_copy;
use super::Taken;
use crate::swift::Statement;

impl<'ir> Lowering<'ir, '_> {
    /// Reads each part of a local the closure or async block borrows of `lent` into a constant
    /// of its own where it is made, which its body reads through the part's local.
    pub(in crate::body) fn lend(
        &mut self,
        lent: &'ir [Capture],
        span: SpanId,
        out: &mut Vec<Statement>,
        taken: &mut Taken<'ir>,
    ) -> Option<()> {
        for capture in lent {
            let wanted = self
                .body
                .local(capture.local)
                .map_or_else(|| "lent".to_owned(), |declared| declared.name.clone());
            // A slice borrowed through a reference that keeps where its elements lie is that
            // reference's `MutSlice`, which the body reads the slice of.
            if let ExpressionKind::Deref(referent) = &without_copy(&capture.value).kind
                && matches!(capture.value.ty, Type::Slice(_))
                && self.module.addressed_slice(&capture.value.ty)
                && self.holds_addressed(referent)
            {
                let row = self.addressed(referent, Keeping::Elsewhere, out)?;
                let ty = self.module.addressed_type(&capture.value.ty, span)?;
                let name = self.fresh(&wanted);
                out.push(Statement::Let {
                    name: name.clone(),
                    ty: Some(ty.clone()),
                    value: Some(row),
                });
                self.lent_rows.insert(name.clone());
                taken.lent.push((capture.local, name, ty));
                continue;
            }
            let value = self.value(&capture.value, out)?;
            let ty = self.ty(&capture.value.ty, span)?;
            let name = self.fresh(&wanted);
            out.push(Statement::Let {
                name: name.clone(),
                ty: Some(ty.clone()),
                value: Some(value),
            });
            self.place_lent(capture.local, &capture.value, out);
            taken.lent.push((capture.local, name, ty));
        }
        Some(())
    }
}
