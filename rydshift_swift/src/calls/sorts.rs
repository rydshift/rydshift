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

/// A sort of a slice, by the runtime's method of its name.
#[derive(Clone, Copy)]
pub(super) enum Sorting {
    Sort,
    SortBy,
    SortByKey,
    SortUnstable,
    SortUnstableBy,
    SortUnstableByKey,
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
        }
    }

    fn compares(self) -> Compares {
        match self {
            Sorting::Sort | Sorting::SortUnstable => Compares::Order,
            Sorting::SortBy | Sorting::SortUnstableBy => Compares::Closure,
            Sorting::SortByKey | Sorting::SortUnstableByKey => Compares::Key,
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
        let elements = self.borrowed_elements(receiver, span, out)?;
        let mut handed = vec![SwiftExpression::Prefix {
            operator: "&",
            operand: Box::new(elements),
        }];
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
            // Rust's sorts compare by `PartialOrd::lt`, which the resolver hands them the impl of.
            handed.push(SwiftExpression::Metatype(
                self.module.witness_type(proof, span)?,
            ));
        }
        handed.push(self.sort_layout(call.layouts, span)?);
        Some(
            SwiftExpression::TypeName(Runtime::Sorts.ty(Vec::new()))
                .member(sorting.method())
                .call(handed)
                .tried(),
        )
    }

    /// The elements a `&mut [T]` borrows, as a Swift place an `inout` takes: a vector's, which
    /// its `DerefMut` lends, or an array's, which the borrow is unsized from.
    fn borrowed_elements(
        &mut self,
        receiver: &'ir Expression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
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
            return Some(self.value(vector, out)?.member("elements"));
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
            return self.place(place, out);
        }
        self.module.unsupported(Some(span), "a mutable slice")
    }

    /// The layout of what a sort sorts, which the site `layouts` hands it first.
    pub(super) fn sort_layout(
        &self,
        layouts: Option<LayoutSite>,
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
        let layout = match handed.first() {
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
