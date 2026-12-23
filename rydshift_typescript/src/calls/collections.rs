//! Map, set, deque, and heap calls.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::TableGroup;
use rydshift_ir::call::Proof;
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::collection::{CollectionFunction, CollectionKind};
use rydshift_ir::std_item::iterator_type::{Owner, StdIterator};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::format::StdCall;
use super::super::runtime::RuntimeValue;
use super::super::runtime::cells::PeekMutMember;
use super::super::runtime::collection::CollectionMethod;
use super::super::runtime::iterator::IterMethod;
use super::super::types::boxed::boxed_mutable_reference;
use crate::index::CrateIndex;

mod proofs;

use proofs::collection_proofs;

impl<'a> TsCodegen<'_, 'a> {
    /// The glue a keyed collection `output` built from values drops the values with that an
    /// equal key or value replaces.
    fn replaced_glue(&self, kind: CollectionKind, output: &Type) -> Option<JsExpression<'a>> {
        let Type::Std(_, parts) = output.peel_references() else {
            return None;
        };
        match kind {
            CollectionKind::HashMap | CollectionKind::BTreeMap => {
                self.entry_glue(parts.first(), parts.get(1))
            }
            CollectionKind::HashSet | CollectionKind::BTreeSet => parts
                .first()
                .and_then(|element| self.drop_function(element)),
            // A heap drops what it holds when a comparison panics while it is built, and a heap,
            // a deque or a list what it gathered when the iterator panics.
            CollectionKind::BinaryHeap | CollectionKind::VecDeque | CollectionKind::LinkedList => {
                parts
                    .first()
                    .and_then(|element| self.drop_function(element))
            }
        }
    }

    /// The glue of what `collection`, of `kind`, holds: a map's keys and values, the elements
    /// of any other.
    fn collection_glue(&self, kind: CollectionKind, collection: &Type) -> Option<JsExpression<'a>> {
        let Type::Std(_, parts) = collection.peel_references() else {
            return None;
        };
        match kind {
            CollectionKind::HashMap | CollectionKind::BTreeMap => {
                self.entry_glue(parts.first(), parts.get(1))
            }
            CollectionKind::HashSet
            | CollectionKind::BTreeSet
            | CollectionKind::VecDeque
            | CollectionKind::BinaryHeap
            | CollectionKind::LinkedList => parts
                .first()
                .and_then(|element| self.drop_function(element)),
        }
    }

    /// The layout a map or a set of the tree sorts the values it is built from by, or the one a
    /// hash map grows by, with the group its table reads on the target.
    pub(crate) fn built_layout(
        &self,
        kind: CollectionKind,
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> Vec<JsExpression<'a>> {
        let missing = match kind {
            CollectionKind::BTreeMap | CollectionKind::BTreeSet => {
                "rydshift: a tree built without the layout it sorts by"
            }
            CollectionKind::HashMap | CollectionKind::HashSet => {
                "rydshift: a hash map built without the layout it grows by"
            }
            // A list has no room to grow.
            CollectionKind::LinkedList => return Vec::new(),
            // A deque or a heap grows by the layout of its elements where the call hands one.
            CollectionKind::VecDeque | CollectionKind::BinaryHeap => {
                return vec![
                    self.site_layouts(layouts, span)
                        .into_iter()
                        .next()
                        .unwrap_or_else(|| self.js.undefined()),
                ];
            }
        };
        let mut built = vec![match self.site_layouts(layouts, span).into_iter().next() {
            Some(layout) => layout,
            None => self.rejected(span, missing),
        }];
        if matches!(kind, CollectionKind::HashMap | CollectionKind::HashSet) {
            built.push(self.table_group());
        }
        built
    }

    /// What a collection is collected from, the first of `arguments`, as the runtime steps it.
    fn collected_iterator(
        &self,
        receiver: JsExpression<'a>,
        arguments: &[&Expression],
        impls: &[Proof],
        span: SpanId,
    ) -> JsExpression<'a> {
        match arguments.first() {
            Some(iterator) => self.stepped_iterator(receiver, &iterator.ty, impls, span),
            None => receiver,
        }
    }

    /// How the target's hash tables read their control bytes, which a hash map is built with.
    pub(crate) fn table_group(&self) -> JsExpression<'a> {
        self.runtime_member(
            RuntimeValue::HashMap,
            table_group_member(self.krate.table_group),
        )
    }

    /// `From` of the collection `output`, of the `kind`: `value`, an array or a vector, built
    /// with the records among `impls` and the layout at `layouts`.
    pub(crate) fn collection_from(
        &self,
        kind: CollectionKind,
        value: JsExpression<'a>,
        impls: &[Proof],
        layouts: Option<LayoutSite>,
        output: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let mut values = vec![value];
        for bound in collection_proofs(CollectionFunction::From(kind), impls) {
            values.extend(self.trait_record(bound, span));
        }
        values.extend(self.built_layout(kind, layouts, span));
        // A deque made from a vector or an array, and a list from an array, drop nothing.
        if !matches!(kind, CollectionKind::VecDeque | CollectionKind::LinkedList) {
            values.extend(self.replaced_glue(kind, output));
        }
        let made = self.runtime_member(collection_namespace(kind), CollectionMethod::From.as_str());
        // The records of a reference that keeps its place take the value too, so what the
        // collection holds is written.
        let (held, count): (&[Type], usize) = match (output, kind) {
            (Type::Std(_, parts), CollectionKind::HashMap | CollectionKind::BTreeMap) => {
                (parts.as_slice(), 2)
            }
            (Type::Std(_, parts), CollectionKind::HashSet | CollectionKind::BTreeSet) => {
                (parts.as_slice(), 1)
            }
            _ => (&[], 0),
        };
        let types = if held.iter().any(|part| self.addressed_reference(part)) {
            held.iter()
                .take(count)
                .map(|part| self.compile_type(part))
                .collect()
        } else {
            Vec::new()
        };
        self.js.call_typed(made, types, values)
    }

    pub(crate) fn collection_call(
        &self,
        function: CollectionFunction,
        call: StdCall<'_>,
        arguments: &[&Expression],
        output: &Type,
        span: SpanId,
        values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let StdCall { impls, layouts, .. } = call;
        let mut values: Vec<JsExpression<'a>> = values.collect();
        let (kind, method) = match function {
            CollectionFunction::Collect(collected) => {
                let Some(receiver) = values.into_iter().next() else {
                    return self
                        .rejected(span, "rydshift: collection conversion without a receiver");
                };
                let receiver = self.collected_iterator(receiver, arguments, impls, span);
                let method = match collected {
                    CollectionKind::HashMap => IterMethod::CollectHashMap,
                    CollectionKind::HashSet => IterMethod::CollectHashSet,
                    CollectionKind::BTreeMap => IterMethod::CollectBTreeMap,
                    CollectionKind::BTreeSet => IterMethod::CollectBTreeSet,
                    CollectionKind::VecDeque => IterMethod::CollectVecDeque,
                    CollectionKind::BinaryHeap => IterMethod::CollectBinaryHeap,
                    CollectionKind::LinkedList => IterMethod::CollectLinkedList,
                };
                let records: Vec<_> = collection_proofs(function, impls)
                    .into_iter()
                    .filter_map(|bound| self.trait_record(bound, span))
                    .collect();
                let layout = self.built_layout(collected, layouts, span);
                let glue = self.replaced_glue(collected, output);
                return self.js.call(
                    self.runtime_member(RuntimeValue::Iter, method.as_str()),
                    std::iter::once(receiver)
                        .chain(records)
                        .chain(layout)
                        .chain(glue),
                );
            }
            CollectionFunction::CollectOption(collected)
            | CollectionFunction::CollectResult(collected) => {
                let Some(receiver) = values.into_iter().next() else {
                    return self
                        .rejected(span, "rydshift: collection conversion without a receiver");
                };
                let receiver = self.collected_iterator(receiver, arguments, impls, span);
                let option = matches!(function, CollectionFunction::CollectOption(_));
                let records: Vec<_> =
                    collection_proofs(CollectionFunction::Collect(collected), impls)
                        .into_iter()
                        .filter_map(|bound| self.trait_record(bound, span))
                        .collect();
                let layout = self.built_layout(collected, layouts, span);
                // What was gathered is dropped when an item stops the collection.
                let glue = match output.peel_references() {
                    Type::Std(_, parts) => parts
                        .first()
                        .and_then(|collection| self.collection_glue(collected, collection)),
                    _ => None,
                };
                return self.js.call(
                    self.runtime_member(
                        RuntimeValue::Iter,
                        fallible_collect(collected, option).as_str(),
                    ),
                    std::iter::once(receiver)
                        .chain(records)
                        .chain(layout)
                        .chain(glue),
                );
            }
            CollectionFunction::ReverseNew => {
                return self.js.call(
                    self.runtime_member(RuntimeValue::Reverse, CollectionMethod::New.as_str()),
                    values,
                );
            }
            CollectionFunction::AssertUnwindSafeNew => {
                return self.js.call(
                    self.runtime_member(
                        RuntimeValue::AssertUnwindSafe,
                        CollectionMethod::New.as_str(),
                    ),
                    values,
                );
            }
            // A heap's guard: its greatest taken out, which a comparison that panics drops by the
            // element's glue, or sifted down while the guard lives.
            CollectionFunction::PeekMutPop => {
                let element = match arguments.first().map(|guard| guard.ty.peel_references()) {
                    Some(Type::Std(StdType::PeekMut, parts)) => parts.first(),
                    Some(_) | None => None,
                };
                values.extend(element.and_then(|element| self.drop_function(element)));
                return self.js.call(
                    self.runtime_member(RuntimeValue::PeekMut, PeekMutMember::Pop.as_str()),
                    values,
                );
            }
            CollectionFunction::PeekMutRefresh => {
                return self.js.call(
                    self.runtime_member(RuntimeValue::PeekMut, PeekMutMember::Refresh.as_str()),
                    values,
                );
            }
            // Each is the integer it holds.
            CollectionFunction::WrappingNew | CollectionFunction::SaturatingNew => {
                return match values.into_iter().next() {
                    Some(value) => value,
                    None => self.rejected(
                        span,
                        "rydshift: a wrapper of an integer without the integer it holds",
                    ),
                };
            }
            CollectionFunction::From(kind) => {
                let Some(value) = values.into_iter().next() else {
                    return self
                        .rejected(span, "rydshift: collection conversion without a receiver");
                };
                return self.collection_from(kind, value, impls, layouts, output, span);
            }
            // A map by value drops what it still holds as it drops.
            CollectionFunction::IntoIter(
                kind @ (CollectionKind::HashMap | CollectionKind::BTreeMap),
            ) if arguments
                .first()
                .is_some_and(|held| !matches!(held.ty, Type::Reference { .. })) =>
            {
                if let Some(table) = arguments.first() {
                    values.extend(self.map_by_value_glue(kind, &table.ty));
                }
                (kind, CollectionMethod::IntoIter)
            }
            // A deque, a heap or a list by value gives up an iterator that holds its elements.
            CollectionFunction::IntoIter(
                kind @ (CollectionKind::VecDeque
                | CollectionKind::BinaryHeap
                | CollectionKind::LinkedList),
            ) if matches!(
                output,
                Type::Std(StdType::Iterated(StdIterator::Owning(owner)), _)
                    if (*owner == Owner::VecDeque && kind == CollectionKind::VecDeque)
                        || (*owner == Owner::BinaryHeap && kind == CollectionKind::BinaryHeap)
                        || (*owner == Owner::LinkedList && kind == CollectionKind::LinkedList)
            ) =>
            {
                values.extend(
                    output
                        .iterator_item()
                        .and_then(|item| self.drop_function(item)),
                );
                (kind, CollectionMethod::IntoIter)
            }
            CollectionFunction::IntoIter(
                kind @ (CollectionKind::HashMap
                | CollectionKind::BTreeMap
                | CollectionKind::VecDeque
                | CollectionKind::LinkedList),
            ) if arguments
                .first()
                .is_some_and(|held| matches!(held.ty, Type::Reference { mutable: true, .. })) =>
            {
                (kind, CollectionMethod::IterMut)
            }
            CollectionFunction::IntoIter(kind) => match arguments
                .first()
                .and_then(|table| self.hasher_state_glue(kind, &table.ty))
            {
                // Turning a hash map or set into an iterator drops what made its hashers.
                Some(glue) => {
                    values.push(glue);
                    (kind, CollectionMethod::IntoIter)
                }
                None => (kind, CollectionMethod::Iter),
            },
            // A deque reads the position it is indexed at as the program holds it.
            CollectionFunction::Index(kind) => {
                values = self.indexed_operands(std::mem::take(&mut values), arguments);
                values = self.borrowed_keys(values, arguments);
                (kind, CollectionMethod::Index)
            }
            CollectionFunction::OrInsert(kind) => {
                values.extend(self.entry_value_glue(arguments));
                (
                    kind,
                    if boxed_output(output, self.index) {
                        CollectionMethod::OrInsert
                    } else {
                        CollectionMethod::OrInsertValue
                    },
                )
            }
            CollectionFunction::AndModify(kind) => (
                kind,
                if boxed_entry_output(output, self.index) {
                    CollectionMethod::AndModify
                } else {
                    CollectionMethod::AndModifyValue
                },
            ),
            CollectionFunction::OrDefault(kind) => {
                values.extend(
                    impls
                        .first()
                        .and_then(|bound| self.trait_record(bound, span)),
                );
                (
                    kind,
                    if boxed_output(output, self.index) {
                        CollectionMethod::OrDefault
                    } else {
                        CollectionMethod::OrDefaultValue
                    },
                )
            }
            CollectionFunction::OrInsertWith(kind) => (
                kind,
                if boxed_output(output, self.index) {
                    CollectionMethod::OrInsertWith
                } else {
                    CollectionMethod::OrInsertWithValue
                },
            ),
            CollectionFunction::OrInsertWithKey(kind) => (
                kind,
                if boxed_output(output, self.index) {
                    CollectionMethod::OrInsertWithKey
                } else {
                    CollectionMethod::OrInsertWithKeyValue
                },
            ),
            CollectionFunction::EntryKey(kind) => (kind, CollectionMethod::EntryKey),
            CollectionFunction::OccupiedGet(kind) => (kind, CollectionMethod::OccupiedGet),
            // A value the program can only change through a box is given in one; any other is
            // its own place.
            CollectionFunction::OccupiedGetMut(kind) => (
                kind,
                if boxed_output(output, self.index) {
                    CollectionMethod::OccupiedGetMut
                } else {
                    CollectionMethod::OccupiedGet
                },
            ),
            CollectionFunction::OccupiedInsert(kind) => (kind, CollectionMethod::OccupiedInsert),
            CollectionFunction::OccupiedRemove(kind) => {
                values.extend(self.entry_key_glue(arguments));
                (kind, CollectionMethod::OccupiedRemove)
            }
            CollectionFunction::OccupiedRemoveEntry(kind) => {
                (kind, CollectionMethod::OccupiedRemoveEntry)
            }
            CollectionFunction::VacantIntoKey(kind) => (kind, CollectionMethod::VacantIntoKey),
            CollectionFunction::InsertEntry(kind) => {
                values.extend(self.entry_value_glue(arguments));
                (kind, CollectionMethod::InsertEntry)
            }
        };
        self.js.call(
            self.runtime_member(collection_namespace(kind), method.as_str()),
            values,
        )
    }
}

