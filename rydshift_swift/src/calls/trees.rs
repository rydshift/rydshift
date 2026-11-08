//! `BTreeMap`, `BTreeSet` and `BinaryHeap`: each is made with how its elements compare, and
//! each method is the runtime's. A tree is made with the drops of what it holds, which its
//! methods drop it by; a heap's method that drops its values is handed their drop. A tree's
//! `range` is searched between the ends of a range (`range.rs`).

mod ordered;
mod range;

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::collection::{CollectionFunction, CollectionKind};
use rydshift_ir::std_item::collection_method::{CollectionCall, CollectionOperation};
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::collections::collection_parts;
use super::hash_maps::Hashed;
use super::map_halves::Half;
use crate::body::Lowering;
use crate::calls::iterators::owning::Called;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::changed_in_place;

/// Which of the three a call is of.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ordered {
    Map,
    Set,
    Heap,
}

impl Ordered {
    /// What the collection is made with: its keys' `Ord`, or a heap's elements' `PartialOrd`.
    fn comparing(self) -> StdTrait {
        match self {
            Ordered::Map | Ordered::Set => StdTrait::Ord,
            Ordered::Heap => StdTrait::PartialOrd,
        }
    }

    /// What a tree holds, which it is made with the drops of: a map's keys and values, or a set's
    /// elements. A heap is made with none.
    fn held(self) -> Option<Hashed> {
        match self {
            Ordered::Map => Some(Hashed::Map),
            Ordered::Set => Some(Hashed::Set),
            Ordered::Heap => None,
        }
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// The witness of `trait_id` that `call` is handed.
    fn handed(&self, call: &Call, trait_id: StdTrait, span: SpanId) -> Option<SwiftExpression> {
        let witness = self
            .handed_witnesses(&call.proofs, &[trait_id], span)?
            .into_iter()
            .next()?;
        Some(SwiftExpression::Metatype(witness))
    }

    pub(super) fn ordered_method(
        &mut self,
        method: CollectionCall,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &'ir Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let operation = method.operation;
        let ordered = Ordered::of(method.kind, self, span)?;
        let unsupported = |lowering: &Self| {
            lowering.module.unsupported(
                Some(span),
                &format!("the standard library's `{operation:?}` of this collection"),
            )
        };
        let mut values = self.operands(arguments.iter(), out)?;
        let owned =
            self.owned_closures(&mut values, arguments, None, Called::ByReference, span, out)?;
        if operation == CollectionOperation::New {
            let mut handed = vec![self.handed(call, ordered.comparing(), span)?];
            // A heap grows as its vector does, by the layout of its elements.
            if ordered == Ordered::Heap {
                handed.push(self.vec_growth(call.layouts, span)?);
            }
            if let Some(held) = ordered.held() {
                handed.extend(
                    self.entry_glue(held, collection_parts(output), span)?
                        .drops(),
                );
            }
            return Some(
                SwiftExpression::TypeName(self.ty(output, span)?)
                    .member("new")
                    .call(handed),
            );
        }
        if operation == CollectionOperation::WithCapacity && ordered == Ordered::Heap {
            let mut handed = values;
            handed.push(self.handed(call, ordered.comparing(), span)?);
            handed.push(self.vec_growth(call.layouts, span)?);
            return Some(
                SwiftExpression::TypeName(self.ty(output, span)?)
                    .member("withCapacity")
                    .call(handed)
                    .tried(),
            );
        }
        if operation == CollectionOperation::Range && ordered != Ordered::Heap {
            return self.tree_range(values, call, arguments, output, span, out);
        }
        let mut values = values.into_iter();
        let Some(receiver) = values.next() else {
            self.module.error(
                span,
                "rydshift: a method of a collection without the collection",
            );
            return None;
        };
        let parts = match arguments
            .first()
            .map(|receiver| receiver.ty.peel_references())
        {
            Some(Type::Std(_, parts)) => parts.as_slice(),
            Some(_) | None => &[],
        };
        let objects = ordered == Ordered::Map && parts.get(1).is_some_and(changed_in_place);
        // The drop of a heap's values, where they have glue, which the method is handed last.
        let element_drop = |lowering: &Self| -> Option<Vec<SwiftExpression>> {
            match parts.first() {
                Some(element) => Some(lowering.glue_drop(element, span)?.into_iter().collect()),
                None => Some(Vec::new()),
            }
        };
        let called =
            |name: &str, handed: Vec<SwiftExpression>| receiver.clone().member(name).call(handed);
        let keyed = |lowering: &Self, value: Option<SwiftExpression>| {
            lowering.key_argument(value, arguments, parts, span)
        };
        let borrowed = |lowering: &Self, value: Option<SwiftExpression>| {
            let Some(value) = value else {
                lowering.module.error(span, "rydshift: a borrowed tree query without its key");
                return None;
            };
            let mut handed = vec![value];
            handed.extend(
                lowering
                    .handed_witnesses(
                        &call.proofs,
                        &[StdTrait::View(ViewTrait::Borrow), StdTrait::Ord],
                        span,
                    )?
                    .into_iter()
                    .map(SwiftExpression::Metatype),
            );
            Some(handed)
        };
        let made = match (ordered, operation) {
            (Ordered::Map | Ordered::Set | Ordered::Heap, CollectionOperation::Len) => {
                receiver.member("len")
            }
            (Ordered::Map | Ordered::Set | Ordered::Heap, CollectionOperation::IsEmpty) => {
                receiver.member("isEmpty")
            }
            (Ordered::Map | Ordered::Set, CollectionOperation::Clear) => {
                called("clear", Vec::new()).tried()
            }
            (Ordered::Heap, CollectionOperation::Clear) => {
                called("clear", element_drop(self)?).tried()
            }
            (Ordered::Map | Ordered::Set | Ordered::Heap, CollectionOperation::Iter) => {
                called("iter", Vec::new())
            }
            (Ordered::Map, CollectionOperation::Keys) => called("keys", Vec::new()),
            (Ordered::Map, CollectionOperation::Values) => called("values", Vec::new()),
            (Ordered::Map, CollectionOperation::IntoKeys | CollectionOperation::IntoValues) => {
                let half = Half::of(operation == CollectionOperation::IntoKeys);
                let map = arguments.first().map(|map| &map.ty)?;
                self.map_half(receiver.clone(), map, CollectionKind::BTreeMap, half, span)?
            }
            (Ordered::Map, CollectionOperation::ValuesMut) => {
                called(if objects { "values" } else { "valuesMut" }, Vec::new())
            }
            (Ordered::Map, CollectionOperation::IterMut) => {
                called(if objects { "iter" } else { "iterMut" }, Vec::new())
            }
            (Ordered::Map, CollectionOperation::Insert)
            | (Ordered::Set, CollectionOperation::Insert) => {
                let mut handed = vec![keyed(self, values.next())?];
                handed.extend(values);
                called("insert", handed).tried()
            }
            (Ordered::Map, CollectionOperation::Get) | (Ordered::Set, CollectionOperation::Get) => {
                called("getBorrowed", borrowed(self, values.next())?).tried()
            }
            (Ordered::Map, CollectionOperation::GetMut) => {
                called(
                    if objects { "getBorrowed" } else { "getMutBorrowed" },
                    borrowed(self, values.next())?,
                )
                .tried()
            }
            (Ordered::Map, CollectionOperation::ContainsKey) => {
                called("containsKeyBorrowed", borrowed(self, values.next())?).tried()
            }
            (Ordered::Set, CollectionOperation::Contains) => {
                called("containsBorrowed", borrowed(self, values.next())?).tried()
            }
            (Ordered::Map | Ordered::Set, CollectionOperation::Remove) => {
                called("removeBorrowed", borrowed(self, values.next())?).tried()
            }
            (Ordered::Map, CollectionOperation::RemoveEntry) => {
                called("removeEntryBorrowed", borrowed(self, values.next())?).tried()
            }
            (Ordered::Map, CollectionOperation::Entry) => called("entry", values.collect()).tried(),
            (Ordered::Map, CollectionOperation::Retain) => called(
                if objects { "retainObjects" } else { "retain" },
                values.collect(),
            )
            .tried(),
            (Ordered::Set, CollectionOperation::Retain) => {
                called("retain", values.collect()).tried()
            }
            (Ordered::Heap, CollectionOperation::Retain) => {
                let mut handed: Vec<SwiftExpression> = values.collect();
                handed.extend(element_drop(self)?);
                called("retain", handed).tried()
            }
            (Ordered::Map | Ordered::Set | Ordered::Heap, CollectionOperation::Extend) => {
                let (Some(iterable), Some(value)) = (arguments.get(1), values.next()) else {
                    self.module
                        .error(span, "rydshift: an `extend` without what it extends by");
                    return None;
                };
                let iterator = self.iterator_of(value, &iterable.ty, &call.proofs, span)?;
                called("extend", vec![iterator]).tried()
            }
            (Ordered::Map, CollectionOperation::FirstKeyValue) => {
                called("firstKeyValue", Vec::new())
            }
            (Ordered::Map, CollectionOperation::LastKeyValue) => called("lastKeyValue", Vec::new()),
            (Ordered::Set, CollectionOperation::First) => called("first", Vec::new()),
            (Ordered::Set, CollectionOperation::Last) => called("last", Vec::new()),
            (Ordered::Map | Ordered::Set, CollectionOperation::PopFirst) => {
                called("popFirst", Vec::new())
            }
            (Ordered::Map | Ordered::Set, CollectionOperation::PopLast) => {
                called("popLast", Vec::new())
            }
            (Ordered::Map | Ordered::Set, CollectionOperation::SplitOff) => {
                called("splitOff", vec![keyed(self, values.next())?]).tried()
            }
            (Ordered::Map | Ordered::Set | Ordered::Heap, CollectionOperation::Append) => {
                called("append", values.collect()).tried()
            }
            (Ordered::Set, CollectionOperation::Union) => called("union", values.collect()),
            (Ordered::Set, CollectionOperation::SymmetricDifference) => {
                called("symmetricDifference", values.collect())
            }
            (Ordered::Set, CollectionOperation::Intersection) => {
                called("intersection", values.collect()).tried()
            }
            (Ordered::Set, CollectionOperation::Difference) => {
                called("difference", values.collect()).tried()
            }
            (Ordered::Set, CollectionOperation::IsSubset) => {
                called("isSubset", values.collect()).tried()
            }
            (Ordered::Set, CollectionOperation::IsSuperset) => {
                called("isSuperset", values.collect()).tried()
            }
            (Ordered::Set, CollectionOperation::IsDisjoint) => {
                called("isDisjoint", values.collect()).tried()
            }
            (Ordered::Heap, CollectionOperation::Push) => called("push", values.collect()).tried(),
            (Ordered::Heap, CollectionOperation::Pop) => called("pop", element_drop(self)?).tried(),
            (Ordered::Heap, CollectionOperation::Peek) => called("peek", Vec::new()),
            (Ordered::Heap, CollectionOperation::PeekMut) => called("peekMut", Vec::new()),
            (Ordered::Heap, CollectionOperation::Drain) => match parts.first() {
                Some(element) => {
                    self.module
                        .items_dropped(called("drain", Vec::new()), element, span)?
                }
                None => called("drain", Vec::new()),
            },
            (Ordered::Heap, CollectionOperation::IntoSortedVec) => {
                called("intoSortedVec", element_drop(self)?).tried()
            }
            (Ordered::Heap, CollectionOperation::IntoVec) => called("intoVec", Vec::new()),
            (Ordered::Heap, CollectionOperation::Capacity) => receiver.member("capacity"),
            (Ordered::Heap, CollectionOperation::Reserve) => {
                called("reserve", values.collect()).tried()
            }
            (Ordered::Heap, CollectionOperation::ReserveExact) => {
                called("reserveExact", values.collect()).tried()
            }
            (Ordered::Heap, CollectionOperation::ShrinkTo) => called("shrinkTo", values.collect()),
            (Ordered::Heap, CollectionOperation::ShrinkToFit) => called("shrinkToFit", Vec::new()),
            (
                Ordered::Map | Ordered::Set | Ordered::Heap,
                CollectionOperation::New
                | CollectionOperation::WithCapacity
                | CollectionOperation::WithHasher
                | CollectionOperation::WithCapacityAndHasher
                | CollectionOperation::Capacity
                | CollectionOperation::Reserve
                | CollectionOperation::ReserveExact
                | CollectionOperation::ShrinkTo
                | CollectionOperation::ShrinkToFit
                | CollectionOperation::Hasher
                | CollectionOperation::From
                | CollectionOperation::GetOrInsertWith
                | CollectionOperation::Drain
                | CollectionOperation::Range
                | CollectionOperation::Front
                | CollectionOperation::Back
                | CollectionOperation::PushFront
                | CollectionOperation::PushBack
                | CollectionOperation::PopFront
                | CollectionOperation::PopBack
                | CollectionOperation::RotateLeft
                | CollectionOperation::RotateRight
                | CollectionOperation::Truncate
                | CollectionOperation::MakeContiguous
                | CollectionOperation::Insert
                | CollectionOperation::Get
                | CollectionOperation::GetMut
                | CollectionOperation::Remove
                | CollectionOperation::RemoveEntry
                | CollectionOperation::Contains
                | CollectionOperation::ContainsKey
                | CollectionOperation::Keys
                | CollectionOperation::Values
                | CollectionOperation::IntoKeys
                | CollectionOperation::IntoValues
                | CollectionOperation::ValuesMut
                | CollectionOperation::IterMut
                | CollectionOperation::Entry
                | CollectionOperation::Union
                | CollectionOperation::Intersection
                | CollectionOperation::Difference
                | CollectionOperation::SymmetricDifference
                | CollectionOperation::IsSubset
                | CollectionOperation::IsSuperset
                | CollectionOperation::IsDisjoint
                | CollectionOperation::First
                | CollectionOperation::Last
                | CollectionOperation::FirstKeyValue
                | CollectionOperation::LastKeyValue
                | CollectionOperation::PopFirst
                | CollectionOperation::PopLast
                | CollectionOperation::SplitOff
                | CollectionOperation::Push
                | CollectionOperation::Pop
                | CollectionOperation::Peek
                | CollectionOperation::PeekMut
                | CollectionOperation::IntoSortedVec
                | CollectionOperation::IntoVec,
            ) => return unsupported(self),
        };
        self.dropping_owned_after_made(made, owned, output, span)
    }

    /// A function of one of the three that is not its own method: made from values, given up as
    /// an iterator, indexed by a key, and the methods of a map's entry.
    pub(super) fn ordered_function(
        &mut self,
        function: CollectionFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &'ir Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let unsupported = |lowering: &Self| {
            lowering.module.unsupported(
                Some(span),
                &format!("the standard library's `{function:?}`"),
            )
        };
        let mut values = self.operands(arguments.iter(), out)?;
        let owned =
            self.owned_closures(&mut values, arguments, None, Called::ByReference, span, out)?;
        let mut values = values.into_iter();
        let Some(receiver) = values.next() else {
            self.module.error(
                span,
                "rydshift: a function of a collection without what it is called on",
            );
            return None;
        };
        // A `&mut` of an entry's value is the value where that is an object.
        let objects = || match arguments.first().map(|entry| entry.ty.peel_references()) {
            Some(Type::Std(StdType::BTreeEntry(_), parts)) => {
                parts.get(1).is_some_and(changed_in_place)
            }
            Some(_) | None => false,
        };
        let place = |value: SwiftExpression| {
            if objects() {
                value.member("value")
            } else {
                value
            }
        };
        let made = match function {
            CollectionFunction::From(_) | CollectionFunction::Collect(_) => {
                let iterable = arguments.first().map(|iterable| &iterable.ty)?;
                let iterator = self.iterator_of(receiver, iterable, &call.proofs, span)?;
                self.gathered_collection(iterator, output, &call.proofs, call.layouts, span)?
            }
            // A tree's iterator drops what it holds with the tree's drops; a heap's is handed
            // the drop of its values.
            CollectionFunction::IntoIter(kind) => {
                let given_up = receiver.member("intoIter").call(Vec::new());
                match (
                    kind,
                    arguments.first().map(|heap| heap.ty.peel_references()),
                ) {
                    (CollectionKind::BinaryHeap, Some(Type::Std(_, parts)))
                        if let Some(element) = parts.first() =>
                    {
                        self.module.items_dropped(given_up, element, span)?
                    }
                    (
                        CollectionKind::BinaryHeap
                        | CollectionKind::BTreeMap
                        | CollectionKind::BTreeSet
                        | CollectionKind::HashMap
                        | CollectionKind::HashSet
                        | CollectionKind::VecDeque,
                        Some(_) | None,
                    ) => given_up,
                }
            }
            CollectionFunction::Index(_) => {
                let parts = match arguments.first().map(|map| map.ty.peel_references()) {
                    Some(Type::Std(_, parts)) => parts.as_slice(),
                    Some(_) | None => &[],
                };
                let key = self.key_argument(values.next(), arguments, parts, span)?;
                receiver.member("index").call(vec![key]).tried()
            }
            CollectionFunction::EntryKey(_) => receiver.member("key"),
            CollectionFunction::OrInsert(_) => {
                place(receiver.member("orInsert").call(values.collect()).tried())
            }
            CollectionFunction::OrInsertWith(_) => place(
                receiver
                    .member("orInsertWith")
                    .call(values.collect())
                    .tried(),
            ),
            CollectionFunction::OrInsertWithKey(_) => place(
                receiver
                    .member("orInsertWithKey")
                    .call(values.collect())
                    .tried(),
            ),
            CollectionFunction::OrDefault(_) => {
                let making = self.handed(call, StdTrait::Default, span)?;
                place(receiver.member("orDefault").call(vec![making]).tried())
            }
            CollectionFunction::AndModify(_) => {
                let name = if objects() {
                    "andModifyObject"
                } else {
                    "andModify"
                };
                receiver.member(name).call(values.collect()).tried()
            }
            CollectionFunction::InsertEntry(_)
            | CollectionFunction::OccupiedGet(_)
            | CollectionFunction::OccupiedGetMut(_)
            | CollectionFunction::OccupiedInsert(_)
            | CollectionFunction::OccupiedRemove(_)
            | CollectionFunction::OccupiedRemoveEntry(_)
            | CollectionFunction::VacantIntoKey(_) => {
                self.entry_variant_function(function, receiver, values.collect(), arguments, span)?
            }
            // A heap's guard: its greatest taken out, which a comparison that panics drops by the
            // heap's drop of its values, or sifted down.
            CollectionFunction::PeekMutPop => {
                let element = match arguments.first().map(|guard| guard.ty.peel_references()) {
                    Some(Type::Std(_, parts)) => parts.first(),
                    Some(_) | None => None,
                };
                let handed = match element {
                    Some(element) => self.glue_drop(element, span)?.into_iter().collect(),
                    None => Vec::new(),
                };
                receiver.member("pop").call(handed).tried()
            }
            CollectionFunction::PeekMutRefresh => {
                receiver.member("refresh").call(Vec::new()).tried()
            }
            CollectionFunction::CollectOption(_)
            | CollectionFunction::CollectResult(_)
            | CollectionFunction::ReverseNew
            | CollectionFunction::WrappingNew
            | CollectionFunction::SaturatingNew
            | CollectionFunction::AssertUnwindSafeNew => return unsupported(self),
        };
        self.dropping_owned_after_made(made, owned, output, span)
    }
}
