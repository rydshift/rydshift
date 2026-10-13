//! Trait implementations required by collection calls.

use rustc_middle::thir::ExprId;
use rustc_middle::ty::{GenericArgsRef, Ty, TyKind};
use rustc_span::Span;

use super::super::body::BodyResolver;
use crate::ir::call::Proof;
use crate::ir::std_item::StdTrait;
use crate::ir::std_item::collection::{CollectionFunction, CollectionKind};
use crate::ir::std_item::collection_method::{CollectionCall, CollectionOperation};

impl<'tcx> BodyResolver<'_, 'tcx> {
    pub(super) fn collection_impls(
        &mut self,
        function: CollectionFunction,
        id: ExprId,
        span: Span,
    ) -> Vec<Proof> {
        let kind = match function {
            CollectionFunction::From(kind) => Some(kind),
            CollectionFunction::CollectHashMap => Some(CollectionKind::HashMap),
            CollectionFunction::CollectHashSet => Some(CollectionKind::HashSet),
            CollectionFunction::CollectBTreeMap => Some(CollectionKind::BTreeMap),
            CollectionFunction::CollectBTreeSet => Some(CollectionKind::BTreeSet),
            CollectionFunction::OrDefault(_) => {
                let ty = self.thir[id].ty;
                let value = match ty.kind() {
                    TyKind::Ref(_, pointee, _) => *pointee,
                    _ => ty,
                };
                return vec![self.prove(StdTrait::Default, value, &[], span)];
            }
            CollectionFunction::IntoIter(_)
            | CollectionFunction::OrInsert(_)
            | CollectionFunction::OrInsertWith(_)
            | CollectionFunction::OrInsertWithKey(_)
            | CollectionFunction::EntryKey(_)
            | CollectionFunction::InsertEntry(_)
            | CollectionFunction::AndModify(_)
            | CollectionFunction::ReverseNew => None,
        };
        match (kind, self.container_element(self.thir[id].ty)) {
            (Some(kind), Some(element)) => self.construction_impls(kind, element, span),
            (None, _) | (_, None) => Vec::new(),
        }
    }

    /// The records a collection is built with: how its keys or elements hash and compare.
    fn construction_impls(
        &mut self,
        kind: CollectionKind,
        element: Ty<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        match kind {
            CollectionKind::HashMap | CollectionKind::HashSet => vec![
                self.prove(StdTrait::Hash, element, &[], span),
                self.prove(StdTrait::PartialEq, element, &[], span),
            ],
            CollectionKind::BTreeMap | CollectionKind::BTreeSet | CollectionKind::BinaryHeap => {
                vec![self.prove(StdTrait::Ord, element, &[], span)]
            }
            CollectionKind::VecDeque => Vec::new(),
        }
    }

    pub(super) fn collection_method_impls(
        &mut self,
        call: CollectionCall,
        generic_args: GenericArgsRef<'tcx>,
        id: ExprId,
        span: Span,
    ) -> Vec<Proof> {
        if matches!(
            call.operation,
            CollectionOperation::New
                | CollectionOperation::WithCapacity
                | CollectionOperation::From
        ) {
            return match self.container_element(self.thir[id].ty) {
                Some(element) => self.construction_impls(call.kind, element, span),
                None => Vec::new(),
            };
        }
        // A deque is searched by comparing its elements.
        if call.kind == CollectionKind::VecDeque && call.operation == CollectionOperation::Contains
        {
            return generic_args
                .types()
                .next()
                .map(|element| self.prove(StdTrait::PartialEq, element, &[], span))
                .into_iter()
                .collect();
        }
        Vec::new()
    }
}
