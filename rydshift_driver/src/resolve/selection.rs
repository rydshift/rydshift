//! rustc's selected source for a trait obligation.

use rustc_attr_ir::LangItem;
use rustc_hir::def_id::DefId;
use rustc_infer::infer::{InferCtxt, TyCtxtInferExt};
use rustc_infer::traits::{Obligation, ObligationCause, PredicateObligation, PredicateObligations};
use rustc_middle::traits::{BuiltinImplSource, ImplSource};
use rustc_middle::ty::{
    self, GenericArgsRef, ParamEnv, TraitRef, Ty, TyCtxt, TyKind, TypeFoldable, TypeFolder,
    TypeSuperFoldable, TypeVisitableExt, TypingEnv,
};
use rustc_span::{Symbol, kw, sym};
use rustc_trait_selection::traits::query::evaluate_obligation::InferCtxtExt;
use rustc_trait_selection::traits::{ObligationCtxt, SelectionContext};
use rydshift_ir::operator::{BinaryOp, UnaryOp};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::traits::ViewTrait;

#[derive(Clone)]
pub(super) enum SelectedImpl<'tcx> {
    /// An impl written in some crate, with the arguments it is selected with.
    Impl {
        impl_id: DefId,
        arguments: GenericArgsRef<'tcx>,
    },
    Builtin {
        nested: Vec<TraitRef<'tcx>>,
    },
    Enclosing,
    Vtable,
}

pub(super) fn select_impl<'tcx>(
    tcx: TyCtxt<'tcx>,
    typing_env: TypingEnv<'tcx>,
    trait_ref: TraitRef<'tcx>,
) -> Option<SelectedImpl<'tcx>> {
    let trait_ref = revealed_obligation(tcx, trait_ref);
    // A bound that names no parameter but a lifetime, as `&'a str: Ord`, is a where clause
    // rustc prefers, but holds by an impl wherever it holds, as codegen proves it.
    let erased = tcx.erase_and_anonymize_regions(trait_ref);
    let (typing_env, trait_ref) =
        if !typing_env.param_env.is_empty() && !erased.has_non_region_param() {
            (TypingEnv::fully_monomorphized(), erased)
        } else {
            (typing_env, trait_ref)
        };
    let (infcx, param_env) = tcx.infer_ctxt().build_with_typing_env(typing_env);
    let obligation = Obligation::new(tcx, ObligationCause::dummy(), param_env, trait_ref);
    let mut selection = SelectionContext::new(&infcx);
    let source = match selection.select(&obligation) {
        Ok(Some(source)) => source,
        // A where clause that states the bound proves it, which selection leaves ambiguous
        // where an associated type's bound proves it too, as a derive's `T::Assoc: Clone` beside
        // `type Assoc: Bound` whose supertrait is `Clone`.
        Ok(None) if declares(tcx, param_env, trait_ref) => return Some(SelectedImpl::Enclosing),
        Ok(None) | Err(_) => return None,
    };
    Some(match source {
        ImplSource::UserDefined(data) => {
            // An argument of the impl only a where clause decides, as `Map`'s `B` that its `F:
            // FnMut(I::Item) -> B` does, is known once those are solved; the old solver leaves the
            // impl's regions as variables, which are erased below.
            if !solved(&infcx, &data.nested) {
                return None;
            }
            let arguments = infcx.deeply_resolve_ignoring_regions(data.args);
            if arguments.has_non_region_infer() {
                return None;
            }
            let arguments = tcx.erase_and_anonymize_regions(arguments);
            SelectedImpl::Impl {
                impl_id: data.impl_def_id,
                arguments,
            }
        }
        ImplSource::Param(_) => SelectedImpl::Enclosing,
        ImplSource::Builtin(source, nested) => match source {
            BuiltinImplSource::Object(_) | BuiltinImplSource::TraitUpcasting(_) => {
                SelectedImpl::Vtable
            }
            BuiltinImplSource::Trivial | BuiltinImplSource::Misc => SelectedImpl::Builtin {
                nested: resolved_nested(tcx, &infcx, nested)?,
            },
        },
    })
}

