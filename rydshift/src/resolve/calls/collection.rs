//! Trait implementations required by collection calls.

use rustc_middle::ty::{GenericArgsRef, Ty, TyKind};
use rustc_span::{Span, sym};

use super::super::body::BodyResolver;
use super::site::CallSite;
use crate::ir::call::{Proof, StdTraitMethodName};
use crate::ir::std_item::StdTrait;
use crate::ir::std_item::collection::{CollectionFunction, CollectionKind};
use crate::ir::std_item::collection_method::{CollectionCall, CollectionOperation};

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The records of a collection function whose result is `ty`: for one that builds a
    /// collection, `ty` is that collection.
    pub(super) fn collection_impls(
        &mut self,
        function: CollectionFunction,
        ty: Ty<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        let kind = match function {
            CollectionFunction::From(kind)
            | CollectionFunction::Collect(kind)
            | CollectionFunction::CollectOption(kind)
            | CollectionFunction::CollectResult(kind) => Some(kind),
            CollectionFunction::OrDefault(_) => {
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
            | CollectionFunction::OccupiedGet(_)
            | CollectionFunction::OccupiedGetMut(_)
            | CollectionFunction::OccupiedInsert(_)
            | CollectionFunction::OccupiedRemove(_)
            | CollectionFunction::OccupiedRemoveEntry(_)
            | CollectionFunction::VacantIntoKey(_)
            | CollectionFunction::AndModify(_)
            | CollectionFunction::Index(_)
            | CollectionFunction::ReverseNew => None,
        };
        match (kind, self.container_element(ty)) {
            (Some(kind), Some(element)) => self.building_impls(kind, element, span),
            (None, _) | (_, None) => Vec::new(),
        }
    }

    /// The collection a conversion to `output` builds from values: `output` itself, or the
    /// collection an `Option` or a `Result` holds when an iterator is gathered into one.
    pub(super) fn built_collection(
        &self,
        method: StdTraitMethodName,
        output: Ty<'tcx>,
        span: Span,
    ) -> Option<(CollectionKind, Ty<'tcx>)> {
        let tcx = self.resolver.tcx;
        let collection = match method {
            StdTraitMethodName::FromIterator => match output.kind() {
                TyKind::Adt(adt, arguments)
                    if [sym::Option, sym::Result]
                        .into_iter()
                        .any(|item| tcx.is_diagnostic_item(item, adt.did())) =>
                {
                    arguments.types().next()?
                }
                _ => output,
            },
            StdTraitMethodName::From | StdTraitMethodName::Into => output,
            StdTraitMethodName::Deref
            | StdTraitMethodName::IntoIterator
            | StdTraitMethodName::Index
            | StdTraitMethodName::Hash
            | StdTraitMethodName::FromStr
            | StdTraitMethodName::Format(_)
            | StdTraitMethodName::View(_)
            | StdTraitMethodName::ToString
            | StdTraitMethodName::ToOwned
            | StdTraitMethodName::Sum
            | StdTraitMethodName::Product
            | StdTraitMethodName::Extend
            | StdTraitMethodName::TypeId => return None,
        };
        CollectionKind::of(&self.ty(collection, span)).map(|kind| (kind, collection))
    }

    /// The records a collection built from values is handed: how it orders or hashes them,
    /// and for a map or a set of the tree, how it sorts them and tells equal ones apart, which
    /// it does once before it builds the tree.
    fn building_impls(
        &mut self,
        kind: CollectionKind,
        element: Ty<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        let mut impls = self.construction_impls(kind, element, span);
        match kind {
            CollectionKind::BTreeMap => {
                impls.push(self.prove(StdTrait::PartialEq, element, &[], span))
            }
            CollectionKind::BTreeSet => {
                impls.push(self.prove(StdTrait::PartialOrd, element, &[], span));
                impls.push(self.prove(StdTrait::PartialEq, element, &[], span));
            }
            CollectionKind::HashMap
            | CollectionKind::HashSet
            | CollectionKind::VecDeque
            | CollectionKind::BinaryHeap => {}
        }
        impls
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
            CollectionKind::BTreeMap | CollectionKind::BTreeSet => {
                vec![self.prove(StdTrait::Ord, element, &[], span)]
            }
            // A heap compares by `PartialOrd::le`, `ge` and `lt`.
            CollectionKind::BinaryHeap => {
                vec![self.prove(StdTrait::PartialOrd, element, &[], span)]
            }
            CollectionKind::VecDeque => Vec::new(),
        }
    }

    pub(super) fn collection_method_impls(
        &mut self,
        call: CollectionCall,
        generic_args: GenericArgsRef<'tcx>,
        site: &CallSite<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        if matches!(
            call.operation,
            CollectionOperation::New
                | CollectionOperation::WithCapacity
                | CollectionOperation::From
        ) {
            return match self.container_element(site.output) {
                Some(element) => self.construction_impls(call.kind, element, span),
                None => Vec::new(),
            };
        }
        // A range of a tree checks that its start is not past its end by `PartialOrd::gt` of
        // what its bounds are of, the method's own first type parameter.
        if matches!(
            call.kind,
            CollectionKind::BTreeMap | CollectionKind::BTreeSet
        ) && call.operation == CollectionOperation::Range
        {
            return generic_args
                .types()
                .rev()
                .nth(1)
                .map(|bound| self.prove(StdTrait::PartialOrd, bound, &[], span))
                .into_iter()
                .collect();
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
