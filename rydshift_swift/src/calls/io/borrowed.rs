//! A call of a method of `BorrowedBuf` or `BorrowedCursor`: the runtime's method of the buffer or
//! the cursor, read out of the `MutRef` a `&mut` of one is.

use rydshift_ir::call::{Call, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::borrowed_buf::BorrowedBufFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::library::called::{Called, Panics};
use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::lends_object;

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn borrowed_buf_call(
        &mut self,
        function: BorrowedBufFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let (member, panics) = match function {
            BorrowedBufFunction::Capacity | BorrowedBufFunction::CursorCapacity => {
                ("capacity", Panics::Never)
            }
            BorrowedBufFunction::Len => ("len", Panics::Never),
            BorrowedBufFunction::IsInit | BorrowedBufFunction::CursorIsInit => {
                ("isInit", Panics::Never)
            }
            BorrowedBufFunction::Filled | BorrowedBufFunction::IntoFilled => {
                ("filledPart", Panics::Never)
            }
            BorrowedBufFunction::FilledMut | BorrowedBufFunction::IntoFilledMut => {
                ("filledMut", Panics::Never)
            }
            BorrowedBufFunction::Unfilled => ("unfilled", Panics::Never),
            BorrowedBufFunction::Clear => ("clear", Panics::Never),
            BorrowedBufFunction::SetInit | BorrowedBufFunction::CursorSetInit => {
                ("setInit", Panics::Never)
            }
            BorrowedBufFunction::CursorReborrow => ("reborrow", Panics::Never),
            BorrowedBufFunction::CursorWritten => ("written", Panics::Never),
            BorrowedBufFunction::CursorAsMut => ("asMut", Panics::Never),
            BorrowedBufFunction::CursorAdvance => ("advance", Panics::Never),
            BorrowedBufFunction::CursorAdvanceChecked => ("advanceChecked", Panics::May),
            BorrowedBufFunction::CursorAppend => ("append", Panics::May),
            BorrowedBufFunction::CursorWithUnfilledBuf => ("withUnfilledBuf", Panics::May),
            // Each element not known to be initialized is made its `Default`, which the call's
            // bound hands.
            BorrowedBufFunction::CursorEnsureInit => {
                let Some(made) = call
                    .proofs
                    .iter()
                    .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Default))
                else {
                    self.module.error(
                        span,
                        "rydshift: a cursor's `ensure_init` without the `Default` of its elements",
                    );
                    return None;
                };
                let witness = self.module.witness_type(made, span)?;
                let mut values = self.operands(arguments.iter(), out)?;
                held_receiver(&mut values, arguments);
                values.push(SwiftExpression::Metatype(witness));
                return self.runtime_call_values(
                    Called::Method("ensureInit"),
                    Panics::May,
                    values,
                    span,
                );
            }
        };
        let mut values = self.operands(arguments.iter(), out)?;
        held_receiver(&mut values, arguments);
        self.runtime_call_values(Called::Method(member), panics, values, span)
    }
}

/// The buffer or the cursor a method is called on, of the `MutRef` a `&mut` of one is.
fn held_receiver(values: &mut [SwiftExpression], arguments: &[Expression]) {
    if let (Some(receiver), Some(argument)) = (values.first_mut(), arguments.first())
        && matches!(argument.ty, Type::Reference { mutable: true, .. })
        && !lends_object(&argument.ty)
    {
        *receiver = receiver.clone().member("value");
    }
}