/// The trait bounds among `nested`, a builtin impl's obligations, once all of them are solved in
/// `infcx`: a bound may name a variable of `infcx` that only another obligation decides, as a
/// normalized projection does. None where they fail, or where a bound names a type none decides.
fn resolved_nested<'tcx>(
    tcx: TyCtxt<'tcx>,
    infcx: &InferCtxt<'tcx>,
    nested: PredicateObligations<'tcx>,
) -> Option<Vec<TraitRef<'tcx>>> {
    if !solved(infcx, &nested) {
        return None;
    }
    nested
        .into_iter()
        .filter_map(|obligation| obligation.predicate.as_trait_clause())
        .map(|clause| {
            let trait_ref = tcx
                .instantiate_bound_regions_with_erased(
                    infcx.deeply_resolve_ignoring_regions(clause),
                )
                .trait_ref;
            (!trait_ref.has_non_region_infer()).then(|| tcx.erase_and_anonymize_regions(trait_ref))
        })
        .collect()
}

/// Whether `obligations` hold together in `infcx`, which then knows each variable they decide. One
/// left ambiguous holds, as selection would leave it.
fn solved<'tcx>(infcx: &InferCtxt<'tcx>, obligations: &[PredicateObligation<'tcx>]) -> bool {
    let context = ObligationCtxt::new(infcx);
    context.register_obligations(obligations.iter().cloned());
    !context.try_evaluate_obligations().has_errors()
}

/// Whether `param_env` declares `trait_ref` as a bound of its own.
fn declares<'tcx>(tcx: TyCtxt<'tcx>, param_env: ParamEnv<'tcx>, trait_ref: TraitRef<'tcx>) -> bool {
    let wanted = tcx.erase_and_anonymize_regions(trait_ref);
    param_env.caller_bounds().any(|clause| {
        clause
            .as_trait_clause()
            .and_then(|bound| bound.no_bound_vars())
            .is_some_and(|bound| {
                bound.polarity == ty::ClausePolarity::Positive
                    && tcx.erase_and_anonymize_regions(bound.trait_ref) == wanted
            })
    })
}

/// Whether `clause` holds where `typing_env` sees it.
pub(super) fn holds<'tcx>(
    tcx: TyCtxt<'tcx>,
    typing_env: TypingEnv<'tcx>,
    clause: ty::Clause<'tcx>,
) -> bool {
    let (infcx, param_env) = tcx.infer_ctxt().build_with_typing_env(typing_env);
    let obligation = Obligation::new(
        tcx,
        ObligationCause::dummy(),
        param_env,
        clause.fold_with(&mut Revealed(tcx)),
    );
    infcx.predicate_must_hold_modulo_regions(&obligation)
}

/// An `impl Trait` obligation is proved for its hidden type, wherever the obligation names one:
/// selection matches an impl's types against the hidden ones, which an opaque type is not.
pub(super) fn revealed_obligation<'tcx>(
    tcx: TyCtxt<'tcx>,
    trait_ref: TraitRef<'tcx>,
) -> TraitRef<'tcx> {
    revealed(tcx, trait_ref)
}

/// `value` with each `impl Trait` it names as the type it hides: what a call is resolved to an
/// instance at, which rustc finds of the hidden types alone.
pub(super) fn revealed<'tcx, Value: TypeFoldable<TyCtxt<'tcx>>>(
    tcx: TyCtxt<'tcx>,
    value: Value,
) -> Value {
    value.fold_with(&mut Revealed(tcx))
}

/// Each `impl Trait` in `ty` as the type it hides, wherever it is: a future pinned in a box is
/// proved a future by the async body it hides.
pub(super) fn reveal_opaque<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Ty<'tcx> {
    ty.fold_with(&mut Revealed(tcx))
}

struct Revealed<'tcx>(TyCtxt<'tcx>);

impl<'tcx> TypeFolder<TyCtxt<'tcx>> for Revealed<'tcx> {
    fn cx(&self) -> TyCtxt<'tcx> {
        self.0
    }

    fn fold_ty(&mut self, ty: Ty<'tcx>) -> Ty<'tcx> {
        if let TyKind::Alias(_, alias) = ty.kind()
            && let Some(opaque) = alias.kind.try_to_opaque()
        {
            return self
                .0
                .type_of(opaque)
                .instantiate(self.0, alias.args)
                .skip_normalization()
                .fold_with(self);
        }
        ty.super_fold_with(self)
    }
}

/// Regions erased, and rigid aliases folded back to ordinary aliases.
/// Normalization marks leftover aliases rigid, and a where clause names the same alias without that mark.
pub(super) fn type_key<'tcx, Value: TypeFoldable<TyCtxt<'tcx>>>(
    tcx: TyCtxt<'tcx>,
    value: Value,
) -> Value {
    tcx.erase_and_anonymize_regions(value)
        .fold_with(&mut NonRigid(tcx))
}

