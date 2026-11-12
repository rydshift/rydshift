//! Methods of maps, sets, deques and heaps by collection and operation.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::cmp::CmpFunction;
use rydshift_ir::std_item::collection::{CollectionFunction, CollectionKind};
use rydshift_ir::std_item::collection_method::{CollectionCall, CollectionOperation};
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::option_result::OptionResultFunction;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::unwind::UnwindFunction;
use rydshift_ir::std_item::{StdItem, StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::collection_method::{EntryGlue, ValueMember, collection_member};
use super::super::runtime::ordering::TraitRecordMember;
use super::super::types::boxed_mutable_reference;
use super::iterator_functions::hands_item_glue;
use super::vec::hands_element_glue;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn collection_method(
        &self,
        call: CollectionCall,
        impls: &[Proof],
        layouts: Option<LayoutSite>,
        arguments: &[&Expression],
        mut values: Vec<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let namespace = match call.kind {
            CollectionKind::HashMap => RuntimeValue::HashMap,
            CollectionKind::HashSet => RuntimeValue::HashSet,
            CollectionKind::BTreeMap => RuntimeValue::BTreeMap,
            CollectionKind::BTreeSet => RuntimeValue::BTreeSet,
            CollectionKind::VecDeque => RuntimeValue::VecDeque,
            CollectionKind::BinaryHeap => RuntimeValue::BinaryHeap,
        };
        let operation = call.operation;
        let hash_table = matches!(call.kind, CollectionKind::HashMap | CollectionKind::HashSet);
        // A deque's and a heap's room follow `RawVec`'s growth by the layout of their elements,
        // which the call that makes one hands.
        let rooms = matches!(
            call.kind,
            CollectionKind::VecDeque | CollectionKind::BinaryHeap
        ) && matches!(
            operation,
            CollectionOperation::New
                | CollectionOperation::WithCapacity
                | CollectionOperation::Reserve
                | CollectionOperation::ReserveExact
                | CollectionOperation::TryReserve
                | CollectionOperation::TryReserveExact
        );
        // A collection is built with the records its keys or elements hash and compare by.
        if matches!(
            operation,
            CollectionOperation::New
                | CollectionOperation::WithCapacity
                | CollectionOperation::WithHasher
                | CollectionOperation::WithCapacityAndHasher
                | CollectionOperation::From
        ) {
            values.extend(
                impls
                    .iter()
                    .filter_map(|proof| self.trait_record(proof, span)),
            );
            // An empty hash map grows by the size of its entries, in groups of the target's, and
            // a deque or a heap made with room is refused room as a vector is.
            if operation != CollectionOperation::From && hash_table {
                values.extend(self.site_layouts(layouts, span));
                values.push(self.table_group());
            } else if rooms {
                values.extend(self.site_layouts(layouts, span));
            }
            let member = collection_member(operation);
            return js.call(self.runtime_member(namespace, member), values);
        }
        let borrowed_query = matches!(
            operation,
            CollectionOperation::Get
                | CollectionOperation::GetMut
                | CollectionOperation::Remove
                | CollectionOperation::RemoveEntry
                | CollectionOperation::Contains
                | CollectionOperation::ContainsKey
        ) && matches!(
            call.kind,
            CollectionKind::HashMap
                | CollectionKind::HashSet
                | CollectionKind::BTreeMap
                | CollectionKind::BTreeSet
        );
        let mut values = if borrowed_query {
            values
        } else {
            self.borrowed_keys(values, arguments)
        };
        let ordered = matches!(
            call.kind,
            CollectionKind::BTreeMap | CollectionKind::BTreeSet
        );
        let parts: &[Type] = match arguments
            .first()
            .map(|receiver| receiver.ty.peel_references())
        {
            Some(Type::Std(_, parts)) => parts,
            Some(_) | None => &[],
        };
        let (first, second) = (parts.first(), parts.get(1));
        let map = matches!(
            call.kind,
            CollectionKind::HashMap | CollectionKind::BTreeMap
        );
        // Values that are objects are handed out themselves, not through a reference object.
        let direct_values = if map { second } else { first }
            .is_some_and(|value| !boxed_mutable_reference(value, self.index));
        let value_member = if map && operation == CollectionOperation::GetMut {
            Some(ValueMember::Get)
        } else if map && operation == CollectionOperation::GetOrInsertWith {
            Some(ValueMember::GetOrInsertWith)
        } else if map && operation == CollectionOperation::ValuesMut {
            Some(ValueMember::ValuesMut)
        } else if map && operation == CollectionOperation::Retain {
            Some(ValueMember::Retain)
        } else if (map || call.kind == CollectionKind::VecDeque)
            && operation == CollectionOperation::IterMut
        {
            Some(ValueMember::IterMut)
        } else {
            None
        };
        let member = match value_member {
            Some(member) if direct_values => member.as_str(),
            Some(_) | None => collection_member(operation),
        };
        let member = if borrowed_query {
            match member {
                "get" => "getBorrowed",
                "getMut" => "getMutBorrowed",
                "remove" => "removeBorrowed",
                "removeEntry" => "removeEntryBorrowed",
                "contains" => "containsBorrowed",
                "containsKey" => "containsKeyBorrowed",
                other => other,
            }
        } else {
            member
        };
        let takes_range = operation == CollectionOperation::Range
            || (operation == CollectionOperation::Drain && call.kind == CollectionKind::VecDeque);
        if takes_range
            && !arguments.get(1).is_some_and(|range| {
                matches!(
                    range.ty,
                    Type::Std(
                        StdType::Range
                            | StdType::RangeInclusive
                            | StdType::RangeFrom
                            | StdType::RangeTo
                            | StdType::RangeToInclusive
                            | StdType::RangeFull
                            | StdType::RangeView,
                        _
                    )
                )
            })
        {
            return self.rejected(
                span,
                "rydshift: this method takes a standard range value; other range bounds are not translated",
            );
        }
        // A range of a tree compares its bounds by the records of what they are of: their order,
        // then their equality.
        if ordered && operation == CollectionOperation::Range {
            let object_text_range = self.holds_string_objects()
                && matches!(first, Some(Type::Std(StdType::String, _)))
                && arguments.get(1).is_some_and(|range| {
                    matches!(
                        range.ty.peel_references(),
                        Type::Std(_, range_parts) if range_parts.first() == Some(&Type::Str)
                    )
                });
            let records = if object_text_range {
                first.and_then(|key| {
                    self.fixed_trait_record(TraitRecordMember::PartialOrd, key)
                        .zip(self.fixed_trait_record(TraitRecordMember::PartialEq, key))
                })
            } else {
                impls
                    .first()
                    .and_then(|proof| self.trait_record(proof, span))
                    .zip(
                        impls
                            .get(1)
                            .and_then(|proof| self.trait_record(proof, span)),
                    )
            };
            let Some((order, equal)) = records else {
                return self.rejected(span, "rydshift: a range of a tree without its record");
            };
            values.push(order);
            values.push(equal);
        }
        if call.kind == CollectionKind::VecDeque && operation == CollectionOperation::Contains {
            let Some(record) = impls
                .first()
                .and_then(|proof| self.trait_record(proof, span))
            else {
                return self.rejected(span, "rydshift: VecDeque::contains without its record");
            };
            values.push(record);
        }
        if borrowed_query {
            let wanted: &[StdTrait] = if hash_table {
                &[
                    StdTrait::View(ViewTrait::Borrow),
                    StdTrait::Hash,
                    StdTrait::PartialEq,
                    StdTrait::BuildHasher,
                ]
            } else {
                &[StdTrait::View(ViewTrait::Borrow), StdTrait::Ord]
            };
            for trait_id in wanted {
                let Some(record) = impls
                    .iter()
                    .find(|proof| proof.trait_ref.trait_id == TraitId::Std(*trait_id))
                    .and_then(|proof| self.trait_record(proof, span))
                else {
                    return self.rejected(
                        span,
                        "rydshift: a borrowed collection query without its trait record",
                    );
                };
                values.push(record);
            }
        }
        // The runtime drops what a method removes with the glue it is handed.
        let glue = |ty: Option<&Type>| ty.and_then(|ty| self.drop_function(ty));
        let entry_glue = || self.entry_glue(first, second);
        // A hash map that makes room may move its entries, and drops those a hash that panics
        // leaves unplaced.
        let removes_entries = matches!(
            operation,
            CollectionOperation::Clear
                | CollectionOperation::Retain
                | CollectionOperation::Extend
                | CollectionOperation::Append
                | CollectionOperation::Reserve
                | CollectionOperation::ReserveExact
                | CollectionOperation::TryReserve
                | CollectionOperation::TryReserveExact
        );
        match call.kind {
            CollectionKind::HashMap | CollectionKind::BTreeMap => {
                // An insert drops the key of an occupied entry, and both when a comparison
                // panics; a removal drops the key it takes out; an entry the key it is given.
                // A hash map's entry makes room, which drops the entries a hash that panics
                // leaves unplaced.
                let hashed_entry =
                    call.kind == CollectionKind::HashMap && operation == CollectionOperation::Entry;
                if hashed_entry
                    || matches!(
                        operation,
                        CollectionOperation::Insert | CollectionOperation::Remove
                    )
                {
                    values.extend(entry_glue());
                } else if operation == CollectionOperation::Entry {
                    values.extend(glue(first));
                } else if matches!(
                    operation,
                    CollectionOperation::IntoKeys | CollectionOperation::IntoValues
                ) {
                    if let Some(table) = arguments.first() {
                        values.extend(self.map_by_value_glue(call.kind, &table.ty));
                    }
                } else if operation == CollectionOperation::Drain {
                    if let (Some(key), Some(value)) = (first, second) {
                        let entry = Type::Tuple(vec![key.clone(), value.clone()]);
                        values.extend(self.drop_function(&entry));
                    }
                } else if removes_entries {
                    values.extend(entry_glue());
                }
            }
            CollectionKind::HashSet | CollectionKind::BTreeSet => {
                // A tree set's `get_or_insert_with` compares the value made with the one
                // sought, and drops it where they differ.
                if call.kind == CollectionKind::BTreeSet
                    && operation == CollectionOperation::GetOrInsertWith
                {
                    let Some(equal) = impls
                        .iter()
                        .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::PartialEq))
                        .and_then(|proof| self.trait_record(proof, span))
                    else {
                        return self.rejected(
                            span,
                            "rydshift: a borrowed collection query without its trait record",
                        );
                    };
                    values.push(equal);
                    values.extend(glue(first));
                } else if removes_entries
                    || matches!(
                        operation,
                        CollectionOperation::Insert
                            | CollectionOperation::Remove
                            | CollectionOperation::Drain
                    )
                {
                    values.extend(glue(first));
                }
            }
            CollectionKind::VecDeque | CollectionKind::BinaryHeap => {
                if rooms {
                    values.extend(self.site_layouts(layouts, span));
                }
                // A heap's pop drops the greatest, and `into_sorted_vec` the heap, when a
                // comparison panics.
                let heap_drops = call.kind == CollectionKind::BinaryHeap
                    && matches!(
                        operation,
                        CollectionOperation::Pop | CollectionOperation::IntoSortedVec
                    );
                if heap_drops
                    || matches!(
                        operation,
                        CollectionOperation::Clear
                            | CollectionOperation::Truncate
                            | CollectionOperation::Drain
                            | CollectionOperation::Retain
                    )
                {
                    values.extend(glue(first));
                }
            }
        }
        js.call(self.runtime_member(namespace, member), values)
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The glue of a map's keys and values, for the entries the runtime drops. `None` when
    /// neither has any.
    pub(crate) fn entry_glue(
        &self,
        key: Option<&Type>,
        value: Option<&Type>,
    ) -> Option<JsExpression<'a>> {
        let fields: Vec<(String, JsExpression<'a>)> =
            [(EntryGlue::Key, key), (EntryGlue::Value, value)]
                .into_iter()
                .filter_map(|(part, ty)| {
                    Some((part.as_str().to_string(), self.drop_function(ty?)?))
                })
                .collect();
        (!fields.is_empty()).then(|| self.js.object(fields))
    }
}

