//! Trait implementations required by iterator calls.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{
    GenericArgs, GenericArgsRef, IsRigid, TraitRef, Ty, TyKind, TypingEnv, Unnormalized,
};
use rustc_span::{Span, sym};

use super::super::body::BodyResolver;
use super::super::selection::{select_impl, std_trait_def};
use super::site::{CallOperands, CallSite};
use crate::ir::call::Proof;
use crate::ir::expression::{CoercionKind, Expression, ExpressionKind};
use crate::ir::std_item::iter::IterFunction;
use crate::ir::std_item::{StdTrait, StdType};
use crate::ir::types::Type;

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
            | IterFunction::Unzip
            | IterFunction::Partition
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
        // What `cloned` clones is its second type argument.
        if function == IterFunction::Cloned
            && let Some(element) = generic_args.types().nth(1)
        {
            impls.push(self.prove(StdTrait::Clone, element, &[], span));
        }
        if let Some(receiver) = self.call_argument_source_type(site) {
            let receiver = receiver.peel_refs();
            if self.program_iterable(receiver) {
                impls.push(self.prove(StdTrait::Iterator, receiver, &[], span));
                // Whatever wraps the iterator steps it from the back and asks its length
                // through these, where it has them.
                for extension in [StdTrait::DoubleEndedIterator, StdTrait::ExactSizeIterator] {
                    if self.implements(extension, receiver) {
                        impls.push(self.prove(extension, receiver, &[], span));
                    }
                }
            }
        }
        let ordered = match function {
            IterFunction::Min | IterFunction::Max => self.iterator_item_source_type(site),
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
            | IterFunction::Product
            | IterFunction::MaxBy
            | IterFunction::Position
            | IterFunction::Any
            | IterFunction::Last
            | IterFunction::Nth
            | IterFunction::Len => None,
            IterFunction::Unzip
            | IterFunction::Partition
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
        if let Some(ty) = ordered {
            impls.push(self.prove(StdTrait::Ord, ty, &[], span));
        }
        // `is_sorted_by_key` compares the keys by `PartialOrd::le`.
        if function == IterFunction::IsSortedByKey
            && let Some(key) = generic_args.types().nth(2)
        {
            impls.push(self.prove(StdTrait::PartialOrd, key, &[], span));
        }
        impls
    }

    /// The arguments of a call of the standard library's function `def_id`. One it takes as a
    /// type parameter bound by `IntoIterator` that is the program's or generic code's is made
    /// an iterator by its own `into_iter`, which the coercion's proof says.
    pub(super) fn std_arguments(
        &mut self,
        def_id: DefId,
        site: &CallSite<'tcx>,
        operands: CallOperands<'_>,
    ) -> Vec<Expression> {
        let tcx = self.resolver.tcx;
        let span = site.span;
        let into_iterator = tcx.get_diagnostic_item(sym::IntoIterator);
        let values = self.resolved_operands(operands);
        // `into_iter` is itself what makes the iterator.
        if into_iterator.is_some() && tcx.trait_of_assoc(def_id) == into_iterator {
            return values;
        }
        let identity = GenericArgs::identity_for_item(tcx, def_id);
        let clauses: Vec<_> = tcx
            .clauses_of(def_id)
            .instantiate(tcx, identity)
            .clauses
            .into_iter()
            .filter_map(|clause| clause.skip_normalization().as_trait_clause())
            .collect();
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(def_id)
                .instantiate_identity()
                .skip_normalization(),
        );
        let iterated: Vec<bool> = signature
            .inputs()
            .iter()
            .map(|input| {
                matches!(input.kind(), TyKind::Param(_))
                    && clauses.iter().any(|bound| {
                        Some(bound.def_id()) == into_iterator
                            && bound.self_ty().skip_binder() == *input
                    })
            })
            .collect();
        values
            .into_iter()
            .zip(site.operands.iter().copied())
            .enumerate()
            .map(|(index, (value, ty))| {
                if !iterated.get(index).copied().unwrap_or(false)
                    || !self.program_iterable(ty.peel_refs())
                {
                    return value;
                }
                let proof = self.prove(StdTrait::IntoIterator, ty, &[], span);
                Expression {
                    ty: self.made_iterator_type(ty, &value.ty, span),
                    span: value.span,
                    kind: ExpressionKind::Coerce {
                        kind: CoercionKind::IntoIterator {
                            proof: Box::new(proof),
                        },
                        operand: Box::new(value),
                    },
                }
            })
            .collect()
    }

    /// The type of the runtime's iterator a value of type `ty`, `resolved` in the IR, is made
    /// by its own `into_iter`: an iterator of its items, which owns the value where it has
    /// a destructor.
    fn made_iterator_type(&self, ty: Ty<'tcx>, resolved: &Type, span: Span) -> Type {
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

    /// Whether a value of type `ty` is iterated through its own impls rather than as a type of
    /// the standard library's: a type of the program's, a type parameter, or an associated type
    /// generic code names.
    fn program_iterable(&self, ty: Ty<'tcx>) -> bool {
        match ty.kind() {
            TyKind::Param(_) | TyKind::Alias(..) => true,
            TyKind::Adt(definition, _) => self.resolver.is_user(definition.did()),
            _ => false,
        }
    }

    pub(super) fn iterator_item_source_type(&self, site: &CallSite<'tcx>) -> Option<Ty<'tcx>> {
        let iterator = self.call_argument_source_type(site)?.peel_refs();
        self.iterator_item(iterator, TypingEnv::fully_monomorphized())
    }

    /// What `iterator` yields, as `typing_env` normalizes it.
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
        let projection = Ty::new_projection(tcx, IsRigid::No, item.def_id, [iterator]);
        tcx.try_normalize_erasing_regions(typing_env, Unnormalized::new_wip(projection))
            .ok()
    }

    /// Whether `ty` implements the standard trait `trait_id`.
    fn implements(&self, trait_id: StdTrait, ty: Ty<'tcx>) -> bool {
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
