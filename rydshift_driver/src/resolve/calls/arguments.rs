//! The arguments of a call of the standard library's, made what its function takes.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{EarlyBinder, GenericArgs, GenericArgsRef, TraitRef, Ty, TyKind};
use rustc_span::sym;
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::{Type, Tys};

use super::super::body::BodyResolver;
use super::super::paths::std_path;
use super::super::selection::std_trait_def;
use super::site::{CallOperands, CallSite};

/// What a function of the standard library takes a type parameter as.
#[derive(Clone, Copy)]
enum Taken {
    /// An `impl IntoIterator`.
    Iterable,
    /// An `impl RangeBounds<T>`, by the clause at this index.
    Range(usize),
    /// What indexes a slice or text: an `impl SliceIndex`, or the index of `Index` itself.
    Index,
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The arguments of a call of the standard library's function `def_id` at `generic_args`.
    /// One it takes as a type parameter bound by `IntoIterator` that is the program's or generic
    /// code's, or that `from_iter` is handed and is no iterator, is made an iterator by its own
    /// `into_iter`, which the coercion's proof says. One it
    /// takes as a type parameter bound by `RangeBounds` that is no range of the runtime's, such as
    /// a pair of bounds, is made one by its own ends.
    pub(super) fn std_arguments(
        &mut self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        site: &CallSite<'tcx>,
        operands: CallOperands<'_>,
    ) -> Vec<Expression> {
        let tcx = self.resolver.tcx;
        let span = site.span;
        let into_iterator = tcx.get_diagnostic_item(sym::IntoIterator);
        let range_bounds = std_trait_def(tcx, StdTrait::RangeBounds);
        let values = self.resolved_operands(operands);
        // `into_iter` is itself what makes the iterator.
        if into_iterator.is_some() && tcx.trait_of_assoc(def_id) == into_iterator {
            return values;
        }
        // `from_iter` steps what it is handed through that one's `into_iter`, as Rust's does.
        let gathers = tcx.trait_of_assoc(def_id).is_some()
            && tcx.trait_of_assoc(def_id) == tcx.get_diagnostic_item(sym::FromIterator);
        let indexes = matches!(
            tcx.trait_of_assoc(def_id)
                .and_then(|trait_id| StdTrait::parse(&std_path(tcx, trait_id))),
            Some(StdTrait::Index | StdTrait::IndexMut)
        );
        let identity = GenericArgs::identity_for_item(tcx, def_id);
        let clauses: Vec<_> = self
            .resolver
            .clauses(def_id, identity)
            .into_iter()
            .filter_map(|clause| clause.as_trait_clause())
            .collect();
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(def_id)
                .instantiate_identity()
                .skip_normalization(),
        );
        let taken: Vec<Option<Taken>> = signature
            .inputs()
            .iter()
            .map(|input| {
                if !matches!(input.kind(), TyKind::Param(_)) {
                    return None;
                }
                // The index of `Index` is the trait's own parameter, its second.
                if indexes && identity.types().nth(1) == Some(*input) {
                    return Some(Taken::Index);
                }
                clauses.iter().enumerate().find_map(|(index, bound)| {
                    if bound.self_ty().skip_binder() != *input {
                        None
                    } else if Some(bound.def_id()) == into_iterator {
                        Some(Taken::Iterable)
                    } else if Some(bound.def_id()) == range_bounds {
                        Some(Taken::Range(index))
                    } else if std_path(tcx, bound.def_id()) == "core::slice::index::SliceIndex" {
                        Some(Taken::Index)
                    } else {
                        None
                    }
                })
            })
            .collect();
        values
            .into_iter()
            .zip(site.operands.iter().copied())
            .enumerate()
            .map(
                |(index, (value, ty))| match taken.get(index).copied().flatten() {
                    Some(Taken::Iterable)
                        if self.program_iterable(ty.peel_refs())
                            || gathers && !self.implements(StdTrait::Iterator, ty) =>
                    {
                        let proof = self.prove(StdTrait::IntoIterator, ty, &[], span);
                        let extensions = self
                            .iterator_made_by(ty)
                            .map(|made| self.iterator_extensions(made, span))
                            .unwrap_or_default();
                        Expression {
                            ty: self.made_iterator_type(ty, &value.ty, span),
                            span: value.span,
                            kind: ExpressionKind::Coerce {
                                kind: CoercionKind::IntoIterator {
                                    proof: Box::new(proof),
                                    extensions,
                                },
                                operand: Box::new(value),
                            },
                        }
                    }
                    Some(Taken::Range(clause)) if !self.runtime_range(ty) => {
                        let Some(bound) = clauses.get(clause) else {
                            return value;
                        };
                        // What the range is of, as the call instantiates the function's clause.
                        let item = EarlyBinder::bind(tcx, bound.skip_binder().trait_ref)
                            .instantiate(tcx, generic_args)
                            .skip_normalization()
                            .args
                            .type_at(1);
                        let proof = self
                            .selected_proof(TraitRef::new(tcx, bound.def_id(), [ty, item]), span);
                        Expression {
                            ty: Type::Std(StdType::RangeView, Tys::new(vec![self.ty(item, span)])),
                            span: value.span,
                            kind: ExpressionKind::Coerce {
                                kind: CoercionKind::RangeBounds {
                                    proof: Box::new(proof),
                                },
                                operand: Box::new(value),
                            },
                        }
                    }
                    // A pair of bounds indexes as the range `slice::range` makes of it.
                    Some(Taken::Index) if self.bound_pair(ty) => {
                        let Some(definition) = range_bounds else {
                            return value;
                        };
                        let usize = tcx.types.usize;
                        let proof =
                            self.selected_proof(TraitRef::new(tcx, definition, [ty, usize]), span);
                        Expression {
                            ty: Type::Std(StdType::RangeView, Tys::new(vec![self.ty(usize, span)])),
                            span: value.span,
                            kind: ExpressionKind::Coerce {
                                kind: CoercionKind::RangeBounds {
                                    proof: Box::new(proof),
                                },
                                operand: Box::new(value),
                            },
                        }
                    }
                    Some(Taken::Iterable | Taken::Range(_) | Taken::Index) | None => value,
                },
            )
            .collect()
    }

    /// Whether `ty` is a pair of bounds.
    fn bound_pair(&self, ty: Ty<'tcx>) -> bool {
        let TyKind::Tuple(parts) = ty.kind() else {
            return false;
        };
        parts.len() == 2
            && parts.iter().all(|part| {
                matches!(part.kind(), TyKind::Adt(adt, _)
                    if StdType::parse(&std_path(self.resolver.tcx, adt.did())) == Some(StdType::Bound))
            })
    }

    /// Whether `ty` is one of the ranges the runtime's functions take as they are.
    fn runtime_range(&self, ty: Ty<'tcx>) -> bool {
        let TyKind::Adt(adt, _) = ty.kind() else {
            return false;
        };
        matches!(
            StdType::parse(&std_path(self.resolver.tcx, adt.did())),
            Some(
                StdType::Range
                    | StdType::RangeInclusive
                    | StdType::RangeFrom
                    | StdType::RangeTo
                    | StdType::RangeToInclusive
                    | StdType::RangeFull
            )
        )
    }
}
