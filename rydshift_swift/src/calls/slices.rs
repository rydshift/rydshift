//! The methods of slices, called on a view of what the slice borrows.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::slice::SliceFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::sorts::Sorting;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn slice_call(
        &mut self,
        function: SliceFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(Type::Slice(element)) = arguments
            .first()
            .map(|receiver| receiver.ty.peel_references())
        else {
            return self.module.unsupported(
                Some(span),
                &format!("the standard library's `slice::{function:?}` of this type"),
            );
        };
        let slices = || -> Option<SwiftExpression> {
            Some(SwiftExpression::TypeName(
                Runtime::Slices.ty(vec![self.ty(element, span)?]),
            ))
        };
        match function {
            SliceFunction::Len => {
                let slice = self.one(arguments, span, out)?;
                Some(
                    SwiftExpression::TypeName(SwiftType::named("Swift", &["UInt"]))
                        .call(vec![slice.member("count")]),
                )
            }
            SliceFunction::Last => Some(self.one(arguments, span, out)?.member("last")),
            SliceFunction::Get
                if arguments
                    .get(1)
                    .is_some_and(|index| matches!(index.ty, Type::Int(_))) =>
            {
                let slices = slices()?;
                let values = self.operands(arguments.iter(), out)?;
                Some(slices.member("get").call(values))
            }
            SliceFunction::Contains => {
                let Some(proof) = call.proofs.first() else {
                    self.module.error(
                        span,
                        "rydshift: `contains` without the `PartialEq` it compares by",
                    );
                    return None;
                };
                let slices = slices()?;
                let witness = self.module.witness_type(proof, span)?;
                let mut values = self.operands(arguments.iter(), out)?;
                values.push(SwiftExpression::Metatype(witness));
                Some(slices.member("contains").call(values).tried())
            }
            SliceFunction::Sort => self.slice_sort(Sorting::Sort, call, arguments, span, out),
            SliceFunction::SortBy => self.slice_sort(Sorting::SortBy, call, arguments, span, out),
            SliceFunction::SortByKey => {
                self.slice_sort(Sorting::SortByKey, call, arguments, span, out)
            }
            SliceFunction::SortUnstable => {
                self.slice_sort(Sorting::SortUnstable, call, arguments, span, out)
            }
            SliceFunction::SortUnstableBy => {
                self.slice_sort(Sorting::SortUnstableBy, call, arguments, span, out)
            }
            SliceFunction::SortUnstableByKey => {
                self.slice_sort(Sorting::SortUnstableByKey, call, arguments, span, out)
            }
            SliceFunction::Join => self.slice_join(call, arguments, element, span, out),
            SliceFunction::Get
            | SliceFunction::SplitAtMut
            | SliceFunction::SplitAt
            | SliceFunction::IterMut
            | SliceFunction::BinarySearchBy
            | SliceFunction::RotateLeft
            | SliceFunction::BinarySearch
            | SliceFunction::Windows
            | SliceFunction::Chunks
            | SliceFunction::Concat
            | SliceFunction::Reverse
            | SliceFunction::Swap
            | SliceFunction::FirstMut
            | SliceFunction::LastMut
            | SliceFunction::GetMut
            | SliceFunction::Fill
            | SliceFunction::Repeat
            | SliceFunction::CloneFromSlice
            | SliceFunction::StartsWith
            | SliceFunction::EndsWith
            | SliceFunction::BinarySearchByKey
            | SliceFunction::SplitFirstMut
            | SliceFunction::SplitLastMut
            | SliceFunction::SortByCachedKey
            | SliceFunction::SelectNthUnstable
            | SliceFunction::SelectNthUnstableBy
            | SliceFunction::SelectNthUnstableByKey
            | SliceFunction::IsSorted
            | SliceFunction::IsSortedBy
            | SliceFunction::IsSortedByKey => self.module.unsupported(
                Some(span),
                &format!("the standard library's `slice::{function:?}`"),
            ),
        }
    }
}
