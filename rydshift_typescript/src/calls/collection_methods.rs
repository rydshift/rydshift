//! Methods of maps, sets, deques and heaps by collection and operation.

use oxc_ast::ast::Expression as JsExpression;
use oxc_span::SPAN;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::collection_method::{CollectionCall, CollectionOperation, DequeBound};
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Type, Tys};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::collection_method::{EntryGlue, ValueMember, collection_member};
use super::super::runtime::trait_records::TraitRecordMember;
use super::deque_members::deque_object_member;
use super::placed_getters::collection_namespace;

impl<'a> TsCodegen<'_, 'a> {
    /// `called`, what a call of `item` makes as `output`, of the type it makes where nothing it is
    /// given says what that holds: what a call given `nothing`, such as `Vec::new()`, makes, and a
    /// collection of references whose places the crate keeps, which its records take either way.
    pub(crate) fn made_typed(
        &self,
        called: JsExpression<'a>,
        item: StdItem,
        nothing: bool,
        output: &Type,
    ) -> JsExpression<'a> {
        let Type::Std(_, parts) = output else {
            return called;
        };
        let empty = matches!(item, StdItem::CollectionMethod(call) if matches!(
            call.operation,
            CollectionOperation::New
                | CollectionOperation::WithCapacity
                | CollectionOperation::WithHasher
                | CollectionOperation::WithCapacityAndHasher
        ));
        if empty
            && parts
                .first()
                .is_some_and(|key| self.addressed_reference(key))
        {
            return self.js.as_type(called, self.compile_type(output));
        }
        if !nothing || parts.is_empty() {
            return called;
        }
        JsExpression::new_ts_satisfies_expression(SPAN, called, self.compile_type(output), &self.js)
    }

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
        let namespace = collection_namespace(call.kind);
        let operation = call.operation;
        // A list lends and compares its elements as a deque does.
        let sequence = matches!(
            call.kind,
            CollectionKind::VecDeque | CollectionKind::LinkedList
        );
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
                | CollectionOperation::GetKeyValue
                | CollectionOperation::GetMut
                | CollectionOperation::GetDisjointMut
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
        if operation == CollectionOperation::GetDisjointMut
            && let (Some(keys), Some(held)) = (arguments.get(1), values.get_mut(1))
            && let Type::Array { element, .. } = keys.ty.peel_references()
            && self.addressed_reference(element)
        {
            // Each key is looked up by its value, wherever it lies.
            let places = std::mem::replace(held, js.null());
            *held = js.call(self.runtime_member(RuntimeValue::Ptr, "valuesOf"), [places]);
        }
        let mut values = if borrowed_query {
            values
        } else {
            self.borrowed_keys(values, arguments)
        };
        let ordered = matches!(
            call.kind,
            CollectionKind::BTreeMap | CollectionKind::BTreeSet
        );
        let parts: &[Type] = if let Some(Type::Std(_, parts)) = arguments
            .first()
            .map(|receiver| receiver.ty.peel_references())
        {
            parts
        } else {
            &[]
        };
        let (first, second) = (parts.first(), parts.get(1));
        let map = matches!(
            call.kind,
            CollectionKind::HashMap | CollectionKind::BTreeMap
        );
        // Values that are objects are handed out themselves, not through a reference object.
        let direct_values = if map { second } else { first }
            .is_some_and(|value| !self.lends_place(value));
        let value_member = if map && operation == CollectionOperation::GetMut {
            Some(ValueMember::Get)
        } else if map && operation == CollectionOperation::GetDisjointMut {
            Some(ValueMember::GetDisjoint)
        } else if map && operation == CollectionOperation::GetOrInsertWith {
            Some(ValueMember::GetOrInsertWith)
        } else if map && operation == CollectionOperation::ValuesMut {
            Some(ValueMember::ValuesMut)
        } else if map && operation == CollectionOperation::Retain {
            Some(ValueMember::Retain)
        } else if map && operation == CollectionOperation::RangeMut {
            Some(ValueMember::RangeMut)
        } else if map && operation == CollectionOperation::ExtractIf {
            Some(ValueMember::ExtractIf)
        } else if (map || sequence) && operation == CollectionOperation::IterMut {
            Some(ValueMember::IterMut)
        } else {
            None
        };
        // A `&mut` of a deque's or a list's element that is an object is the element.
        let deque_value_member = (sequence && direct_values)
            .then(|| deque_object_member(operation))
            .flatten();
        let member = match (value_member, deque_value_member) {
            (_, Some(member)) => member,
            (Some(member), None) if direct_values => member.as_str(),
            // A list's `retain` lends each element mutably: one held as a value through a
            // reference object.
            (None, None)
                if call.kind == CollectionKind::LinkedList
                    && operation == CollectionOperation::Retain
                    && !direct_values =>
            {
                collection_member(CollectionOperation::RetainMut)
            }
            (Some(_) | None, None) => collection_member(operation),
        };
        let member = if borrowed_query {
            match member {
                "get" => "getBorrowed",
                "getKeyValue" => "getKeyValueBorrowed",
                "getMut" => "getMutBorrowed",
                "getDisjointMut" => "getDisjointMutBorrowed",
                "getDisjointMutValue" => "getDisjointBorrowed",
                "remove" => "removeBorrowed",
                "removeEntry" => "removeEntryBorrowed",
                "contains" => "containsBorrowed",
                "containsKey" => "containsKeyBorrowed",
                other => other,
            }
        } else {
            member
        };
        let takes_range = matches!(
            operation,
            CollectionOperation::Range | CollectionOperation::RangeMut
        ) || (operation == CollectionOperation::Drain
            && call.kind == CollectionKind::VecDeque)
            || (operation == CollectionOperation::ExtractIf && ordered);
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
        if ordered
            && matches!(
                operation,
                CollectionOperation::Range | CollectionOperation::RangeMut
            )
        {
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
        // A tree's `extract_if` checks each key against its range's end by the keys' order, and
        // holds the range it is given until it is dropped, after its closure.
        if ordered && operation == CollectionOperation::ExtractIf {
            let Some(order) = impls
                .first()
                .and_then(|proof| self.trait_record(proof, span))
            else {
                return self.rejected(span, "rydshift: a tree's `extract_if` without its record");
            };
            values.push(order);
            values.extend(
                arguments
                    .get(1)
                    .filter(|range| !matches!(range.ty, Type::Reference { .. }))
                    .and_then(|range| self.drop_function(&range.ty)),
            );
        }
        // A deque compares by the record of its elements' `PartialEq`, clones by their `Clone`,
        // and searches by the `Ord` of what is sought or of each key, which it drops once
        // compared.
        if sequence && let Some(bound) = operation.deque_bound() {
            let Some(proof) = impls.first() else {
                return self.rejected(span, "rydshift: a method of a deque without its record");
            };
            let Some(record) = self.trait_record(proof, span) else {
                return js.undefined();
            };
            values.push(record);
            if bound == DequeBound::KeyOrder {
                values.extend(self.drop_function(&proof.trait_ref.self_ty));
            }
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
                        let entry = Type::Tuple(Tys::new(vec![key.clone(), value.clone()]));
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
                            | CollectionOperation::RetainMut
                            | CollectionOperation::Resize
                            | CollectionOperation::ResizeWith
                    )
                {
                    values.extend(glue(first));
                }
            }
            // A list drops what it clears or a predicate rejects, front to back.
            CollectionKind::LinkedList => {
                if matches!(
                    operation,
                    CollectionOperation::Clear
                        | CollectionOperation::Retain
                        | CollectionOperation::RetainMut
                ) {
                    values.extend(glue(first));
                }
            }
        }
        // A getter gives the places of what it gives where the crate reads their addresses: an
        // object as itself, placed where it lies.
        let Some(placed) = self.placed_collection_getter(call, parts, &mut values, span) else {
            return js.call(self.runtime_member(namespace, member), values);
        };
        self.placed_getter_call(call.kind, placed, values)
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
