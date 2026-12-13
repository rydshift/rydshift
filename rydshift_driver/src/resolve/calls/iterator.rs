//! Trait implementations required by iterator calls.

use rustc_middle::ty::{
    GenericArgsRef, IsRigid, TraitRef, Ty, TyKind, TypeVisitableExt, TypingEnv, Unnormalized,
};
use rustc_span::{Span, sym};
use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::Type;

use super::super::body::BodyResolver;
use super::super::selection::{reveal_opaque, select_impl, std_trait_def};
use super::site::CallSite;

impl<'tcx> BodyResolver<'_, 'tcx> {
    pub(super) fn iterator_impls(
        &mut self,
        function: IterFunction,
        generic_args: GenericArgsRef<'tcx>,
        site: &CallSite<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        let mut impls = Vec::new();
        if matches!(function, IterFunction::RepeatN | IterFunction::Repeat)
            && let Some(element) = generic_args.types().next()
        {
            impls.push(self.prove(StdTrait::Clone, element, &[], span));
        }
        // What a method needs of the items it compares or copies.
        let of_items = match function {
            IterFunction::Eq | IterFunction::Ne | IterFunction::NextIfEq => {
                Some(StdTrait::PartialEq)
            }
            IterFunction::Cmp => Some(StdTrait::Ord),
            IterFunction::PartialCmp
            | IterFunction::Lt
            | IterFunction::Le
            | IterFunction::Gt
            | IterFunction::Ge
            | IterFunction::IsSorted => Some(StdTrait::PartialOrd),
            IterFunction::Cycle
            | IterFunction::RepeatN
            | IterFunction::IntoIter
            | IterFunction::Enumerate
            | IterFunction::Filter
            | IterFunction::Map
            | IterFunction::Sum
            | IterFunction::Rev
            | IterFunction::CollectVec
            | IterFunction::CollectOptionVec
            | IterFunction::CollectResultVec
            | IterFunction::CollectString
            | IterFunction::CollectOptionString
            | IterFunction::CollectResultString
            | IterFunction::CollectUnit
            | IterFunction::CollectOptionUnit
            | IterFunction::CollectResultUnit
            | IterFunction::CollectTokenTrees
            | IterFunction::CollectTokenStreams
            | IterFunction::Count
            | IterFunction::Find
            | IterFunction::Copied
            | IterFunction::All
            | IterFunction::Inspect
            | IterFunction::Take
            | IterFunction::FilterMap
            | IterFunction::Zip
            | IterFunction::Chain
            | IterFunction::Skip
            | IterFunction::TakeWhile
            | IterFunction::SkipWhile
            | IterFunction::StepBy
            | IterFunction::Peekable
            | IterFunction::Peek
            | IterFunction::PeekMut
            | IterFunction::Next
            | IterFunction::FlatMap
            | IterFunction::Flatten
            | IterFunction::FlatMapFused
            | IterFunction::FlattenFused
            | IterFunction::Scan
            | IterFunction::Fold
            | IterFunction::TryFold
            | IterFunction::TryFoldOption
            | IterFunction::TryFoldResult
            | IterFunction::TryRfold
            | IterFunction::TryRfoldOption
            | IterFunction::TryRfoldResult
            | IterFunction::TryFind
            | IterFunction::TryFindOption
            | IterFunction::TryFindResult
            | IterFunction::TryReduce
            | IterFunction::TryReduceOption
            | IterFunction::TryReduceResult
            | IterFunction::Product
            | IterFunction::Min
            | IterFunction::Max
            | IterFunction::MinByKey
            | IterFunction::MaxBy
            | IterFunction::Position
            | IterFunction::Any
            | IterFunction::Last
            | IterFunction::Nth
            | IterFunction::Len
            | IterFunction::IsEmpty
            | IterFunction::Unzip
            | IterFunction::Partition
            | IterFunction::PartitionInPlace
            | IterFunction::IsPartitioned
            | IterFunction::Cloned
            | IterFunction::MapWhile
            | IterFunction::Fuse
            | IterFunction::FuseFused
            | IterFunction::ByRef
            | IterFunction::Reduce
            | IterFunction::FindMap
            | IterFunction::Rposition
            | IterFunction::MinBy
            | IterFunction::MaxByKey
            | IterFunction::ForEach
            | IterFunction::SizeHint
            | IterFunction::NextBack
            | IterFunction::NthBack
            | IterFunction::Rfind
            | IterFunction::Rfold
            | IterFunction::Once
            | IterFunction::Empty
            | IterFunction::FromFn
            | IterFunction::OnceWith
            | IterFunction::RepeatWith
            | IterFunction::Successors
            | IterFunction::Repeat
            | IterFunction::NextIf
            | IterFunction::TryForEach
            | IterFunction::TryForEachOption
            | IterFunction::TryForEachResult
            | IterFunction::IsSortedBy
            | IterFunction::IsSortedByKey => None,
        };
        // A cycle keeps a clone of the iterator, and runs a clone of that again each time.
        if function == IterFunction::Cycle
            && let Some(iterator) = self.call_argument_source_type(site)
        {
            impls.push(self.prove(StdTrait::Clone, iterator, &[], span));
        }
        // What `copied` copies its items through, where a part of them is a type parameter:
        // what it copies is its second type argument.
        if function == IterFunction::Copied
            && let Some(item) = generic_args.types().nth(1)
        {
            impls.extend(self.copy_bound_parts(item, span));
        }
        if let Some(needed) = of_items
            && let Some(element) = self.iterator_item_source_type(site)
        {
            impls.push(self.prove(needed, element, &[], span));
        }
        // What `flatten` flattens, and what `flat_map`'s closure gives, is proved
        // `IntoIterator` when it is an option or a result: the proof says which, since neither
        // is an iterator of what it holds without its `iter`.
        let flattened = if function.flattens() && !function.maps_then_flattens() {
            self.iterator_item_source_type(site)
        } else if function.maps_then_flattens() {
            generic_args.types().nth(1)
        } else {
            None
        };
        if let Some(flattened) = flattened
            && (self.program_iterable(flattened)
                || matches!(flattened.peel_refs().kind(), TyKind::Adt(adt, _)
                    if [sym::Option, sym::Result]
                        .into_iter()
                        .any(|item| self.resolver.tcx.is_diagnostic_item(item, adt.did()))))
        {
            impls.push(self.prove(StdTrait::IntoIterator, flattened, &[], span));
        }
        // What a sum or a product makes is proved `Sum` or `Product` of the items: an option's
        // or a result's impl names in its own proof the impl of what it holds, which may be one
        // of the crate's or one a bound hands in.
        let accumulating = if function == IterFunction::Sum {
            Some(StdTrait::Sum)
        } else if function == IterFunction::Product {
            Some(StdTrait::Product)
        } else {
            None
        };
        if let Some(accumulating) = accumulating
            && let Some(made) = generic_args.types().nth(1)
            && let Some(item) = self.iterator_item_source_type(site)
        {
            impls.push(self.prove(accumulating, made, &[item], span));
        }
        // `partition` and `unzip` make their outputs by `Default` and add each item through
        // `Extend`; the back ends need the selected impls rather than only the concrete types.
        if function == IterFunction::Partition
            && let Some(output) = generic_args.types().nth(1)
            && let Some(item) = self.iterator_item_source_type(site)
        {
            impls.push(self.prove(StdTrait::Default, output, &[], span));
            impls.push(self.prove(StdTrait::Extend, output, &[item], span));
        }
        if function == IterFunction::Unzip {
            let mut types = generic_args.types();
            let _receiver = types.next();
            let (left_item, right_item, left, right) =
                (types.next(), types.next(), types.next(), types.next());
            if let (Some(left_item), Some(right_item), Some(left), Some(right)) =
                (left_item, right_item, left, right)
            {
                impls.push(self.prove(StdTrait::Default, left, &[], span));
                impls.push(self.prove(StdTrait::Extend, left, &[left_item], span));
                impls.push(self.prove(StdTrait::Default, right, &[], span));
                impls.push(self.prove(StdTrait::Extend, right, &[right_item], span));
            }
        }
        // What `cloned` clones is its second type argument.
        if function == IterFunction::Cloned
            && let Some(element) = generic_args.types().nth(1)
        {
            impls.push(self.prove(StdTrait::Clone, element, &[], span));
        }
        if !function.makes_source()
            && let Some(receiver) = self.call_argument_source_type(site)
        {
            let mut receiver = receiver.peel_refs();
            // A box of an iterator forwards to the one it holds, whose impls are proved.
            while let Some(boxed) = receiver.boxed_ty() {
                receiver = boxed;
            }
            if self.program_iterable(receiver) || self.bound_iterated(receiver, span) {
                impls.push(self.prove(StdTrait::Iterator, receiver, &[], span));
                impls.extend(self.iterator_extensions(receiver, span));
            }
        }
        let ordered = match function {
            IterFunction::Min | IterFunction::Max => {
                let item = self.iterator_item_source_type(site);
                if item.is_none() {
                    self.resolver.error(
                        span,
                        "rydshift: `min` or `max` of an iterator whose items are not known here",
                    );
                }
                item
            }
            IterFunction::MinByKey | IterFunction::MaxByKey => generic_args.types().nth(1),
            IterFunction::RepeatN
            | IterFunction::IntoIter
            | IterFunction::Enumerate
            | IterFunction::Filter
            | IterFunction::Map
            | IterFunction::Sum
            | IterFunction::Rev
            | IterFunction::CollectVec
            | IterFunction::CollectOptionVec
            | IterFunction::CollectResultVec
            | IterFunction::CollectString
            | IterFunction::CollectOptionString
            | IterFunction::CollectResultString
            | IterFunction::CollectUnit
            | IterFunction::CollectOptionUnit
            | IterFunction::CollectResultUnit
            | IterFunction::CollectTokenTrees
            | IterFunction::CollectTokenStreams
            | IterFunction::Count
            | IterFunction::Eq
            | IterFunction::Find
            | IterFunction::Copied
            | IterFunction::All
            | IterFunction::Inspect
            | IterFunction::Take
            | IterFunction::FilterMap
            | IterFunction::Zip
            | IterFunction::Chain
            | IterFunction::Skip
            | IterFunction::TakeWhile
            | IterFunction::SkipWhile
            | IterFunction::StepBy
            | IterFunction::Peekable
            | IterFunction::Peek
            | IterFunction::PeekMut
            | IterFunction::Next
            | IterFunction::FlatMap
            | IterFunction::Flatten
            | IterFunction::FlatMapFused
            | IterFunction::FlattenFused
            | IterFunction::Scan
            | IterFunction::Fold
            | IterFunction::TryFold
            | IterFunction::TryFoldOption
            | IterFunction::TryFoldResult
            | IterFunction::TryRfold
            | IterFunction::TryRfoldOption
            | IterFunction::TryRfoldResult
            | IterFunction::TryFind
            | IterFunction::TryFindOption
            | IterFunction::TryFindResult
            | IterFunction::TryReduce
            | IterFunction::TryReduceOption
            | IterFunction::TryReduceResult
            | IterFunction::Product
            | IterFunction::MaxBy
            | IterFunction::Position
            | IterFunction::Any
            | IterFunction::Last
            | IterFunction::Nth
            | IterFunction::Len
            | IterFunction::IsEmpty => None,
            IterFunction::Unzip
            | IterFunction::Partition
            | IterFunction::PartitionInPlace
            | IterFunction::IsPartitioned
            | IterFunction::Cloned
            | IterFunction::MapWhile
            | IterFunction::Fuse
            | IterFunction::FuseFused
            | IterFunction::ByRef
            | IterFunction::Reduce
            | IterFunction::FindMap
            | IterFunction::Rposition
            | IterFunction::MinBy
            | IterFunction::ForEach
            | IterFunction::SizeHint
            | IterFunction::NextBack
            | IterFunction::NthBack
            | IterFunction::Rfind
            | IterFunction::Rfold
            | IterFunction::Once
            | IterFunction::Empty
            | IterFunction::FromFn
            | IterFunction::OnceWith
            | IterFunction::RepeatWith
            | IterFunction::Successors
            | IterFunction::Repeat
            | IterFunction::Cycle
            | IterFunction::NextIf
            | IterFunction::NextIfEq
            | IterFunction::TryForEach
            | IterFunction::TryForEachOption
            | IterFunction::TryForEachResult
            | IterFunction::Ne
            | IterFunction::Cmp
            | IterFunction::PartialCmp
            | IterFunction::Lt
            | IterFunction::Le
            | IterFunction::Gt
            | IterFunction::Ge
            | IterFunction::IsSorted
            | IterFunction::IsSortedBy
            | IterFunction::IsSortedByKey => None,
        };
        // Rust's `max` and `min` reduce by `Ord::max` and `Ord::min`, whose defaults compare by
        // `PartialOrd::lt`, and `max_by_key` and `min_by_key` compare their keys by it.
        if let Some(ty) = ordered {
            impls.push(self.prove(StdTrait::Ord, ty, &[], span));
            impls.push(self.prove(StdTrait::PartialOrd, ty, &[], span));
        }
        // `is_sorted_by_key` compares the keys by `PartialOrd::le`.
        if function == IterFunction::IsSortedByKey
            && let Some(key) = generic_args.types().nth(2)
        {
            impls.push(self.prove(StdTrait::PartialOrd, key, &[], span));
        }
        impls
    }

    /// The type of the runtime's iterator a value of type `ty`, `resolved` in the IR, is made
    /// by its own `into_iter`: an iterator of its items, which owns the value where it has
    /// a destructor.
    pub(super) fn made_iterator_type(&self, ty: Ty<'tcx>, resolved: &Type, span: Span) -> Type {
        let tcx = self.resolver.tcx;
        let item = tcx.get_diagnostic_item(sym::IntoIteratorItem).map(|item| {
            let projection = Ty::new_projection(tcx, IsRigid::No, item, [ty]);
            tcx.try_normalize_erasing_regions(self.typing_env, Unnormalized::new_wip(projection))
                .unwrap_or(projection)
        });
        let item = item.map_or(Type::Never, |item| self.ty(item, span));
        let owned = ty
            .needs_drop(tcx, self.typing_env)
            .then(|| resolved.clone());
        Type::Std(
            StdType::Iterator,
            std::iter::once(item).chain(owned).collect(),
        )
    }

    /// The proofs of what wraps `iterator` steps it from the back and asks its length through,
    /// where it has them.
    pub(super) fn iterator_extensions(&self, iterator: Ty<'tcx>, span: Span) -> Vec<Proof> {
        [StdTrait::DoubleEndedIterator, StdTrait::ExactSizeIterator]
            .into_iter()
            .filter(|extension| self.implements(*extension, iterator))
            .map(|extension| self.prove(extension, iterator, &[], span))
            .collect()
    }

    /// What `ty`'s `into_iter` makes, `<ty as IntoIterator>::IntoIter`, where it names one.
    pub(super) fn iterator_made_by(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
        let tcx = self.resolver.tcx;
        let trait_id = tcx.get_diagnostic_item(sym::IntoIterator)?;
        let made = tcx
            .associated_items(trait_id)
            .filter_by_name_unhygienic(rustc_span::Symbol::intern("IntoIter"))
            .next()?
            .def_id;
        let projection = Ty::new_projection(tcx, IsRigid::No, made, [ty]);
        Some(
            tcx.try_normalize_erasing_regions(self.typing_env, Unnormalized::new_wip(projection))
                .unwrap_or(projection),
        )
    }

    /// Whether `ty`, a standard iterator generic code holds, is stepped by the impl a bound of
    /// the item proves, as a `Range<T>` is where `Range<T>: Iterator`.
    pub(in crate::resolve) fn bound_iterated(&self, ty: Ty<'tcx>, span: Span) -> bool {
        ty.has_param()
            && self
                .try_prove(StdTrait::Iterator, ty, &[], span)
                .is_some_and(|proof| {
                    matches!(
                        proof.source,
                        ProofSource::EnclosingBound { .. }
                            | ProofSource::AssociatedTypeBound { .. }
                    )
                })
    }

    /// Whether a value of type `ty` is iterated through its own impls rather than as a type of
    /// the standard library's: a type of the program's, a type parameter, or an associated type
    /// generic code names.
    pub(super) fn program_iterable(&self, ty: Ty<'tcx>) -> bool {
        match ty.kind() {
            TyKind::Param(_) | TyKind::Alias(..) => true,
            TyKind::Adt(definition, _) => self.resolver.is_user(definition.did()),
            _ => false,
        }
    }

    pub(super) fn iterator_item_source_type(&self, site: &CallSite<'tcx>) -> Option<Ty<'tcx>> {
        let iterator = self.call_argument_source_type(site)?.peel_refs();
        // Generic code's iterators yield what its bounds say they do.
        self.iterator_item(iterator, self.typing_env)
    }

    /// What `iterator` yields, as `typing_env` normalizes it: an `impl Iterator` yields what the
    /// type it hides does, which normalizing a rigid alias does not reach.
    pub(super) fn iterator_item(
        &self,
        iterator: Ty<'tcx>,
        typing_env: TypingEnv<'tcx>,
    ) -> Option<Ty<'tcx>> {
        let tcx = self.resolver.tcx;
        let iterator_trait = tcx.get_diagnostic_item(sym::Iterator)?;
        let item = tcx
            .associated_items(iterator_trait)
            .in_definition_order()
            .find(|item| item.name() == sym::Item)?;
        let projection = Ty::new_projection(
            tcx,
            IsRigid::No,
            item.def_id,
            [reveal_opaque(tcx, iterator)],
        );
        tcx.try_normalize_erasing_regions(typing_env, Unnormalized::new_wip(projection))
            .ok()
    }

    /// Whether `ty` implements the standard trait `trait_id`.
    pub(super) fn implements(&self, trait_id: StdTrait, ty: Ty<'tcx>) -> bool {
        let tcx = self.resolver.tcx;
        std_trait_def(tcx, trait_id).is_some_and(|definition| {
            select_impl(tcx, self.typing_env, TraitRef::new(tcx, definition, [ty])).is_some()
        })
    }

    /// Whether `iterator` is `FusedIterator`, which `fuse` keeps and asks again once it ends.
    pub(super) fn is_fused(&self, iterator: Ty<'tcx>) -> bool {
        let tcx = self.resolver.tcx;
        tcx.lang_items()
            .fused_iterator_trait()
            .is_some_and(|fused| {
                select_impl(tcx, self.typing_env, TraitRef::new(tcx, fused, [iterator])).is_some()
            })
    }
}
