//! Indexing: the element of an array, a vector or a slice at a position, checked to be in
//! bounds as Rust's indexing is, the slice of one at a range (`ranges.rs`), and the value of a
//! deque's position or of a map's key.

mod ranges;

use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::translation::Bounds;
use rydshift_ir::types::Type;

use self::ranges::{Lent, Range};
use crate::body::Lowering;
use crate::body::references::mut_ref;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::changed_in_place;

/// What an index is lowered for: a value read, or a place written. An array is a Swift value,
/// so a write indexes its place where a read may index a copy.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Access {
    Read,
    Write,
}

/// What an array, a vector or a slice holds its elements in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Indexed {
    Array,
    Vector,
    Slice,
}

impl Indexed {
    fn of(ty: &Type) -> Option<(Indexed, &Type)> {
        match ty.peel_references() {
            Type::Array { element, .. } => Some((Indexed::Array, element)),
            Type::Std(StdType::Vec, arguments) => {
                arguments.first().map(|element| (Indexed::Vector, element))
            }
            Type::Slice(element) => Some((Indexed::Slice, element)),
            Type::Std(..)
            | Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Host(_) => None,
        }
    }

    /// The elements of `value` as a slice.
    fn slice(self, value: SwiftExpression) -> SwiftExpression {
        match self {
            Indexed::Array => SwiftExpression::Whole(Box::new(value)),
            Indexed::Vector => SwiftExpression::Whole(Box::new(value.member("elements"))),
            Indexed::Slice => value,
        }
    }
}

/// How text is sliced at a range: `index`, which panics where the range does not slice it, or
/// `get`, which gives none.
#[derive(Clone, Copy)]
pub(crate) enum TextSlice {
    Index,
    Get,
}

/// The runtime's `get` of text at the range its `index` is `member`: `getRange` of `range`.
fn got(member: &str) -> String {
    let mut name = "get".to_owned();
    let mut characters = member.chars();
    if let Some(first) = characters.next() {
        name.extend(first.to_uppercase());
        name.push_str(characters.as_str());
    }
    name
}

