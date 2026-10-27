//! `BTreeMap`, `BTreeSet` and `BinaryHeap`: each is made with how its elements compare, and
//! each method is the runtime's.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::{ArgumentLayout, LayoutSite};
use rydshift_ir::std_item::collection::{CollectionFunction, CollectionKind};
use rydshift_ir::std_item::collection_method::{CollectionCall, CollectionOperation};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{
    Argument, Expression as SwiftExpression, Literal, Statement, Type as SwiftType,
};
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

    /// The layout a tree sorts the values it is built from by.
    pub(super) fn sort_layout(
        &self,
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Some(site) = layouts else {
            self.module.error(
                span,
                "rydshift: a tree built without the layout it sorts by",
            );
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
                    "a tree built in generic code, which is handed the layout it sorts by",
                );
            }
            None => {
                self.module.error(
                    span,
                    "rydshift: a tree built without the layout it sorts by",
                );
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
        let values = self.operands(arguments.iter(), out)?;
        if operation == CollectionOperation::New {
            let comparing = self.handed(call, ordered.comparing(), span)?;
            return Some(
                SwiftExpression::TypeName(self.ty(output, span)?)
                    .member("new")
                    .call(vec![comparing]),
            );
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
        let called =
            |name: &str, handed: Vec<SwiftExpression>| receiver.clone().member(name).call(handed);
        let keyed = |lowering: &Self, value: Option<SwiftExpression>| {
            lowering.key_argument(value, arguments, parts, span)
        };
        Some(match (ordered, operation) {
            (Ordered::Map | Ordered::Set | Ordered::Heap, CollectionOperation::Len) => {
                receiver.member("len")
            }
            (Ordered::Map | Ordered::Set | Ordered::Heap, CollectionOperation::IsEmpty) => {
                receiver.member("isEmpty")
            }
            (Ordered::Map | Ordered::Set, CollectionOperation::Clear) => {
                called("clear", Vec::new()).tried()
            }
            (Ordered::Heap, CollectionOperation::Clear) => called("clear", Vec::new()),
            (Ordered::Map | Ordered::Set | Ordered::Heap, CollectionOperation::Iter) => {
                called("iter", Vec::new())
            }
            (Ordered::Map, CollectionOperation::Keys) => called("keys", Vec::new()),
            (Ordered::Map, CollectionOperation::Values) => called("values", Vec::new()),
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
                called("get", vec![keyed(self, values.next())?]).tried()
            }
            (Ordered::Map, CollectionOperation::GetMut) => {
                let key = keyed(self, values.next())?;
                called(if objects { "get" } else { "getMut" }, vec![key]).tried()
            }
            (Ordered::Map, CollectionOperation::ContainsKey) => {
                called("containsKey", vec![keyed(self, values.next())?]).tried()
            }
            (Ordered::Set, CollectionOperation::Contains) => {
                called("contains", vec![keyed(self, values.next())?]).tried()
            }
            (Ordered::Map | Ordered::Set, CollectionOperation::Remove) => {
                called("remove", vec![keyed(self, values.next())?]).tried()
            }
            (Ordered::Map, CollectionOperation::RemoveEntry) => {
                called("removeEntry", vec![keyed(self, values.next())?]).tried()
            }
            (Ordered::Map, CollectionOperation::Entry) => called("entry", values.collect()).tried(),
            (Ordered::Map, CollectionOperation::Retain) => called(
                if objects { "retainObjects" } else { "retain" },
                values.collect(),
            )
            .tried(),
            (Ordered::Set | Ordered::Heap, CollectionOperation::Retain) => {
                called("retain", values.collect()).tried()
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
            (Ordered::Heap, CollectionOperation::Pop) => called("pop", Vec::new()).tried(),
            (Ordered::Heap, CollectionOperation::Peek) => called("peek", Vec::new()),
            (Ordered::Heap, CollectionOperation::Drain) => called("drain", Vec::new()),
            (Ordered::Heap, CollectionOperation::IntoSortedVec) => {
                called("intoSortedVec", Vec::new()).tried()
            }
            (Ordered::Heap, CollectionOperation::IntoVec) => called("intoVec", Vec::new()),
            (
                Ordered::Map | Ordered::Set | Ordered::Heap,
                CollectionOperation::New
                | CollectionOperation::WithCapacity
                | CollectionOperation::WithHasher
                | CollectionOperation::WithCapacityAndHasher
                | CollectionOperation::Capacity
                | CollectionOperation::Reserve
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
                | CollectionOperation::IntoSortedVec
                | CollectionOperation::IntoVec,
            ) => return unsupported(self),
        })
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
        let mut values = self.operands(arguments.iter(), out)?.into_iter();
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
        Some(match function {
            CollectionFunction::From(_) | CollectionFunction::Collect(_) => {
                let iterable = arguments.first().map(|iterable| &iterable.ty)?;
                let iterator = self.iterator_of(receiver, iterable, &call.proofs, span)?;
                self.gathered_collection(iterator, output, &call.proofs, call.layouts, span)?
            }
            CollectionFunction::IntoIter(_) => receiver.member("intoIter").call(Vec::new()),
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
            | CollectionFunction::VacantIntoKey(_)
            | CollectionFunction::CollectOption(_)
            | CollectionFunction::CollectResult(_)
            | CollectionFunction::ReverseNew => return unsupported(self),
        })
    }
}

impl Ordered {
    /// Which of the three `kind` is, where the dispatcher sent it here.
    fn of(kind: CollectionKind, lowering: &Lowering<'_, '_>, span: SpanId) -> Option<Ordered> {
        match kind {
            CollectionKind::BTreeMap => Some(Ordered::Map),
            CollectionKind::BTreeSet => Some(Ordered::Set),
            CollectionKind::BinaryHeap => Some(Ordered::Heap),
            CollectionKind::HashMap | CollectionKind::HashSet | CollectionKind::VecDeque => {
                lowering.module.error(
                    span,
                    "rydshift: an ordered collection's call of another collection",
                );
                None
            }
        }
    }
}
