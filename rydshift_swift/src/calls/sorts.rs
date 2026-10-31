//! Rust's sorts: the runtime's ports, handed the elements a slice borrows in place and the layout
//! of what they sort, which decides how they compare.

use rydshift_ir::call::{Call, CallItem, StdTraitMethodName, TraitId, TraitMethodId};
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::changed_in_place;

/// A sort of a slice, by the runtime's method of its name.
#[derive(Clone, Copy)]
pub(super) enum Sorting {
    Sort,
    SortBy,
    SortByKey,
    SortUnstable,
    SortUnstableBy,
    SortUnstableByKey,
    SortByCachedKey,
    SelectNthUnstable,
    SelectNthUnstableBy,
    SelectNthUnstableByKey,
}

/// What a sort compares by: the elements' `PartialOrd`, a closure's ordering of two, or the
/// `PartialOrd` of a key a closure makes of each.
enum Compares {
    Order,
    Closure,
    Key,
}

impl Sorting {
    fn method(self) -> &'static str {
        match self {
            Sorting::Sort => "sort",
            Sorting::SortBy => "sortBy",
            Sorting::SortByKey => "sortByKey",
            Sorting::SortUnstable => "sortUnstable",
            Sorting::SortUnstableBy => "sortUnstableBy",
            Sorting::SortUnstableByKey => "sortUnstableByKey",
            Sorting::SortByCachedKey => "sortByCachedKey",
            Sorting::SelectNthUnstable => "selectNthUnstable",
            Sorting::SelectNthUnstableBy => "selectNthUnstableBy",
            Sorting::SelectNthUnstableByKey => "selectNthUnstableByKey",
        }
    }

    /// Whether it is a selection, handed the position it selects and giving parts of the slice.
    fn selects(self) -> bool {
        match self {
            Sorting::SelectNthUnstable
            | Sorting::SelectNthUnstableBy
            | Sorting::SelectNthUnstableByKey => true,
            Sorting::Sort
            | Sorting::SortBy
            | Sorting::SortByKey
            | Sorting::SortUnstable
            | Sorting::SortUnstableBy
            | Sorting::SortUnstableByKey
            | Sorting::SortByCachedKey => false,
        }
    }

    fn compares(self) -> Compares {
        match self {
            Sorting::Sort | Sorting::SortUnstable | Sorting::SelectNthUnstable => Compares::Order,
            Sorting::SortBy | Sorting::SortUnstableBy | Sorting::SelectNthUnstableBy => {
                Compares::Closure
            }
            Sorting::SortByKey
            | Sorting::SortUnstableByKey
            | Sorting::SortByCachedKey
            | Sorting::SelectNthUnstableByKey => Compares::Key,
        }
    }
}

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn slice_sort(
        &mut self,
        sorting: Sorting,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some((receiver, rest)) = arguments.split_first() else {
            self.module
                .error(span, "rydshift: a sort without the slice it sorts");
            return None;
        };
        let mut handed = vec![self.sorted_elements(receiver, sorting, out)?];
        let mut rest = rest.iter();
        if sorting.selects() {
            let Some(position) = rest.next() else {
                self.module.error(
                    span,
                    "rydshift: a selection without the position it selects",
                );
                return None;
            };
            handed.push(self.value(position, out)?);
        }
        let compares = sorting.compares();
        if let Compares::Closure | Compares::Key = compares {
            let Some(closure) = rest.next() else {
                self.module
                    .error(span, "rydshift: a sort without what it compares by");
                return None;
            };
            handed.push(self.value(closure, out)?);
        }
        let mut key_drop = None;
        if let Compares::Order | Compares::Key = compares {
            let Some(proof) = call
                .proofs
                .iter()
                .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::PartialOrd))
            else {
                self.module.error(
                    span,
                    "rydshift: a sort without the `PartialOrd` it compares by",
                );
                return None;
            };
            // The keys a cached sort makes are dropped by the runtime, handed their glue; those
            // another sort makes for each comparison are dropped by no one.
            if let Sorting::SortByCachedKey = sorting {
                key_drop = self.glue_drop(&proof.trait_ref.self_ty, span)?;
            } else if let Compares::Key = compares
                && self.module.has_glue(&proof.trait_ref.self_ty, span)?
            {
                return self
                    .module
                    .unsupported(Some(span), "a sort by a key that has a destructor");
            }
            // Rust's sorts compare by `PartialOrd::lt`, which the resolver hands them the impl of.
            handed.push(SwiftExpression::Metatype(
                self.module.witness_type(proof, span)?,
            ));
        }
        handed.push(self.sort_layout(call.layouts, span)?);
        // A cached sort sorts pairs of a key and a position, which is a `u32` where that pair is
        // smaller than one of a `usize`: it is handed the layout of each.
        if let Sorting::SortByCachedKey = sorting {
            handed.push(self.module.sorted_layout(call.layouts, 1, span)?);
            handed.extend(key_drop);
        }
        let sorted = SwiftExpression::TypeName(Runtime::Sorts.ty(Vec::new()))
            .member(sorting.method())
            .call(handed)
            .tried();
        // A selection gives the element it put in place as a `&mut`: the element where it is an
        // object of the runtime's.
        if sorting.selects()
            && let Type::Slice(element) = receiver.ty.peel_references()
            && changed_in_place(element)
        {
            let selected = self.spill(sorted, out);
            return Some(SwiftExpression::Tuple(vec![
                selected.clone().member("0"),
                selected.clone().member("1").member("value"),
                selected.member("2"),
            ]));
        }
        Some(sorted)
    }

    /// The elements a sort is handed: those a vector's `DerefMut` lends, or those of an array the
    /// borrow is unsized from, as the Swift place an `inout` takes; any other `&mut [T]`, and the
    /// slice a selection gives parts of back, is the runtime's `MutSlice`, which the sorts sort
    /// where its elements are.
    fn sorted_elements(
        &mut self,
        receiver: &'ir Expression,
        sorting: Sorting,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if sorting.selects() {
            return self.value(receiver, out);
        }
        let inout = |place: SwiftExpression| SwiftExpression::Prefix {
            operator: "&",
            operand: Box::new(place),
        };
        if let ExpressionKind::Borrow {
            mutable: true,
            place,
        } = &receiver.kind
            && let ExpressionKind::Deref(lent) = &place.kind
            && let ExpressionKind::Call { call, arguments } = &lent.kind
            && let CallItem::TraitMethod {
                method: TraitMethodId::Std(method),
                ..
            } = &call.item
            && method.method == StdTraitMethodName::DerefMut
            && let [vector] = arguments.as_slice()
            && matches!(vector.ty.peel_references(), Type::Std(StdType::Vec, _))
        {
            return Some(inout(self.value(vector, out)?.member("elements")));
        }
        if let ExpressionKind::Coerce {
            kind: CoercionKind::Unsize,
            operand,
        } = &receiver.kind
            && let ExpressionKind::Borrow {
                mutable: true,
                place,
            } = &operand.kind
            && matches!(place.ty, Type::Array { .. })
        {
            return Some(inout(self.place(place, out)?));
        }
        self.value(receiver, out)
    }

    /// The layout of what a sort sorts, which the site `layouts` hands it first.
    pub(super) fn sort_layout(
        &self,
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        self.module.sorted_layout(layouts, 0, span)
    }
}
