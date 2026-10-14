//! Standard trait methods selected from their resolved self type and proof.

use oxc_ast::ast::Expression as JsExpression;

use super::super::TsCodegen;
use super::super::runtime::ordering::TraitMethod;
use super::super::types::boxed_mutable_reference;
use crate::codegen::typescript::index::CrateIndex;
use crate::ir::call::{Proof, ProofSource, StdTraitMethodName};
use crate::ir::expression::Expression;
use crate::ir::std_item::cell::CellFunction;
use crate::ir::std_item::collection::{CollectionFunction, CollectionKind};
use crate::ir::std_item::iter::IterFunction;
use crate::ir::std_item::num::NumFunction;
use crate::ir::std_item::ops::OpsFunction;
use crate::ir::std_item::string::StringFunction;
use crate::ir::std_item::vec::VecFunction;
use crate::ir::std_item::{StdItem, StdType};
use crate::ir::symbol::SpanId;
use crate::ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    pub(in crate::codegen::typescript) fn standard_trait_call(
        &self,
        method: StdTraitMethodName,
        proofs: &[Proof],
        arguments: &[&Expression],
        output: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(proof) = proofs.first() else {
            return self.rejected(span, "rydshift: standard trait method without its proof");
        };
        if matches!(proof.source, ProofSource::Local(_)) {
            let Some(record) = self.trait_record(proof, span) else {
                return self.js.undefined();
            };
            let member = match method {
                StdTraitMethodName::From => TraitMethod::From.as_str(),
                StdTraitMethodName::Deref => TraitMethod::Deref.as_str(),
                StdTraitMethodName::IntoIterator => TraitMethod::IntoIter.as_str(),
                StdTraitMethodName::FromIterator => TraitMethod::FromIter.as_str(),
                StdTraitMethodName::Index => TraitMethod::Index.as_str(),
                StdTraitMethodName::Hash => TraitMethod::Hash.as_str(),
                StdTraitMethodName::Format(_) => TraitMethod::Fmt.as_str(),
                StdTraitMethodName::Into => {
                    return self.rejected(span, "rydshift: Into must dispatch through From");
                }
            };
            return self
                .js
                .call(self.js.member(record, member), self.operands(arguments));
        }
        if method == StdTraitMethodName::Hash {
            let Some(record) = self.trait_record(proof, span) else {
                return self.js.undefined();
            };
            return self.js.call(
                self.js.member(record, TraitMethod::Hash.as_str()),
                self.operands(arguments),
            );
        }
        if let StdTraitMethodName::Format(_) = method {
            let Some(record) = self.fmt_record_for_bound(proof, span) else {
                return self.js.undefined();
            };
            return self.js.call(
                self.js.member(record, TraitMethod::Fmt.as_str()),
                self.operands(arguments),
            );
        }
        // Every iterator is `IntoIterator` as itself. A type parameter that is one has no other
        // impl to select, and the only one of the standard library a type of the package has,
        // or a mutable borrow of one, is that one.
        if method == StdTraitMethodName::IntoIterator
            && matches!(
                proof.trait_ref.self_ty.peel_references(),
                Type::Parameter(_) | Type::Projection { .. } | Type::Adt(_, _)
            )
        {
            return match self.operands(arguments).into_iter().next() {
                Some(iterator) => iterator,
                None => self.rejected(span, "rydshift: IntoIterator call without a value"),
            };
        }
        let item = match method {
            StdTraitMethodName::From => from_item(&proof.trait_ref.self_ty),
            StdTraitMethodName::Deref => deref_item(&proof.trait_ref.self_ty, self.index),
            StdTraitMethodName::IntoIterator => into_iterator_item(&proof.trait_ref.self_ty),
            StdTraitMethodName::FromIterator => from_iterator_item(&proof.trait_ref.self_ty),
            StdTraitMethodName::Index => index_item(&proof.trait_ref.self_ty),
            StdTraitMethodName::Hash => None,
            StdTraitMethodName::Format(_) => None,
            StdTraitMethodName::Into => None,
        };
        let Some(item) = item else {
            return self.rejected(
                span,
                format!(
                    "rydshift: standard trait impl `{:?}` is not generated",
                    proof.trait_ref
                ),
            );
        };
        if method == StdTraitMethodName::From && matches!(item, StdItem::Num(NumFunction::From)) {
            return self.std_call(item, proofs, arguments, output, span);
        }
        // What the impl is bound by, then what the call itself needs.
        let implementations: Vec<Proof> = proof
            .nested
            .iter()
            .chain(proofs.get(1..).unwrap_or_default())
            .cloned()
            .collect();
        self.std_call(item, &implementations, arguments, output, span)
    }
}

