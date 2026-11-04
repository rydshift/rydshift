//! Rust's sorts: the runtime's ports, handed the elements a slice borrows in place and the layout
//! of what they sort, which decides how they compare.

use rydshift_ir::call::{Call, CallItem, StdTraitMethodName, TraitId, TraitMethodId};
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::iterators::owning::Called;
use crate::body::Lowering;
use crate::runtime::{Runtime, panics};
use crate::swift::{Expression as SwiftExpression, Literal, Statement, Type as SwiftType};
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
        // A closure that owns a value with glue is dropped once the sort ends.
        let mut owned = Vec::new();
        if let Compares::Closure | Compares::Key = compares {
            let Some(closure) = rest.next() else {
                self.module
                    .error(span, "rydshift: a sort without what it compares by");
                return None;
            };
            let mut value = vec![self.value(closure, out)?];
            owned = self.owned_closures(
                &mut value,
                std::slice::from_ref(closure),
                None,
                Called::ByReference,
                span,
                out,
            )?;
            if sorting.selects() && !owned.is_empty() {
                return self.module.unsupported(
                    Some(span),
                    "a selection by a closure that owns a value with a destructor",
                );
            }
            handed.extend(value);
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
            // The keys a sort makes are dropped by the runtime, handed their glue: those a cached
            // sort holds once it ends, and those another makes once each comparison ends.
            if let Compares::Key = compares {
                key_drop = self.glue_drop(&proof.trait_ref.self_ty, span)?;
            }
            // Rust's sorts compare by `PartialOrd::lt`, which the resolver hands them the impl of.
            handed.push(SwiftExpression::Metatype(
                self.module.witness_type(proof, span)?,
            ));
        }
        handed.push(self.sort_layout(call.layouts, span)?);
        // A cached sort sorts pairs of a key and a position, which is a `u32` where that pair is
        // smaller than one of a `usize`: it is handed the layout of each, then the drop of its
        // keys, and the closure's, which it drops once the keys are made.
        if let Sorting::SortByCachedKey = sorting {
            handed.push(self.module.sorted_layout(call.layouts, 1, span)?);
            if let Some(closure) = owned.pop() {
                handed.push(key_drop.unwrap_or(SwiftExpression::Literal(Literal::Nil)));
                handed.push(SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: Some(panics()),
                    output: SwiftType::unit(),
                    body: vec![Statement::Expression(
                        closure.member("drop").call(Vec::new()).tried(),
                    )],
                });
            } else {
                handed.extend(key_drop);
            }
        } else {
            handed.extend(key_drop);
        }
        let sorted = SwiftExpression::TypeName(Runtime::Sorts.ty(Vec::new()))
            .member(sorting.method())
            .call(handed)
            .tried();
        if !owned.is_empty() {
            return self.dropping_after_made(sorted, owned, &Type::Unit, span);
        }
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