fn boxed_output(output: &Type, index: &CrateIndex<'_>) -> bool {
    matches!(output, Type::Reference { pointee, .. } if boxed_mutable_reference(pointee, index))
}

/// Whether `and_modify` of an entry `output` is of hands its closure a reference object: where
/// the closure's `&mut V` is one, as it is not of a value changed in place through itself.
fn boxed_entry_output(output: &Type, index: &CrateIndex<'_>) -> bool {
    let Type::Std(StdType::HashEntry(_) | StdType::BTreeEntry(_), parts) = output.peel_references()
    else {
        return true;
    };
    parts
        .get(1)
        .is_some_and(|value| boxed_mutable_reference(value, index))
}

/// The runtime's constant for a group of control bytes.
const fn table_group_member(group: TableGroup) -> &'static str {
    match group {
        TableGroup::Wide => "WIDE",
        TableGroup::Neon => "NEON",
        TableGroup::Generic => "GENERIC",
        TableGroup::GenericNarrow => "GENERIC_NARROW",
    }
}

pub(crate) fn collection_namespace(kind: CollectionKind) -> RuntimeValue {
    match kind {
        CollectionKind::HashMap => RuntimeValue::HashMap,
        CollectionKind::HashSet => RuntimeValue::HashSet,
        CollectionKind::BTreeMap => RuntimeValue::BTreeMap,
        CollectionKind::BTreeSet => RuntimeValue::BTreeSet,
        CollectionKind::VecDeque => RuntimeValue::VecDeque,
        CollectionKind::BinaryHeap => RuntimeValue::BinaryHeap,
        CollectionKind::LinkedList => RuntimeValue::LinkedList,
    }
}

