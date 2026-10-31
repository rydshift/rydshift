//! Rust's sorts: the runtime's ports, handed the elements a slice borrows in place and the layout
//! of what they sort, which decides how they compare.

use rydshift_ir::call::{Call, CallItem, StdTraitMethodName, TraitId, TraitMethodId};
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::layout::{ArgumentLayout, LayoutSite};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{
    Argument, Expression as SwiftExpression, Literal, Statement, Type as SwiftType,
};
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
        }
    }

    fn compares(self) -> Compares {
        match self {
            Sorting::Sort | Sorting::SortUnstable | Sorting::SelectNthUnstable => Compares::Order,
            Sorting::SortBy | Sorting::SortUnstableBy => Compares::Closure,
            Sorting::SortByKey | Sorting::SortUnstableByKey | Sorting::SortByCachedKey => {
                Compares::Key
            }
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
        if let Sorting::SelectNthUnstable = sorting {
            let Some(position) = rest.first() else {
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
            let Some(closure) = rest.first() else {
                self.module
                    .error(span, "rydshift: a sort without what it compares by");
                return None;
            };
            if let Type::Function { captures, .. } = &closure.ty
                && self.module.owns(captures)
            {
                return self.module.unsupported(
                    Some(span),
                    "a closure that owns a value with a destructor handed to a sort",
                );
            }
            handed.push(self.value(closure, out)?);
        }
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
            // The keys a cached sort makes are dropped by the runtime, which is handed no glue.
            if let Sorting::SortByCachedKey = sorting
                && self.module.has_glue(&proof.trait_ref.self_ty, span)?
            {
                return self.module.unsupported(
                    Some(span),
                    "a key with a destructor that a sort makes once of each element",
                );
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
            handed.push(self.handed_layout(call.layouts, 1, span)?);
        }
        let sorted = SwiftExpression::TypeName(Runtime::Sorts.ty(Vec::new()))
            .member(sorting.method())
            .call(handed)
            .tried();
        // A selection gives the element it put in place as a `&mut`: the element where it is an
        // object of the runtime's.
        if let Sorting::SelectNthUnstable = sorting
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
        if let Sorting::SelectNthUnstable = sorting {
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
        self.handed_layout(layouts, 0, span)
    }

    /// The layout the site `layouts` hands a sort at `position`.
    fn handed_layout(
        &self,
        layouts: Option<LayoutSite>,
        position: usize,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Some(site) = layouts else {
            self.module
                .error(span, "rydshift: a sort without the layout it sorts by");
            return None;
        };
        let Some(handed) = self
            .module
            .context
            .krate
            .layouts_of(site.krate)
            .and_then(|layouts| layouts.site(site.index))
        else {
            self.module
                .error(span, "rydshift: a site of layouts its crate does not have");
            return None;
        };
        let layout = match handed.get(position) {
            Some(ArgumentLayout::Known(layout)) => layout,
            Some(ArgumentLayout::Need(_) | ArgumentLayout::Unknown) => {
                return self.module.unsupported(
                    Some(span),
                    "a sort in generic code, which is handed the layout it sorts by",
                );
            }
            None => {
                self.module
                    .error(span, "rydshift: a sort without the layout it sorts by");
                return None;
            }
        };
        let flag = |value: bool| SwiftExpression::Literal(Literal::Bool(value));
        Some(SwiftExpression::Call {
            callee: Box::new(Runtime::SortLayout.value()),
            arguments: vec![
                Argument {
                    label: Some("size".to_owned()),
                    value: SwiftExpression::Typed {
                        literal: Literal::Integer {
                            magnitude: u128::from(layout.size),
                            negative: false,
                        },
                        ty: SwiftType::named("Swift", &["Int"]),
                    },
                },
                Argument {
                    label: Some("copy".to_owned()),
                    value: flag(layout.copy),
                },
                Argument {
                    label: Some("freeze".to_owned()),
                    value: flag(layout.freeze),
                },
            ],
        })
    }
}
