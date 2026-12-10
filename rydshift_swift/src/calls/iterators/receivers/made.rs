//! The iterator a value of a type is made into: its own, a borrow's, or the runtime's of a collection.

use super::types::iterable_item;
use super::{Borrow, Reached, Reading, elements};
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::Expression as SwiftExpression;
use crate::types::changed_in_place;
use crate::types::iterators::Asked;
use crate::types::iterators::yielded;
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::proc_macro::ProcMacroType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

impl<'ir> Lowering<'ir, '_> {
    /// `value`, of `ty`, made an iterator as its `IntoIterator` makes one: an iterator is its
    /// own, a collection gives up its elements, or lends them where it is borrowed. One that gives
    /// up items with a destructor drops those the standard library drops.
    pub(crate) fn iterator_of(
        &self,
        value: SwiftExpression,
        ty: &Type,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        self.iterator_asked(value, ty, proofs, Asked::ByType, span)
    }

    /// `value`, of `ty`, made an iterator as `iterator_of` makes one, of which code asks what
    /// `asked` says.
    pub(crate) fn iterator_asked(
        &self,
        value: SwiftExpression,
        ty: &Type,
        proofs: &[Proof],
        asked: Asked,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let made = self.made_iterator(value, ty, proofs, asked, span)?;
        // An iterator of the standard library's drops its items as it was made to.
        if yielded(ty.peel_references()).is_some() {
            return Some(made);
        }
        match iterable_item(ty) {
            Some(item) => self.module.items_dropped(made, &item, span),
            None => Some(made),
        }
    }

    pub(super) fn made_iterator(
        &self,
        value: SwiftExpression,
        ty: &Type,
        proofs: &[Proof],
        asked: Asked,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let (borrow, held) = match ty {
            Type::Reference {
                mutable: true,
                pointee,
            } => (Borrow::Mutable, pointee.as_ref()),
            Type::Reference {
                mutable: false,
                pointee,
            } => (Borrow::Shared, pointee.as_ref()),
            Type::Unit
            | Type::RawPointer { .. }
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => (Borrow::Owned, ty),
        };
        // What a borrowing iterator lends the standard library reads by position wherever,
        // and what an owning one gives up only uncoerced, and only where it is `Copy`.
        let owned = |element: Option<&Type>| {
            if element.is_some_and(|element| self.module.is_copy(element)) {
                Reading::Positional
            } else {
                Reading::Sequential
            }
        };
        Some(match (held, borrow) {
            // What a `&mut` of a vector lends is the place of each element, or the element
            // itself where it is an object of the runtime's.
            (Type::Std(StdType::Vec, arguments), Borrow::Mutable) => {
                if arguments.first().is_some_and(changed_in_place) {
                    elements(value.member("elements"), Reading::Coercible)
                } else {
                    elements(value.member("places").call(Vec::new()), Reading::Coercible)
                }
            }
            // What a `&mut` of a slice or an array lends is the place of each element, through
            // the runtime's `MutSlice` of them.
            (Type::Slice(element) | Type::Array { element, .. }, Borrow::Mutable) => {
                let slice = self.mutable_slice(value, held, span)?;
                if changed_in_place(element) {
                    elements(slice.member("shared"), Reading::Coercible)
                } else {
                    elements(slice.member("places").call(Vec::new()), Reading::Coercible)
                }
            }
            (Type::Std(StdType::Vec, _), Borrow::Shared) => {
                elements(value.member("elements"), Reading::Coercible)
            }
            // An owned vector's iterator holds its buffer, which a `collect` of it may reuse.
            (Type::Std(StdType::Vec, arguments), Borrow::Owned) => {
                value
                    .member("intoIter")
                    .call(vec![SwiftExpression::Implicit(
                        owned(arguments.first()).case().to_owned(),
                    )])
            }
            (Type::Array { element, .. }, Borrow::Owned) => elements(value, owned(Some(element))),
            (Type::Array { .. }, Borrow::Shared) | (Type::Slice(_), Borrow::Shared) => {
                elements(value, Reading::Coercible)
            }
            (Type::Std(StdType::Option, _), Borrow::Owned | Borrow::Shared) => {
                SwiftExpression::TypeName(Runtime::Elements.ty(Vec::new()))
                    .call_labelled("optional", value)
            }
            // What a `&mut` of an option lends is the place of its payload, or the payload where
            // it is an object of the runtime's.
            (Type::Std(StdType::Option, payloads), Borrow::Mutable) => {
                let lent = if payloads.first().is_some_and(changed_in_place) {
                    value.member("value")
                } else {
                    value.member("asMut").call(Vec::new())
                };
                SwiftExpression::TypeName(Runtime::Elements.ty(Vec::new()))
                    .call_labelled("optional", lent)
            }
            // A result gives, lends or lends the place of what `Ok` holds.
            (Type::Std(StdType::Result, _), Borrow::Owned | Borrow::Shared) => {
                SwiftExpression::TypeName(Runtime::Elements.ty(Vec::new()))
                    .call_labelled("optional", value.member("ok").call(Vec::new()))
            }
            (Type::Std(StdType::Result, parts), Borrow::Mutable) => {
                let method = match (
                    parts.first().is_some_and(changed_in_place),
                    parts.get(1).is_some_and(changed_in_place),
                ) {
                    (false, false) => "asMut",
                    (true, false) => "asMutOkObject",
                    (false, true) => "asMutErrObject",
                    (true, true) => "asMutObjects",
                };
                let lent = value.member(method).call(Vec::new());
                SwiftExpression::TypeName(Runtime::Elements.ty(Vec::new()))
                    .call_labelled("optional", lent.member("ok").call(Vec::new()))
            }
            // A stream gives its trees, of which there are none.
            (Type::Std(StdType::ProcMacro(ProcMacroType::TokenStream), _), Borrow::Owned) => {
                Runtime::ProcMacro
                    .value()
                    .member("intoIter")
                    .call(vec![value])
            }
            // A channel's receiver gives what is sent until every sender is gone: by its own
            // iterator where it is given up, which drops it, and by one that borrows it otherwise.
            (Type::Std(StdType::Receiver, _), Borrow::Owned) => {
                value.member("intoIter").call(Vec::new())
            }
            (Type::Std(StdType::Receiver, _), Borrow::Shared) => {
                value.member("iter").call(Vec::new())
            }
            // A collection of `std::collections` lends its elements, or a map the places of its
            // values, or the values themselves where they are objects; or gives them up.
            // Each collection drops what it has not given up its own way.
            (Type::Std(_, _), Borrow::Owned)
                if let Some(kind) = CollectionKind::of(held)
                    && self.module.has_glue(held, span)? =>
            {
                return self.given_up(value, held, kind, span);
            }
            (Type::Std(_, arguments), Borrow::Shared | Borrow::Mutable | Borrow::Owned)
                if let Some(kind) = CollectionKind::of(held) =>
            {
                let name = match borrow {
                    Borrow::Owned => "intoIter",
                    Borrow::Shared => "iter",
                    Borrow::Mutable => {
                        let changed = match kind {
                            CollectionKind::HashMap | CollectionKind::BTreeMap => arguments.get(1),
                            CollectionKind::VecDeque | CollectionKind::LinkedList => {
                                arguments.first()
                            }
                            CollectionKind::HashSet
                            | CollectionKind::BTreeSet
                            | CollectionKind::BinaryHeap => None,
                        };
                        match changed {
                            Some(part) if !changed_in_place(part) => "iterMut",
                            Some(_) | None => "iter",
                        }
                    }
                };
                value.member(name).call(Vec::new())
            }
            (
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Reference { .. }
                | Type::RawPointer { .. }
                | Type::Tuple(_)
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Adt(..)
                | Type::Std(..)
                | Type::Parameter(_)
                | Type::Projection { .. }
                | Type::Host(_),
                Borrow::Owned | Borrow::Shared | Borrow::Mutable,
            ) => {
                let iterator = self.as_iter(value, ty, proofs, asked, Reached::Reference, span)?;
                // A `&mut` of an iterator of the standard library's is Rust's `&mut I`.
                if matches!(borrow, Borrow::Mutable) && yielded(held).is_some() {
                    iterator.member("byRef").call(Vec::new())
                } else {
                    iterator
                }
            }
        })
    }
}
