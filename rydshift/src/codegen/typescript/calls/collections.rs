//! Map, set, deque, and heap calls.

use oxc_ast::ast::Expression as JsExpression;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::collection::CollectionMethod;
use super::super::runtime::iterator::IterMethod;
use super::super::types::boxed_mutable_reference;
use crate::codegen::typescript::index::CrateIndex;
use crate::ir::call::{Proof, TraitId};
use crate::ir::std_item::StdTrait;
use crate::ir::std_item::StdType;
use crate::ir::std_item::collection::{CollectionFunction, CollectionKind};
use crate::ir::symbol::SpanId;
use crate::ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    pub(in crate::codegen::typescript) fn collection_call(
        &self,
        function: CollectionFunction,
        impls: &[Proof],
        output: &Type,
        span: SpanId,
        values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let mut values: Vec<JsExpression<'a>> = values.collect();
        let (kind, method) = match function {
            CollectionFunction::CollectHashMap
            | CollectionFunction::CollectHashSet
            | CollectionFunction::CollectBTreeMap
            | CollectionFunction::CollectBTreeSet => {
                let Some(receiver) = values.into_iter().next() else {
                    return self
                        .rejected(span, "rydshift: collection conversion without a receiver");
                };
                let method = if function == CollectionFunction::CollectHashMap {
                    IterMethod::CollectHashMap
                } else if function == CollectionFunction::CollectHashSet {
                    IterMethod::CollectHashSet
                } else if function == CollectionFunction::CollectBTreeMap {
                    IterMethod::CollectBTreeMap
                } else {
                    IterMethod::CollectBTreeSet
                };
                let records: Vec<_> = collection_proofs(function, impls)
                    .into_iter()
                    .filter_map(|bound| self.trait_record(bound, span))
                    .collect();
                return self.js.call(
                    self.runtime_member(RuntimeValue::Iter, method.as_str()),
                    std::iter::once(receiver).chain(records),
                );
            }
            CollectionFunction::ReverseNew => {
                return self.js.call(
                    self.runtime_member(RuntimeValue::Reverse, CollectionMethod::New.as_str()),
                    values,
                );
            }
            CollectionFunction::From(kind) => {
                for bound in collection_proofs(function, impls) {
                    values.extend(self.trait_record(bound, span));
                }
                // A keyed collection built from values drops the ones a later one replaces.
                if let Type::Std(_, parts) = output.peel_references() {
                    let glue = match kind {
                        CollectionKind::HashMap | CollectionKind::BTreeMap => {
                            self.entry_glue(parts.first(), parts.get(1), span)
                        }
                        CollectionKind::HashSet | CollectionKind::BTreeSet => parts
                            .first()
                            .and_then(|element| self.drop_function(element, span)),
                        CollectionKind::VecDeque | CollectionKind::BinaryHeap => None,
                    };
                    values.extend(glue);
                }
                (kind, CollectionMethod::From)
            }
            CollectionFunction::IntoIter(kind) => (kind, CollectionMethod::Iter),
            CollectionFunction::OrInsert(kind) => (
                kind,
                if boxed_output(output, self.index) {
                    CollectionMethod::OrInsert
                } else {
                    CollectionMethod::OrInsertValue
                },
            ),
            CollectionFunction::AndModify(kind) => (
                kind,
                if boxed_entry_output(output) {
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
            CollectionFunction::InsertEntry(kind) => (kind, CollectionMethod::InsertEntry),
        };
        self.js.call(
            self.runtime_member(collection_namespace(kind), method.as_str()),
            values,
        )
    }
}

fn collection_proofs(function: CollectionFunction, proofs: &[Proof]) -> Vec<&Proof> {
    if matches!(
        function,
        CollectionFunction::From(CollectionKind::HashMap | CollectionKind::HashSet)
            | CollectionFunction::CollectHashMap
            | CollectionFunction::CollectHashSet
    ) {
        let mut ordered = Vec::new();
        ordered.extend(
            proofs
                .iter()
                .filter(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Hash)),
        );
        ordered.extend(
            proofs
                .iter()
                .filter(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::PartialEq)),
        );
        return ordered;
    }
    proofs.iter().collect()
}

fn boxed_output(output: &Type, index: &CrateIndex<'_>) -> bool {
    matches!(output, Type::Reference { pointee, .. } if boxed_mutable_reference(pointee, index))
}

fn boxed_entry_output(output: &Type) -> bool {
    !matches!(output.peel_references(), Type::Std(StdType::HashMap, _))
}

fn collection_namespace(kind: CollectionKind) -> RuntimeValue {
    match kind {
        CollectionKind::HashMap => RuntimeValue::HashMap,
        CollectionKind::HashSet => RuntimeValue::HashSet,
        CollectionKind::BTreeMap => RuntimeValue::BTreeMap,
        CollectionKind::BTreeSet => RuntimeValue::BTreeSet,
        CollectionKind::VecDeque => RuntimeValue::VecDeque,
        CollectionKind::BinaryHeap => RuntimeValue::BinaryHeap,
    }
}