struct NonRigid<'tcx>(TyCtxt<'tcx>);

impl<'tcx> TypeFolder<TyCtxt<'tcx>> for NonRigid<'tcx> {
    fn cx(&self) -> TyCtxt<'tcx> {
        self.0
    }

    fn fold_ty(&mut self, ty: Ty<'tcx>) -> Ty<'tcx> {
        let ty = ty.super_fold_with(self);
        match ty.kind() {
            ty::TyKind::Alias(ty::IsRigid::Yes, alias) => {
                Ty::new_alias(self.0, ty::IsRigid::No, *alias)
            }
            _ => ty,
        }
    }
}

/// A trait of `core` found by its path among the crate's traits, for one with no item that
/// names it.
fn core_trait(tcx: TyCtxt<'_>, trait_id: StdTrait) -> Option<DefId> {
    core_trait_at(tcx, trait_id.core_path()?)
}

impl<'tcx> super::Resolver<'tcx> {
    /// Cached `select_impl`, keyed on canonical `(effective_typing_env, effective_trait_ref)`.
    pub(in crate::resolve) fn select_impl(
        &self,
        typing_env: TypingEnv<'tcx>,
        trait_ref: TraitRef<'tcx>,
    ) -> Option<SelectedImpl<'tcx>> {
        let tcx = self.tcx;
        let revealed_ref = revealed_obligation(tcx, trait_ref);
        let erased = tcx.erase_and_anonymize_regions(revealed_ref);
        let (effective_env, effective_ref) =
            if !typing_env.param_env.is_empty() && !erased.has_non_region_param() {
                (TypingEnv::fully_monomorphized(), erased)
            } else {
                (typing_env, revealed_ref)
            };
        if effective_ref.has_infer() || effective_ref.has_placeholders() {
            return select_impl(tcx, effective_env, effective_ref);
        }
        let key = (
            effective_env,
            if effective_env.param_env.is_empty() {
                erased
            } else {
                effective_ref
            },
        );
        if let Some(cached) = self.caches.selected_impls.borrow().get(&key) {
            return cached.clone();
        }
        let selected = select_impl(tcx, effective_env, effective_ref);
        self.caches
            .selected_impls
            .borrow_mut()
            .insert(key, selected.clone());
        selected
    }

    /// Cached `holds`, keyed on `(typing_env, revealed_erased_clause)`.
    pub(in crate::resolve) fn holds(
        &self,
        typing_env: TypingEnv<'tcx>,
        clause: ty::Clause<'tcx>,
    ) -> bool {
        let tcx = self.tcx;
        let revealed_clause = clause.fold_with(&mut Revealed(tcx));
        let erased = tcx.erase_and_anonymize_regions(revealed_clause);
        if erased.has_infer() || erased.has_placeholders() {
            return holds(tcx, typing_env, revealed_clause);
        }
        let key = (typing_env, erased);
        if let Some(cached) = self.caches.holds.borrow().get(&key).copied() {
            return cached;
        }
        let result = holds(tcx, typing_env, revealed_clause);
        self.caches.holds.borrow_mut().insert(key, result);
        result
    }
}

/// The trait of `core` at `path`, as `std_path` writes it.
pub(super) fn core_trait_at(tcx: TyCtxt<'_>, path: &'static str) -> Option<DefId> {
    super::caches::cached_core_trait(path, || {
        let named = |name: &str| {
            tcx.crates(())
                .iter()
                .find(|krate| tcx.crate_name(**krate).as_str() == name)
                .copied()
        };
        let declaring = match path.split("::").next()? {
            "core" => super::caches::cached_core_crate(|| named("core"))?,
            other => named(other)?,
        };
        // The trait's own name rules out nearly every other, so the whole path, which is written
        // anew for each trait it is asked of, is written for the few left.
        let name = path.rsplit("::").next()?;
        tcx.traits(declaring)
            .iter()
            .find(|definition| {
                tcx.opt_item_name(**definition)
                    .is_some_and(|item| item.as_str() == name)
                    && super::paths::std_path(tcx, **definition) == path
            })
            .copied()
    })
}

/// The definition rustc knows for a standard trait, when selection can name it.
pub(super) fn std_trait_def(tcx: TyCtxt<'_>, trait_id: StdTrait) -> Option<DefId> {
    super::caches::cached_std_trait(trait_id, || std_trait_def_uncached(tcx, trait_id))
}

