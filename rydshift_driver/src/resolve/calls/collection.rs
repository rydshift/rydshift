//! Trait implementations required by collection calls.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgsRef, Ty, TyKind};
use rustc_span::{Span, sym};
use rydshift_ir::call::Proof;
use rydshift_ir::call::std_methods::StdTraitMethodName;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::collection::{CollectionFunction, CollectionKind};
use rydshift_ir::std_item::collection_method::{CollectionCall, CollectionOperation, DequeBound};
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};

use super::super::body::BodyResolver;
use super::site::CallSite;
use crate::resolve::paths::std_path;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// Where `def_id` is `Iterator::try_collect`, the `collect` it is and the arguments it is
    /// called at: of `&mut` the iterator, into what the call gives.
    pub(super) fn collected_by_try_collect(
        &self,
        site: &CallSite<'tcx>,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
    ) -> Option<(DefId, GenericArgsRef<'tcx>)> {
        let tcx = self.resolver.tcx;
        if self.resolver.is_user(def_id)
            || std_path(tcx, def_id) != "core::iter::traits::iterator::Iterator::try_collect"
        {
            return None;
        }
        let collect = tcx.get_diagnostic_item(sym::iterator_collect_fn)?;
        let iterator = generic_args.types().next()?;
        let borrowed = Ty::new_mut_ref(tcx, tcx.lifetimes.re_erased, iterator);
        Some((collect, tcx.mk_args(&[borrowed.into(), site.output.into()])))
    }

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
            | CollectionFunction::ReverseNew
            | CollectionFunction::WrappingNew
            | CollectionFunction::SaturatingNew
            | CollectionFunction::AssertUnwindSafeNew
            | CollectionFunction::PeekMutPop
            | CollectionFunction::PeekMutRefresh => None,
        };
        let mut proofs = match (kind, self.container_element(ty)) {
            (Some(kind), Some(element)) => self.building_proofs(kind, element, span),
            (None, _) | (_, None) => return Vec::new(),
        };
        // A hash map or set gathered from values makes its hasher's state with `Default`.
        if matches!(
            function,
            CollectionFunction::Collect(_)
                | CollectionFunction::CollectOption(_)
                | CollectionFunction::CollectResult(_)
        ) {
            proofs.extend(self.gathered_hasher_proofs(ty.peel_refs(), span));
        }
        proofs
    }

    /// The collection a conversion to `output` builds from values: `output` itself, or the
    /// What the vector `method` makes, gathered from an iterator or made by `From` or `Into`,
    /// grows by: the layout of its elements.
    pub(super) fn built_vector(
        &self,
        method: StdTraitMethodName,
        output: Ty<'tcx>,
        span: Span,
    ) -> Option<LayoutSite> {
        let tcx = self.resolver.tcx;
        let gathered = method == StdTraitMethodName::FromIterator;
        let made = if gathered
            && let TyKind::Adt(adt, arguments) = output.kind()
            && [sym::Option, sym::Result]
                .into_iter()
                .any(|item| tcx.is_diagnostic_item(item, adt.did()))
        {
            arguments.types().next()?
        } else if gathered || matches!(method, StdTraitMethodName::From | StdTraitMethodName::Into)
        {
            output
        } else {
            return None;
        };
        let TyKind::Adt(adt, arguments) = made.kind() else {
            return None;
        };
        let held = arguments.types().next()?;
        // A `Cow` of a slice gathered owns the vector it gathers.
        let element = match StdType::parse(&std_path(tcx, adt.did())) {
            Some(StdType::Vec) => held,
            Some(StdType::Cow) if gathered && let TyKind::Slice(element) = held.kind() => *element,
            Some(_) | None => return None,
        };
        Some(self.resolver.growth_layout_site(self.owner, span, element))
    }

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
            | StdTraitMethodName::DerefMut
            | StdTraitMethodName::IndexMut
            | StdTraitMethodName::TryFrom
            | StdTraitMethodName::TryInto
            | StdTraitMethodName::IntoIterator
            | StdTraitMethodName::Index
            | StdTraitMethodName::Hash
            | StdTraitMethodName::FromStr
            | StdTraitMethodName::Format(_)
            | StdTraitMethodName::View(_)
            | StdTraitMethodName::ToString
            | StdTraitMethodName::ToOwned
            | StdTraitMethodName::CloneInto
            | StdTraitMethodName::Sum
            | StdTraitMethodName::Product
            | StdTraitMethodName::Extend
            | StdTraitMethodName::ExtendOne
            | StdTraitMethodName::ExtendReserve
            | StdTraitMethodName::TypeId
            | StdTraitMethodName::Source
            | StdTraitMethodName::Description
            | StdTraitMethodName::Cause
            | StdTraitMethodName::Hasher(_)
            | StdTraitMethodName::RangeBounds(_)
            | StdTraitMethodName::Report
            | StdTraitMethodName::Wake(_)
            | StdTraitMethodName::Descriptor(_)
            | StdTraitMethodName::BuildHasher
            | StdTraitMethodName::HashOne => return None,
            StdTraitMethodName::Write(_)
            | StdTraitMethodName::IoWrite(_)
            | StdTraitMethodName::IoRead(_)
            | StdTraitMethodName::BufRead(_)
            | StdTraitMethodName::Seek(_) => return None,
        };
        CollectionKind::of(&self.ty(collection, span)).map(|kind| (kind, collection))
    }

    /// What a query of a hash or tree collection by a key it borrows as is handed: the key's
    /// `Borrow` of the query's type, and the query's `Hash` and equality, or its order, and what
    /// makes a hash collection's hashers.
    pub(super) fn borrowed_query_proofs(
        &mut self,
        kind: CollectionKind,
        site: &CallSite<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        let receiver = site.operands.first().copied().map(Ty::peel_refs);
        let key = receiver.and_then(|collection| self.container_element(collection));
        // `get_disjoint_mut` takes an array of the keys it seeks.
        let query = site.underlying.get(1).map(|sought| match sought.kind() {
            TyKind::Array(sought, _) => sought.peel_refs(),
            _ => sought.peel_refs(),
        });
        let (Some(key), Some(query)) = (key, query) else {
            return Vec::new();
        };
        let mut proofs = vec![self.prove(StdTrait::View(ViewTrait::Borrow), key, &[query], span)];
        if matches!(kind, CollectionKind::HashMap | CollectionKind::HashSet) {
            proofs.push(self.prove(StdTrait::Hash, query, &[], span));
            proofs.push(self.prove(StdTrait::PartialEq, query, &[], span));
            proofs.push(self.prove(StdTrait::Eq, query, &[], span));
            if let Some(collection) = receiver {
                proofs.extend(self.hasher_proofs(collection, &[StdTrait::BuildHasher], span));
            }
        } else {
            proofs.push(self.prove(StdTrait::Ord, query, &[], span));
        }
        proofs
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
                Some(element) => self.construction_proofs(call.kind, element, span),
                None => Vec::new(),
            };
        }
        // A map given the state it makes hashers of is built with what makes them.
        if matches!(
            call.operation,
            CollectionOperation::WithHasher | CollectionOperation::WithCapacityAndHasher
        ) {
            let Some(element) = self.container_element(site.output) else {
                return Vec::new();
            };
            let mut proofs = self.construction_proofs(call.kind, element, span);
            proofs.extend(self.hasher_proofs(site.output, &[StdTrait::BuildHasher], span));
            return proofs;
        }
        // A range of a tree checks that ends both excluded are not equal, by `PartialEq::eq`,
        // and that its start is not past its end, by `PartialOrd::gt`, of what its bounds are
        // of: the method's own first type parameter.
        if matches!(
            call.kind,
            CollectionKind::BTreeMap | CollectionKind::BTreeSet
        ) && matches!(
            call.operation,
            CollectionOperation::Range | CollectionOperation::RangeMut
        ) {
            let key = generic_args.types().next();
            let bound = generic_args.types().rev().nth(1);
            return match (key, bound) {
                (Some(key), Some(bound)) => vec![
                    self.prove(StdTrait::PartialOrd, bound, &[], span),
                    self.prove(StdTrait::PartialEq, bound, &[], span),
                    self.prove(StdTrait::Ord, bound, &[], span),
                    self.prove(StdTrait::View(ViewTrait::Borrow), key, &[bound], span),
                ],
                (Some(_) | None, Some(_) | None) => Vec::new(),
            };
        }
        // A tree's `extract_if` checks each key against its range's end by the keys' `PartialOrd`.
        if matches!(
            call.kind,
            CollectionKind::BTreeMap | CollectionKind::BTreeSet
        ) && call.operation == CollectionOperation::ExtractIf
        {
            return generic_args
                .types()
                .next()
                .map(|key| vec![self.prove(StdTrait::PartialOrd, key, &[], span)])
                .unwrap_or_default();
        }
        let borrowed_query = matches!(
            call.operation,
            CollectionOperation::Get
                | CollectionOperation::GetKeyValue
                | CollectionOperation::GetMut
                | CollectionOperation::GetDisjointMut
                | CollectionOperation::Remove
                | CollectionOperation::RemoveEntry
                | CollectionOperation::Contains
                | CollectionOperation::ContainsKey
        );
        if borrowed_query
            && matches!(
                call.kind,
                CollectionKind::HashMap
                    | CollectionKind::HashSet
                    | CollectionKind::BTreeMap
                    | CollectionKind::BTreeSet
            )
        {
            return self.borrowed_query_proofs(call.kind, site, span);
        }
        // A set's `get_or_insert_with` asserts the value made equals the one sought, by the
        // `PartialEq` of what it is sought by.
        if call.kind == CollectionKind::BTreeSet
            && call.operation == CollectionOperation::GetOrInsertWith
        {
            return site
                .underlying
                .get(1)
                .copied()
                .map(Ty::peel_refs)
                .map(|query| self.prove(StdTrait::PartialEq, query, &[], span))
                .into_iter()
                .collect();
        }
        if matches!(
            call.kind,
            CollectionKind::VecDeque | CollectionKind::LinkedList
        ) {
            let element = generic_args.types().next();
            // A deque or a list is searched by comparing its elements, a sorted deque by their
            // order or by that of the key sought, and grows by clones of a value.
            let proved = match call.operation.deque_bound() {
                Some(DequeBound::ElementEquality) => {
                    element.map(|element| (StdTrait::PartialEq, element))
                }
                Some(DequeBound::ElementOrder) => element.map(|element| (StdTrait::Ord, element)),
                Some(DequeBound::KeyOrder) => site
                    .underlying
                    .get(1)
                    .copied()
                    .map(|sought| (StdTrait::Ord, sought.peel_refs())),
                Some(DequeBound::ElementClone) => element.map(|element| (StdTrait::Clone, element)),
                None => None,
            };
            return proved
                .map(|(trait_id, ty)| self.prove(trait_id, ty, &[], span))
                .into_iter()
                .collect();
        }
        Vec::new()
    }
}
