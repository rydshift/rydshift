//! The runs of a shared slice whose address the crate reads, as `windows`, `chunks` and `split` give
//! them: each the window of where it lies in the slice.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::places::Keeping;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::slice::SliceFunction;
use rydshift_ir::std_item::slice_runs::{RunsShape, SliceRunsFunction};
use rydshift_ir::types::Type;

use super::super::super::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement};

/// Whether `item` gives an iterator of runs of a shared slice. The exact ones keep what they leave
/// over, which is read of them.
fn gives_runs(item: StdItem) -> bool {
    if let StdItem::SliceRuns(function) = item {
        matches!(function.shape(), RunsShape::Sized | RunsShape::Predicate)
            && function != SliceRunsFunction::RchunksExact
    } else {
        matches!(
            item,
            StdItem::Slice(SliceFunction::Windows | SliceFunction::Chunks)
        )
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// The call `expression` of `item` where it gives runs of a slice whose address the crate
    /// reads, each placed. `None` for any other.
    pub(crate) fn placed_runs(
        &mut self,
        item: StdItem,
        call: &'ir Call,
        arguments: &'ir [Expression],
        expression: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let receiver = arguments.first()?;
        let Type::Reference {
            mutable: false,
            pointee,
        } = &receiver.ty
        else {
            return None;
        };
        if !gives_runs(item) || !self.module.addressed_slice(pointee) {
            return None;
        }
        Some(self.placing_runs(item, call, (receiver, arguments), expression, out))
    }

    fn placing_runs(
        &mut self,
        item: StdItem,
        call: &'ir Call,
        (receiver, arguments): (&'ir Expression, &'ir [Expression]),
        expression: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        // A run of a slice handed as its value has no place, which reading its address reports.
        let row = self.unread_in(std::slice::from_ref(receiver), |lowering| {
            lowering.addressed(receiver, Keeping::Elsewhere, out)
        })?;
        let row = self.spill(row, out);
        let before = self.standing.len();
        self.stand(receiver, row.clone(), row.clone().member("shared"));
        let fed = self.fed_closures(arguments);
        let made = self.std_call(item, call, arguments, expression, out);
        self.std_closures.truncate(fed);
        self.standing.truncate(before);
        let made = self.caller_handed(made?, call, expression.span)?;
        Some(row.member("placing").call(vec![made]))
    }
}