/// Whether the runtime is handed the drop glue of what this function drops. A keyed collection
/// is not for the entries it is built from.
pub(crate) fn hands_drop_glue(item: StdItem) -> bool {
    match item {
        StdItem::CollectionMethod(call) => {
            !(call.keyed() && call.operation == CollectionOperation::From)
        }
        // The payload an insert replaces is dropped with the glue it is handed.
        StdItem::OptionResult(function) => matches!(
            function,
            OptionResultFunction::OptionInsert
                | OptionResultFunction::OptionGetOrInsert
                | OptionResultFunction::OptionIntoIter
                | OptionResultFunction::ResultIntoIter
        ),
        StdItem::Vec(function) => hands_element_glue(function),
        // The value a `repeat_n` holds is dropped with the glue it is handed too.
        StdItem::Iter(function) => {
            hands_item_glue(function)
                || matches!(function, IterFunction::Repeat | IterFunction::RepeatN)
        }
        // A collection built from values drops the ones a later one replaces, an entry the
        // value it does not keep, and a map by value what it still holds.
        StdItem::Collection(function) => matches!(
            function,
            CollectionFunction::From(_)
                | CollectionFunction::IntoIter(CollectionKind::HashMap | CollectionKind::BTreeMap)
                | CollectionFunction::Collect(_)
                | CollectionFunction::CollectOption(_)
                | CollectionFunction::CollectResult(_)
                | CollectionFunction::OrInsert(_)
                | CollectionFunction::InsertEntry(_)
                | CollectionFunction::OccupiedRemove(_)
        ),
        // The value an ordered choice does not give back is dropped with the glue it is handed.
        StdItem::Cmp(function) => matches!(
            function,
            CmpFunction::Max
                | CmpFunction::Min
                | CmpFunction::MaxMethod
                | CmpFunction::MinMethod
                | CmpFunction::Clamp
        ),
        // A hook `set_hook` replaces is a closure, which drops what it owns through the
        // runtime's own record of it.
        StdItem::Unwind(function) => function == UnwindFunction::SetHook,
        StdItem::Thread(function) => {
            function == rydshift_ir::std_item::thread::ThreadFunction::LocalKeySet
        }
        StdItem::Library(function) => matches!(
            function,
            LibraryFunction::CmpMaxBy
                | LibraryFunction::CmpMinBy
                | LibraryFunction::CmpMaxByKey
                | LibraryFunction::CmpMinByKey
                | LibraryFunction::SliceFillWith
        ),
        StdItem::Cell(function) => function == rydshift_ir::std_item::cell::CellFunction::CellSet,
        StdItem::Clone(rydshift_ir::std_item::clone::CloneFunction::CloneFrom) => true,
        StdItem::Io(_)
        | StdItem::Any(_)
        | StdItem::Char(_)
        | StdItem::Clone(
            rydshift_ir::std_item::clone::CloneFunction::Clone
            | rydshift_ir::std_item::clone::CloneFunction::Default,
        )
        | StdItem::Duration(_)
        | StdItem::Fmt(_)
        | StdItem::Future(_)
        | StdItem::Hint(_)
        | StdItem::Layout(_)
        | StdItem::Mem(_)
        | StdItem::Num(_)
        | StdItem::Ops(_)
        | StdItem::Panic(_)
        | StdItem::Range(_)
        | StdItem::Slice(_)
        | StdItem::String(_)
        | StdItem::Sync(_)
        | StdItem::Atomic(_) => false,
    }
}