/// The runtime function that gathers into `Option<C>` (`option`) or `Result<C, E>`, for a `C`
/// of `kind`.
fn fallible_collect(kind: CollectionKind, option: bool) -> IterMethod {
    match (kind, option) {
        (CollectionKind::HashMap, true) => IterMethod::CollectOptionHashMap,
        (CollectionKind::HashSet, true) => IterMethod::CollectOptionHashSet,
        (CollectionKind::BTreeMap, true) => IterMethod::CollectOptionBTreeMap,
        (CollectionKind::BTreeSet, true) => IterMethod::CollectOptionBTreeSet,
        (CollectionKind::VecDeque, true) => IterMethod::CollectOptionVecDeque,
        (CollectionKind::BinaryHeap, true) => IterMethod::CollectOptionBinaryHeap,
        (CollectionKind::LinkedList, true) => IterMethod::CollectOptionLinkedList,
        (CollectionKind::HashMap, false) => IterMethod::CollectResultHashMap,
        (CollectionKind::HashSet, false) => IterMethod::CollectResultHashSet,
        (CollectionKind::BTreeMap, false) => IterMethod::CollectResultBTreeMap,
        (CollectionKind::BTreeSet, false) => IterMethod::CollectResultBTreeSet,
        (CollectionKind::VecDeque, false) => IterMethod::CollectResultVecDeque,
        (CollectionKind::BinaryHeap, false) => IterMethod::CollectResultBinaryHeap,
        (CollectionKind::LinkedList, false) => IterMethod::CollectResultLinkedList,
    }
}