impl<'ir> Lowering<'ir, '_> {
    /// The element of `base` at `index`, or the slice of it at `index`, a range.
    pub(crate) fn indexed(
        &mut self,
        base: &'ir Expression,
        index: &'ir Expression,
        access: Access,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if let Type::Str | Type::Std(StdType::String, _) = base.ty.peel_references() {
            return self.text_sliced(base, index, TextSlice::Index, span, out);
        }
        if let Some(kind) = CollectionKind::of(&base.ty) {
            return self.collection_index(kind, base, index, span, out);
        }
        if !matches!(index.ty.peel_references(), Type::Int(_)) {
            return self.sliced(base, index, Lent::Shared, span, out);
        }
        let Some((indexed, element)) = Indexed::of(&base.ty) else {
            return self.module.unsupported(Some(span), "an index of this type");
        };
        // The place of an array or a mutable slice written, which evaluates nothing but what
        // refers to it, is itself; anything else is held, as the base is read again for its count.
        let (base, position) = match (access, indexed) {
            (Access::Write, Indexed::Array | Indexed::Slice) => {
                let place = self.place(base, out)?;
                (place, self.value(index, out)?)
            }
            (Access::Read, Indexed::Array | Indexed::Vector | Indexed::Slice)
            | (Access::Write, Indexed::Vector) => {
                let mut values = self.operands([base, index].into_iter(), out)?.into_iter();
                let (Some(base), Some(position)) = (values.next(), values.next()) else {
                    self.module.error(
                        span,
                        "rydshift: an index with other than a base and a position",
                    );
                    return None;
                };
                (self.spill(base, out), position)
            }
        };
        if access == Access::Read && indexed == Indexed::Slice {
            if self.unchecked() {
                let start = base.clone().member("startIndex");
                return Some(SwiftExpression::Subscript {
                    base: Box::new(base),
                    index: Box::new(SwiftExpression::Binary {
                        operator: "+",
                        lhs: Box::new(start),
                        rhs: Box::new(int(position)),
                    }),
                });
            }
            let slices = Runtime::Slices.ty(vec![self.ty(element, span)?]);
            return Some(
                SwiftExpression::TypeName(slices)
                    .member("element")
                    .call(vec![base, position])
                    .tried(),
            );
        }
        // A mutable slice, the runtime's `MutSlice`, counts its positions from zero.
        let elements = match indexed {
            Indexed::Vector => base.member("elements"),
            Indexed::Array | Indexed::Slice => base,
        };
        Some(self.element_at(elements, position, out))
    }

    /// The place of the element of `elements`, a Swift array or a `MutSlice`, at `position`,
    /// checked to be in bounds unless the item's bounds are unchecked.
    fn element_at(
        &mut self,
        elements: SwiftExpression,
        position: SwiftExpression,
        out: &mut Vec<Statement>,
    ) -> SwiftExpression {
        let checked = if self.unchecked() {
            int(position)
        } else {
            Runtime::Bounds
                .value()
                .member("checked")
                .call(vec![position, elements.clone().member("count")])
                .tried()
        };
        let position = self.spill(checked, out);
        SwiftExpression::Subscript {
            base: Box::new(elements),
            index: Box::new(position),
        }
    }

    /// Whether the item is translated on the author's word that every index is in bounds.
    fn unchecked(&self) -> bool {
        self.module.decided(self.item).bounds == Bounds::Unchecked
    }

    /// `Index` of a deque at a position, or of a map at a key, which there must be.
    fn collection_index(
        &mut self,
        kind: CollectionKind,
        base: &'ir Expression,
        index: &'ir Expression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        match kind {
            CollectionKind::VecDeque | CollectionKind::HashMap | CollectionKind::BTreeMap => {}
            CollectionKind::HashSet | CollectionKind::BTreeSet | CollectionKind::BinaryHeap => {
                return self.module.unsupported(Some(span), "an index of this type");
            }
        }
        let mut values = self.operands([base, index].into_iter(), out)?.into_iter();
        let (Some(collection), Some(key)) = (values.next(), values.next()) else {
            self.module.error(
                span,
                "rydshift: an index with other than a base and a position",
            );
            return None;
        };
        // A map's key may be looked up as one it borrows as, which is its own where it differs.
        let key = match kind {
            CollectionKind::HashMap | CollectionKind::BTreeMap => {
                let parts = if let Type::Std(_, parts) = base.ty.peel_references() {
                    parts.as_slice()
                } else {
                    &[]
                };
                let arguments = [base.clone(), index.clone()];
                self.key_argument(Some(key), &arguments, parts, span)?
            }
            CollectionKind::VecDeque
            | CollectionKind::HashSet
            | CollectionKind::BTreeSet
            | CollectionKind::BinaryHeap => key,
        };
        Some(collection.member("index").call(vec![key]).tried())
    }

    /// The text of `base`, a `str` or a `String`, at the range `index`, sliced at char boundaries
    /// as Rust's `SliceIndex<str>` is: by its `index`, which panics, or its `get`.
    pub(crate) fn text_sliced(
        &mut self,
        base: &'ir Expression,
        index: &'ir Expression,
        slice: TextSlice,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(range) = Range::of(index) else {
            return self
                .module
                .unsupported(Some(span), "an index of text by this range");
        };
        // `..` is the whole text.
        let (member, bounds): (Option<&str>, Vec<&'ir Expression>) = match range {
            Range::Between(start, end) => (Some("range"), vec![start, end]),
            Range::Through(start, end) => (Some("through"), vec![start, end]),
            Range::From(start) => (Some("from"), vec![start]),
            Range::To(end) => (Some("to"), vec![end]),
            Range::ToThrough(end) => (Some("through"), vec![end]),
            Range::Full => (None, Vec::new()),
            Range::Spanning(_) | Range::SpanningThrough(_) | Range::Bounded(..) => {
                return self
                    .module
                    .unsupported(Some(span), "an index of text by this range");
            }
        };
        let owned = matches!(base.ty.peel_references(), Type::Std(StdType::String, _));
        let mut values = self
            .operands(std::iter::once(base).chain(bounds), out)?
            .into_iter();
        let Some(text) = values.next() else {
            self.module.error(span, "rydshift: an index with no base");
            return None;
        };
        let text = if owned { text.member("str") } else { text };
        let Some(member) = member else {
            return Some(match slice {
                TextSlice::Index => text,
                TextSlice::Get => {
                    SwiftExpression::TypeName(SwiftType::named("Swift", &["Optional"]))
                        .member("some")
                        .call(vec![text])
                }
            });
        };
        Some(match slice {
            TextSlice::Index => text.member(member).call(values.collect()).tried(),
            TextSlice::Get => text.member(&got(member)).call(values.collect()),
        })
    }

    /// `IndexMut::index_mut(base, index)`, `base` a `&mut` of what is indexed: a `&mut` of the
    /// element at a position, which is the element where it is an object of the runtime's, or
    /// the `MutSlice` of the elements at a range.
    pub(crate) fn index_mut(
        &mut self,
        base: &'ir Expression,
        index: &'ir Expression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if !matches!(index.ty.peel_references(), Type::Int(_)) {
            return self.sliced(base, index, Lent::Mutable, span, out);
        }
        if let Some(CollectionKind::VecDeque) = CollectionKind::of(&base.ty) {
            let mut values = self.operands([base, index].into_iter(), out)?.into_iter();
            let (Some(deque), Some(position)) = (values.next(), values.next()) else {
                self.module.error(
                    span,
                    "rydshift: an index with other than a base and a position",
                );
                return None;
            };
            let place = deque.member("indexMut").call(vec![position]).tried();
            let objects = matches!(
                base.ty.peel_references(),
                Type::Std(_, parts) if parts.first().is_some_and(changed_in_place)
            );
            return Some(if objects {
                place.member("value")
            } else {
                place
            });
        }
        let Some((indexed, element)) = Indexed::of(&base.ty) else {
            return self
                .module
                .unsupported(Some(span), "a mutable index of this type");
        };
        let mut values = self.operands([base, index].into_iter(), out)?.into_iter();
        let (Some(lent), Some(position)) = (values.next(), values.next()) else {
            self.module.error(
                span,
                "rydshift: an index with other than a base and a position",
            );
            return None;
        };
        let lent = self.spill(lent, out);
        // A `&mut` of an array is the `MutRef` of its place, of a vector the vector, and of a
        // slice its `MutSlice`, which counts its positions from zero.
        let elements = match indexed {
            Indexed::Array => lent.member("value"),
            Indexed::Vector => lent.member("elements"),
            Indexed::Slice => lent,
        };
        let place = self.element_at(elements, position, out);
        // A `&mut` of an object of the runtime's is the object.
        if changed_in_place(element) {
            return Some(place);
        }
        let element_type = self.ty(element, span)?;
        let written = self.fresh("written");
        Some(mut_ref(place, element_type, written))
    }
}

/// `position`, a `usize`, as a Swift `Int`.
fn int(position: SwiftExpression) -> SwiftExpression {
    SwiftExpression::TypeName(SwiftType::named("Swift", &["Int"])).call(vec![position])
}