fn from_item(ty: &Type) -> Option<StdItem> {
    collection_kind(ty)
        .map(|kind| StdItem::Collection(CollectionFunction::From(kind)))
        .or(Some(StdItem::Num(NumFunction::From)))
}

fn deref_item(ty: &Type, index: &CrateIndex<'_>) -> Option<StdItem> {
    Some(match ty.peel_references() {
        Type::Std(StdType::Rc, _) => StdItem::Cell(CellFunction::RcDeref),
        Type::Std(StdType::Ref | StdType::RwLockReadGuard, _) => {
            StdItem::Cell(CellFunction::RefDeref)
        }
        Type::Std(StdType::RefMut | StdType::MutexGuard | StdType::RwLockWriteGuard, _) => {
            StdItem::Cell(CellFunction::RefMutDeref)
        }
        // A pinned mutable borrow of a value-like type is the reference object.
        Type::Std(StdType::Pin, pinned)
            if matches!(
                pinned.first(),
                Some(Type::Reference { mutable: true, pointee })
                    if boxed_mutable_reference(pointee, index)
            ) =>
        {
            StdItem::Cell(CellFunction::RefMutDeref)
        }
        _ => StdItem::String(StringFunction::Deref),
    })
}

fn into_iterator_item(ty: &Type) -> Option<StdItem> {
    if let Some(kind) = collection_kind(ty) {
        Some(StdItem::Collection(CollectionFunction::IntoIter(kind)))
    } else {
        Some(StdItem::Vec(VecFunction::IntoIter))
    }
}

fn from_iterator_item(ty: &Type) -> Option<StdItem> {
    if let Some(kind) = collection_kind(ty) {
        return Some(StdItem::Collection(match kind {
            CollectionKind::HashMap => CollectionFunction::CollectHashMap,
            CollectionKind::HashSet => CollectionFunction::CollectHashSet,
            CollectionKind::BTreeMap => CollectionFunction::CollectBTreeMap,
            CollectionKind::BTreeSet => CollectionFunction::CollectBTreeSet,
            CollectionKind::VecDeque | CollectionKind::BinaryHeap => return None,
        }));
    }
    Some(StdItem::Iter(match ty.peel_references() {
        Type::Std(StdType::String, _) => IterFunction::CollectString,
        Type::Std(StdType::Option, _) => IterFunction::CollectOptionVec,
        Type::Std(StdType::Result, _) => IterFunction::CollectResultVec,
        Type::Std(StdType::Vec, _) => IterFunction::CollectVec,
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Adt(_, _)
        | Type::Std(_, _)
        | Type::Parameter(_)
        | Type::Projection { .. } => return None,
    }))
}

fn index_item(ty: &Type) -> Option<StdItem> {
    if matches!(
        ty.peel_references(),
        Type::Str | Type::Std(StdType::String, _)
    ) {
        Some(StdItem::String(StringFunction::Index))
    } else {
        Some(StdItem::Ops(OpsFunction::Index))
    }
}

pub(in crate::codegen::typescript) fn collection_kind(ty: &Type) -> Option<CollectionKind> {
    match ty.peel_references() {
        Type::Std(StdType::HashMap, _) => Some(CollectionKind::HashMap),
        Type::Std(StdType::HashSet, _) => Some(CollectionKind::HashSet),
        Type::Std(StdType::BTreeMap, _) => Some(CollectionKind::BTreeMap),
        Type::Std(StdType::BTreeSet, _) => Some(CollectionKind::BTreeSet),
        Type::Std(StdType::VecDeque, _) => Some(CollectionKind::VecDeque),
        Type::Std(StdType::BinaryHeap, _) => Some(CollectionKind::BinaryHeap),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Adt(_, _)
        | Type::Std(_, _)
        | Type::Parameter(_)
        | Type::Projection { .. } => None,
    }
}