fn std_trait_def_uncached(tcx: TyCtxt<'_>, trait_id: StdTrait) -> Option<DefId> {
    let lang = tcx.lang_items();
    match trait_id {
        StdTrait::Clone => lang.clone_trait(),
        StdTrait::Copy => lang.copy_trait(),
        StdTrait::PartialEq => lang.eq_trait(),
        StdTrait::Eq => tcx.get_diagnostic_item(sym::Eq),
        StdTrait::PartialOrd => lang.partial_ord_trait(),
        StdTrait::Ord => tcx.get_diagnostic_item(sym::Ord),
        StdTrait::Hash => tcx.get_diagnostic_item(sym::Hash),
        StdTrait::Default => tcx.get_diagnostic_item(sym::Default),
        StdTrait::Iterator => lang.iterator_trait(),
        StdTrait::Sized => lang.sized_trait(),
        StdTrait::MetaSized => lang.meta_sized_trait(),
        StdTrait::Binary(op) => match op {
            BinaryOp::Add => lang.add_trait(),
            BinaryOp::Sub => lang.sub_trait(),
            BinaryOp::Mul => lang.mul_trait(),
            BinaryOp::Div => lang.div_trait(),
            BinaryOp::Rem => lang.rem_trait(),
            BinaryOp::BitAnd => lang.bitand_trait(),
            BinaryOp::BitOr => lang.bitor_trait(),
            BinaryOp::BitXor => lang.bitxor_trait(),
            BinaryOp::Shl => lang.shl_trait(),
            BinaryOp::Shr => lang.shr_trait(),
            BinaryOp::Eq
            | BinaryOp::Ne
            | BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge => None,
        },
        StdTrait::Assign(op) => match op {
            BinaryOp::Add => lang.add_assign_trait(),
            BinaryOp::Sub => lang.sub_assign_trait(),
            BinaryOp::Mul => lang.mul_assign_trait(),
            BinaryOp::Div => lang.div_assign_trait(),
            BinaryOp::Rem => lang.rem_assign_trait(),
            BinaryOp::BitAnd => lang.bitand_assign_trait(),
            BinaryOp::BitOr => lang.bitor_assign_trait(),
            BinaryOp::BitXor => lang.bitxor_assign_trait(),
            BinaryOp::Shl => lang.shl_assign_trait(),
            BinaryOp::Shr => lang.shr_assign_trait(),
            BinaryOp::Eq
            | BinaryOp::Ne
            | BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge => None,
        },
        StdTrait::Unary(UnaryOp::Neg) => lang.neg_trait(),
        StdTrait::Unary(UnaryOp::Not) => lang.not_trait(),
        StdTrait::Deref => lang.deref_trait(),
        StdTrait::DerefMut => lang.deref_mut_trait(),
        StdTrait::Index => lang.index_trait(),
        StdTrait::IndexMut => lang.index_mut_trait(),
        StdTrait::From => lang.from_trait(),
        StdTrait::FromStr => tcx
            .get_diagnostic_item(Symbol::intern("from_str_method"))
            .and_then(|method| tcx.trait_of_assoc(method)),
        StdTrait::TryFrom => tcx.get_diagnostic_item(sym::TryFrom),
        StdTrait::Into => tcx.get_diagnostic_item(sym::Into),
        StdTrait::TryInto => tcx.get_diagnostic_item(sym::TryInto),
        StdTrait::IntoIterator => tcx.get_diagnostic_item(sym::IntoIterator),
        StdTrait::FromIterator => tcx.get_diagnostic_item(sym::FromIterator),
        StdTrait::Drop => lang.drop_trait(),
        StdTrait::Future => lang.future_trait(),
        StdTrait::Try | StdTrait::FromResidual | StdTrait::Residual => core_trait(tcx, trait_id),
        StdTrait::Fn => lang.fn_trait(),
        StdTrait::FnMut => lang.fn_mut_trait(),
        StdTrait::FnOnce => lang.fn_once_trait(),
        StdTrait::Error => tcx.get_diagnostic_item(Symbol::intern("Error")),
        StdTrait::Destruct => lang.destruct_trait(),
        StdTrait::Send => tcx.get_diagnostic_item(sym::Send),
        StdTrait::Sync => tcx.get_diagnostic_item(sym::Sync),
        StdTrait::UnwindSafe => tcx.get_diagnostic_item(Symbol::intern("unwind_safe_trait")),
        StdTrait::RefUnwindSafe => tcx.get_diagnostic_item(Symbol::intern("ref_unwind_safe_trait")),
        StdTrait::Unpin => lang.unpin_trait(),
        StdTrait::ConstParamTy => lang.const_param_ty_trait(),
        StdTrait::DerefPure => lang.deref_pure_trait(),
        StdTrait::Freeze => lang.get(LangItem::Freeze),
        StdTrait::Tuple => lang.get(LangItem::Tuple),
        StdTrait::Termination => lang.get(LangItem::Termination),
        StdTrait::Wake => tcx.get_diagnostic_item(Symbol::intern("Wake")),
        StdTrait::Any => tcx.get_diagnostic_item(Symbol::intern("Any")),
        StdTrait::ToString => tcx.get_diagnostic_item(Symbol::intern("ToString")),
        StdTrait::BuildHasher => tcx.get_diagnostic_item(Symbol::intern("BuildHasher")),
        StdTrait::DoubleEndedIterator => {
            tcx.get_diagnostic_item(Symbol::intern("DoubleEndedIterator"))
        }
        StdTrait::FusedIterator
        | StdTrait::TrustedLen
        | StdTrait::ExactSizeIterator
        | StdTrait::Sum
        | StdTrait::Product
        | StdTrait::Extend
        | StdTrait::Hasher
        | StdTrait::FmtWrite
        | StdTrait::IoWrite
        | StdTrait::RangeBounds
        | StdTrait::SliceIndex
        | StdTrait::AtomicPrimitive
        | StdTrait::LocalWake
        | StdTrait::Descriptor(_) => core_trait(tcx, trait_id),
        StdTrait::ToOwned => tcx.get_diagnostic_item(Symbol::intern("ToOwned")),
        StdTrait::IoRead => tcx.get_diagnostic_item(Symbol::intern("IoRead")),
        StdTrait::BufRead => tcx.get_diagnostic_item(Symbol::intern("IoBufRead")),
        StdTrait::Seek => tcx.get_diagnostic_item(Symbol::intern("IoSeek")),
        StdTrait::View(ViewTrait::AsRef) => tcx.get_diagnostic_item(sym::AsRef),
        StdTrait::View(ViewTrait::AsMut) => tcx.get_diagnostic_item(sym::AsMut),
        StdTrait::View(ViewTrait::Borrow) => tcx.get_diagnostic_item(sym::Borrow),
        StdTrait::View(ViewTrait::BorrowMut) => {
            tcx.get_diagnostic_item(Symbol::intern("BorrowMut"))
        }
        StdTrait::TrivialClone => lang.trivial_clone_trait(),
        StdTrait::StructuralPartialEq => lang.structural_peq_trait(),
        StdTrait::Fmt(FmtTrait::Debug) => tcx.get_diagnostic_item(sym::Debug),
        StdTrait::Fmt(FmtTrait::Display) => tcx.get_diagnostic_item(sym::Display),
        StdTrait::Fmt(
            FmtTrait::Octal
            | FmtTrait::LowerHex
            | FmtTrait::UpperHex
            | FmtTrait::Binary
            | FmtTrait::LowerExp
            | FmtTrait::UpperExp
            | FmtTrait::Pointer,
        ) => None,
    }
}

