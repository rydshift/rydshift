//! The methods of slices, called on a view of what the slice borrows.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::slice::{SliceFunction, generic_index};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type, Tys};

use self::queries::Compared;
use super::iterators::owning::Called;
use super::proof_of;
use super::sorts::Sorting;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::mutable_reference_is_object;

mod concat;
mod queries;

/// What a binary search compares each element by: its `Ord`, a closure's ordering of it, or the
/// `Ord` of a key a closure makes of it.
#[derive(Clone, Copy)]
enum Searched {
    Order,
    Closure,
    Key,
}

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn slice_call(
        &mut self,
        function: SliceFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(Type::Slice(element)) = arguments
            .first()
            .map(|receiver| receiver.ty.peel_references())
        else {
            self.module.error(
                span,
                "rydshift: a resolved slice method has no slice receiver",
            );
            return None;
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
            // An index of a type generic code is handed reaches what its `SliceIndex` does.
            SliceFunction::Get | SliceFunction::GetMut
                if let [slice, index] = arguments
                    && generic_index(&index.ty) =>
            {
                self.generic_got(
                    &call.proofs,
                    slice,
                    index,
                    function == SliceFunction::GetMut,
                    span,
                    out,
                )
            }
            SliceFunction::Get
                if arguments
                    .get(1)
                    .is_some_and(|index| matches!(index.ty, Type::Int(_))) =>
            {
                let slices = slices()?;
                let values = self.operands(arguments.iter(), out)?;
                Some(slices.member("get").call(values))
            }
            // The elements at a range, or none where indexing by it panics.
            SliceFunction::Get => {
                let [slice, range] = arguments else {
                    self.module
                        .error(span, "rydshift: `get` without the slice and the range");
                    return None;
                };
                self.slice_got(slice, range, span, out)
            }
            // A middle past the end panics.
            SliceFunction::SplitAt => {
                let slices = slices()?;
                let values = self.operands(arguments.iter(), out)?;
                Some(slices.member("splitAt").call(values).tried())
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
            SliceFunction::Sort => {
                self.slice_sort(Sorting::Sort, call, arguments, output, span, out)
            }
            SliceFunction::SortBy => {
                self.slice_sort(Sorting::SortBy, call, arguments, output, span, out)
            }
            SliceFunction::SortByKey => {
                self.slice_sort(Sorting::SortByKey, call, arguments, output, span, out)
            }
            SliceFunction::SortUnstable => {
                self.slice_sort(Sorting::SortUnstable, call, arguments, output, span, out)
            }
            SliceFunction::SortUnstableBy => {
                self.slice_sort(Sorting::SortUnstableBy, call, arguments, output, span, out)
            }
            SliceFunction::SortUnstableByKey => self.slice_sort(
                Sorting::SortUnstableByKey,
                call,
                arguments,
                output,
                span,
                out,
            ),
            SliceFunction::SortByCachedKey => {
                self.slice_sort(Sorting::SortByCachedKey, call, arguments, output, span, out)
            }
            SliceFunction::SelectNthUnstable => self.slice_sort(
                Sorting::SelectNthUnstable,
                call,
                arguments,
                output,
                span,
                out,
            ),
            SliceFunction::SelectNthUnstableBy => self.slice_sort(
                Sorting::SelectNthUnstableBy,
                call,
                arguments,
                output,
                span,
                out,
            ),
            SliceFunction::SelectNthUnstableByKey => self.slice_sort(
                Sorting::SelectNthUnstableByKey,
                call,
                arguments,
                output,
                span,
                out,
            ),
            SliceFunction::BinarySearch => {
                self.binary_search(Searched::Order, call, arguments, element, span, out)
            }
            SliceFunction::BinarySearchBy => {
                self.binary_search(Searched::Closure, call, arguments, element, span, out)
            }
            SliceFunction::PartitionPoint => {
                let slices = Runtime::Slices.ty(vec![self.ty(element, span)?]);
                let mut values = self.operands(arguments.iter(), out)?;
                let owned = self.owned_closures(
                    &mut values,
                    arguments,
                    None,
                    Called::ByReference,
                    span,
                    out,
                )?;
                let made = SwiftExpression::TypeName(slices)
                    .member("partitionPoint")
                    .call(values)
                    .tried();
                self.dropping_owned_after_made(made, owned, &Type::Int(IntType::Usize), span)
            }
            SliceFunction::BinarySearchByKey => {
                self.binary_search(Searched::Key, call, arguments, element, span, out)
            }
            SliceFunction::Join => self.slice_join(call, arguments, element, span, out),
            // What a mutable slice lends of an element is its place, or the element where it is
            // an object of the runtime's.
            SliceFunction::IterMut => {
                let slice = self.one(arguments, span, out)?;
                Some(
                    slice
                        .member(if mutable_reference_is_object(element) {
                            "iterObjects"
                        } else {
                            "iterMut"
                        })
                        .call(Vec::new()),
                )
            }
            // The place of the end element, or the element where it is an object of the
            // runtime's, and a mutable slice of the rest.
            SliceFunction::SplitFirstMut | SliceFunction::SplitLastMut => {
                let slice = self.one(arguments, span, out)?;
                let first = function == SliceFunction::SplitFirstMut;
                let method = match (first, mutable_reference_is_object(element)) {
                    (true, false) => "splitFirstMut",
                    (true, true) => "splitFirstObject",
                    (false, false) => "splitLastMut",
                    (false, true) => "splitLastObject",
                };
                Some(slice.member(method).call(Vec::new()))
            }
            SliceFunction::FirstMut | SliceFunction::LastMut => {
                let slice = self.one(arguments, span, out)?;
                let (end, place) = if matches!(function, SliceFunction::FirstMut) {
                    ("first", "firstMut")
                } else {
                    ("last", "lastMut")
                };
                Some(if mutable_reference_is_object(element) {
                    slice.member("shared").member(end)
                } else {
                    slice.member(place).call(Vec::new())
                })
            }
            SliceFunction::GetMut
                if arguments
                    .get(1)
                    .is_some_and(|index| matches!(index.ty, Type::Int(_))) =>
            {
                let objects = if mutable_reference_is_object(element) {
                    Some(slices()?)
                } else {
                    None
                };
                let mut values = self.operands(arguments.iter(), out)?.into_iter();
                let (Some(slice), Some(index)) = (values.next(), values.next()) else {
                    self.module.error(
                        span,
                        "rydshift: `get_mut` without the slice and the position",
                    );
                    return None;
                };
                Some(match objects {
                    Some(slices) => slices
                        .member("get")
                        .call(vec![slice.member("shared"), index]),
                    None => slice.member("getMut").call(vec![index]),
                })
            }
            SliceFunction::GetMut => {
                let [slice, range] = arguments else {
                    self.module
                        .error(span, "rydshift: `get_mut` without the slice and the range");
                    return None;
                };
                self.slice_got_mut(slice, range, span, out)
            }
            // A size of zero panics.
            SliceFunction::Windows | SliceFunction::Chunks => {
                let slices = slices()?;
                let values = self.operands(arguments.iter(), out)?;
                let method = if function == SliceFunction::Windows {
                    "windows"
                } else {
                    "chunks"
                };
                Some(slices.member(method).call(values).tried())
            }
            SliceFunction::Concat => self.slice_concat(call, arguments, element, span, out),
            SliceFunction::Reverse => self.slice_method(arguments, "reverse", span, out),
            SliceFunction::Swap => Some(self.slice_method(arguments, "swap", span, out)?.tried()),
            SliceFunction::SplitAtMut => Some(
                self.slice_method(arguments, "splitAtMut", span, out)?
                    .tried(),
            ),
            // A middle past the end fails Rust's assertion.
            SliceFunction::RotateLeft => Some(
                self.slice_method(arguments, "rotateLeft", span, out)?
                    .tried(),
            ),
            SliceFunction::StartsWith => {
                self.slice_compared(Compared::StartsWith, call, arguments, element, span, out)
            }
            SliceFunction::EndsWith => {
                self.slice_compared(Compared::EndsWith, call, arguments, element, span, out)
            }
            SliceFunction::IsSorted => {
                self.slice_compared(Compared::IsSorted, call, arguments, element, span, out)
            }
            SliceFunction::IsSortedBy => {
                let slices = slices()?;
                let values = self.operands(arguments.iter(), out)?;
                Some(slices.member("isSortedBy").call(values).tried())
            }
            SliceFunction::IsSortedByKey => self.slice_sorted_by_key(call, arguments, span, out),
            SliceFunction::Fill => self.slice_fill(call, arguments, element, span, out),
            SliceFunction::Repeat => self.slice_repeat(call, arguments, element, span, out),
            SliceFunction::CloneFromSlice => {
                let Some(proof) = proof_of(&call.proofs, StdTrait::Clone) else {
                    self.module.error(
                        span,
                        "rydshift: `clone_from_slice` without the `Clone` it clones by",
                    );
                    return None;
                };
                // The provided `clone_from` drops what each clone replaces; an element's own
                // does as it writes it.
                let by_default = self.module.clones_from_by_default(proof);
                let method = if by_default {
                    "cloneFromSliceCloned"
                } else {
                    "cloneFromSlice"
                };
                let mut values = self.operands(arguments.iter(), out)?;
                values.push(SwiftExpression::Metatype(
                    self.module.witness_type(proof, span)?,
                ));
                if by_default {
                    values.extend(self.glue_drop(element, span)?);
                }
                Some(values.remove(0).member(method).call(values).tried())
            }
        }
    }

    /// Rust's binary search of a slice of `element`s, by their `Ord`, a closure's ordering of
    /// each, or the `Ord` of a key a closure makes of each, which is dropped once compared.
    fn binary_search(
        &mut self,
        searched: Searched,
        call: &'ir Call,
        arguments: &'ir [Expression],
        element: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let method = match searched {
            Searched::Order => "binarySearch",
            Searched::Closure => "binarySearchBy",
            Searched::Key => "binarySearchByKey",
        };
        let witness = if let Searched::Closure = searched {
            None
        } else {
            let Some(proof) = proof_of(&call.proofs, StdTrait::Ord) else {
                self.module.error(
                    span,
                    "rydshift: a binary search without the `Ord` it compares by",
                );
                return None;
            };
            Some(SwiftExpression::Metatype(
                self.module.witness_type(proof, span)?,
            ))
        };
        let slices = Runtime::Slices.ty(vec![self.ty(element, span)?]);
        let mut values = self.operands(arguments.iter(), out)?;
        // A closure that owns a value is dropped once the search returns or panics.
        let owned =
            self.owned_closures(&mut values, arguments, None, Called::ByReference, span, out)?;
        values.extend(witness);
        if let Searched::Key = searched {
            let Some(proof) = proof_of(&call.proofs, StdTrait::Ord) else {
                self.module.error(
                    span,
                    "rydshift: a binary search without the `Ord` it compares by",
                );
                return None;
            };
            values.extend(self.glue_drop(&proof.trait_ref.self_ty, span)?);
        }
        let made = SwiftExpression::TypeName(slices)
            .member(method)
            .call(values)
            .tried();
        let index = Type::Int(IntType::Usize);
        let found = Type::Std(StdType::Result, Tys::new(vec![index.clone(), index]));
        self.dropping_owned_after_made(made, owned, &found, span)
    }

    /// The method `name` of the slice `arguments` begin with, handed the rest of them.
    fn slice_method(
        &mut self,
        arguments: &'ir [Expression],
        name: &str,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let mut values = self.operands(arguments.iter(), out)?.into_iter();
        let Some(slice) = values.next() else {
            self.module
                .error(span, "rydshift: a method of a slice without the slice");
            return None;
        };
        Some(slice.member(name).call(values.collect()))
    }
}