/// Generic arguments for an obligation: the self type, the supplied arguments, then each
/// parameter's default. A trait such as `PartialEq<Rhs = Self>` is not well-formed with `Self` alone.
pub(super) fn obligation_arguments<'tcx>(
    tcx: TyCtxt<'tcx>,
    def_id: DefId,
    self_ty: Ty<'tcx>,
    arguments: &[Ty<'tcx>],
) -> GenericArgsRef<'tcx> {
    let mut supplied = arguments.iter().copied();
    ty::GenericArgs::for_item(tcx, def_id, |parameter, built| match parameter.kind {
        ty::GenericParamDefKind::Lifetime => tcx.lifetimes.re_erased.into(),
        ty::GenericParamDefKind::Type { .. } if parameter.name == kw::SelfUpper => self_ty.into(),
        ty::GenericParamDefKind::Type { .. } => supplied.next().map_or_else(
            || parameter_default(tcx, parameter, built),
            ty::GenericArg::from,
        ),
        ty::GenericParamDefKind::Const { .. } => parameter_default(tcx, parameter, built),
    })
}

fn parameter_default<'tcx>(
    tcx: TyCtxt<'tcx>,
    parameter: &ty::GenericParamDef,
    built: &[ty::GenericArg<'tcx>],
) -> ty::GenericArg<'tcx> {
    parameter
        .default_value(tcx)
        .map(|default| default.instantiate(tcx, built).skip_normalization())
        .unwrap_or_else(|| parameter.to_error(tcx))
}
