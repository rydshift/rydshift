//! A sum, a product, an extend or a collection through the record of a bound or of an impl of
//! the crate's.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgsRef, TraitRef, Ty, TyKind};
use rustc_span::{Span, sym};
use rydshift_ir::call::std_methods::{StdTraitMethod, StdTraitMethodName};
use rydshift_ir::call::{Call, CallItem, ProofSource, TraitId, TraitMethodId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::std_sites::IteratorsSite;
use rydshift_ir::symbol::{CallerLocation, StdPanicSite};

use rydshift_ir::expression::ExpressionKind;
use rydshift_ir::provided::ProvidedMethod;

use super::super::body::BodyResolver;
use super::super::paths::std_path;
use super::super::selection::std_trait_def;
use super::site::{CallOperands, CallSite};

/// A method generic over an iterator or an iterable, whose trait a type implements to be
/// made of the items, or to take them in.
#[derive(Clone, Copy)]
enum Accumulation {
    Sum,
    Product,
    Extend,
    /// `extend_one` and `extend_reserve`, which every impl's record or witness carries, the
    /// standard library's among them, Rust's defaults where an impl writes neither.
    ExtendOne,
    ExtendReserve,
}

impl Accumulation {
    fn of(item: StdItem) -> Option<Self> {
        if item == StdItem::Iter(IterFunction::Sum) {
            Some(Self::Sum)
        } else if item == StdItem::Iter(IterFunction::Product) {
            Some(Self::Product)
        } else if item == StdItem::Vec(VecFunction::Extend) {
            Some(Self::Extend)
        } else if item == StdItem::Vec(VecFunction::ExtendOne) {
            Some(Self::ExtendOne)
        } else if item == StdItem::Vec(VecFunction::ExtendReserve) {
            Some(Self::ExtendReserve)
        } else {
            None
        }
    }

    /// The accumulation `Sum::sum` or `Product::product`, `method`, is, where it is one.
    fn of_method(method: StdTraitMethodName) -> Option<Self> {
        if method == StdTraitMethodName::Sum {
            Some(Self::Sum)
        } else if method == StdTraitMethodName::Product {
            Some(Self::Product)
        } else {
            None
        }
    }

    const fn method(self) -> StdTraitMethod {
        let (trait_id, method) = match self {
            Self::Sum => (StdTrait::Sum, StdTraitMethodName::Sum),
            Self::Product => (StdTrait::Product, StdTraitMethodName::Product),
            Self::Extend => (StdTrait::Extend, StdTraitMethodName::Extend),
            Self::ExtendOne => (StdTrait::Extend, StdTraitMethodName::ExtendOne),
            Self::ExtendReserve => (StdTrait::Extend, StdTraitMethodName::ExtendReserve),
        };
        StdTraitMethod { trait_id, method }
    }
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// `Iterator::sum` or `product` into a type, or `Extend::extend` of one, whose impl a bound
    /// hands in or the crate writes: a call of that impl's method, which is handed the iterator
    /// or the iterable and its record. A standard library's impl stays the call it is.
    pub(super) fn recorded_accumulation(
        &self,
        item: StdItem,
        generic_args: GenericArgsRef<'tcx>,
        site: &CallSite<'tcx>,
    ) -> Option<Call> {
        let accumulation = Accumulation::of(item)?;
        let mut types = generic_args.types();
        if let Accumulation::ExtendOne | Accumulation::ExtendReserve = accumulation {
            let extended = types.next()?;
            let element = types.next()?;
            return Some(self.extension_method_call(
                accumulation.method(),
                [extended, element],
                site.fn_span,
            ));
        }
        // `sum` and `product` are `Iterator`'s, generic over what they make, which takes the
        // iterator's items, and hand the impl where they call it; `extend` is the trait's own,
        // generic over what it takes in, handed where it is called.
        let handed = match accumulation {
            Accumulation::Sum => {
                CallerLocation::Std(StdPanicSite::Iterators(IteratorsSite::SumSum))
            }
            Accumulation::Product => {
                CallerLocation::Std(StdPanicSite::Iterators(IteratorsSite::ProductProduct))
            }
            Accumulation::Extend | Accumulation::ExtendOne | Accumulation::ExtendReserve => {
                self.caller(site.fn_span)
            }
        };
        let (self_ty, argument, taken, taken_trait) = match accumulation {
            Accumulation::Sum | Accumulation::Product => {
                let iterator = types.next()?;
                let made = types.next()?;
                let item = self.iterator_item(iterator, self.typing_env)?;
                (made, item, iterator, StdTrait::Iterator)
            }
            Accumulation::ExtendOne | Accumulation::ExtendReserve => return None,
            Accumulation::Extend => {
                let extended = types.next()?;
                let element = types.next()?;
                let iterable = types.next()?;
                (extended, element, iterable, StdTrait::IntoIterator)
            }
        };
        self.recorded_call(
            accumulation.method(),
            [self_ty, argument, taken],
            taken_trait,
            site.span,
            Some(handed),
        )
    }

    /// `Iterator::collect`, or `FromIterator::from_iter`, the method `def_id`, into a type whose
    /// `FromIterator` a bound hands in or the crate writes: a call of that impl's `from_iter`,
    /// handed the iterable and its record. A standard library's impl stays the call it is.
    pub(super) fn recorded_collection(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        site: &CallSite<'tcx>,
    ) -> Option<Call> {
        let tcx = self.resolver.tcx;
        let mut types = generic_args.types();
        // `collect` is `Iterator`'s, generic over what it makes of the iterator; `from_iter` is
        // the trait's own, generic over the iterable it takes.
        let collecting = tcx.trait_of_assoc(def_id) == tcx.get_diagnostic_item(sym::Iterator);
        // `from_iter` is handed where it is called, which an impl that tracks its caller
        // reports: `collect`'s call of it, or the call's own.
        let handed = if collecting {
            CallerLocation::Std(StdPanicSite::Iterators(IteratorsSite::CollectFromIter))
        } else {
            self.caller(site.fn_span)
        };
        let (collected, item, taken) = if collecting {
            let iterator = types.next()?;
            let collected = types.next()?;
            (
                collected,
                self.iterator_item(iterator, self.typing_env)?,
                iterator,
            )
        } else {
            let collected = types.next()?;
            let item = types.next()?;
            (collected, item, types.next()?)
        };
        let method = StdTraitMethod {
            trait_id: StdTrait::FromIterator,
            method: StdTraitMethodName::FromIterator,
        };
        self.recorded_call(
            method,
            [collected, item, taken],
            StdTrait::IntoIterator,
            site.span,
            Some(handed),
        )
    }

    /// `Sum::sum` or `Product::product`, `method`, called as itself at `generic_args`: the impl's
    /// method where a bound hands it in or the crate writes it, and otherwise the iterator's own
    /// `sum` or `product` into the type, which is what the standard library's impls are.
    pub(super) fn explicit_accumulation(
        &mut self,
        method: StdTraitMethod,
        generic_args: GenericArgsRef<'tcx>,
        site: &CallSite<'tcx>,
        operands: CallOperands<'_>,
    ) -> Option<ExpressionKind> {
        let tcx = self.resolver.tcx;
        let mut types = generic_args.types();
        let (made, item, iterator) = (types.next()?, types.next()?, types.next()?);
        if let Some(call) = self.recorded_call(
            method,
            [made, item, iterator],
            StdTrait::Iterator,
            site.span,
            Some(self.caller(site.fn_span)),
        ) {
            return Some(ExpressionKind::Call {
                call,
                arguments: self.resolved_operands(operands),
            });
        }
        let (provided, function) = match Accumulation::of_method(method.method)? {
            Accumulation::Sum => (ProvidedMethod::Sum, IterFunction::Sum),
            Accumulation::Product => (ProvidedMethod::Product, IterFunction::Product),
            // `extend` and its kin are no methods of `Sum` or `Product`.
            Accumulation::Extend | Accumulation::ExtendOne | Accumulation::ExtendReserve => {
                return None;
            }
        };
        let accumulated = self.resolver.provided_def(provided)?;
        let arguments = tcx.mk_args(&[iterator.into(), made.into()]);
        let std_item = StdItem::Iter(function);
        Some(ExpressionKind::Call {
            call: Call {
                item: CallItem::Std(std_item),
                type_arguments: Vec::new(),
                selected_self_ty: None,
                const_arguments: Vec::new(),
                proofs: self.std_impls(std_item, accumulated, arguments, site),
                layouts: self.requirement_site(accumulated, arguments, site.span),
                caller: None,
                site: None,
                provided: None,
            },
            arguments: self.std_arguments(accumulated, arguments, site, operands),
        })
    }

    /// A call of `method` of the impl of its trait for `self_ty` over `argument`, when a bound
    /// or the crate makes it: handed `taken`, which `taken_trait`'s record says how to step.
    /// `Extend::extend_one` or `extend_reserve` of `extended`, a call of the method of the
    /// impl the call selects, whose record or witness carries Rust's default where it writes none.
    fn extension_method_call(
        &self,
        method: StdTraitMethod,
        [extended, element]: [Ty<'tcx>; 2],
        span: Span,
    ) -> Call {
        let tcx = self.resolver.tcx;
        let proof = std_trait_def(tcx, method.trait_id).map_or_else(
            || self.prove(method.trait_id, extended, &[element], span),
            |definition| {
                self.selected_proof(TraitRef::new(tcx, definition, [extended, element]), span)
            },
        );
        Call {
            item: CallItem::TraitMethod {
                trait_id: TraitId::Std(method.trait_id),
                method: TraitMethodId::Std(method),
            },
            type_arguments: vec![self.ty(extended, span), self.ty(element, span)],
            selected_self_ty: None,
            const_arguments: Vec::new(),
            proofs: vec![proof],
            layouts: None,
            caller: None,
            // An impl's own that tracks its caller reports the call.
            site: Some(self.caller(span)),
            provided: None,
        }
    }

    fn recorded_call(
        &self,
        method: StdTraitMethod,
        [self_ty, argument, taken]: [Ty<'tcx>; 3],
        taken_trait: StdTrait,
        span: Span,
        handed: Option<CallerLocation>,
    ) -> Option<Call> {
        let tcx = self.resolver.tcx;
        let definition = std_trait_def(tcx, method.trait_id)?;
        let proof = self.selected_proof(TraitRef::new(tcx, definition, [self_ty, argument]), span);
        // A tuple's standard impl is each field's `Default` and `Extend`, which its record steps
        // through as any other's, and a buffer of text or of a path views each item it takes.
        let path_buffer = matches!(self_ty.kind(), TyKind::Adt(adt, _)
        if matches!(
            PathType::parse(&std_path(tcx, adt.did())),
            Some(PathType::OsString | PathType::PathBuf)
        ));
        if matches!(proof.source, ProofSource::Standard | ProofSource::Builtin)
            && !matches!(self_ty.kind(), TyKind::Tuple(fields) if !fields.is_empty())
            && !path_buffer
        {
            return None;
        }
        let taken_proof = self.prove(taken_trait, taken, &[], span);
        Some(Call {
            item: CallItem::TraitMethod {
                trait_id: TraitId::Std(method.trait_id),
                method: TraitMethodId::Std(method),
            },
            type_arguments: vec![
                self.ty(self_ty, span),
                self.ty(argument, span),
                self.ty(taken, span),
            ],
            selected_self_ty: None,
            const_arguments: Vec::new(),
            proofs: vec![proof, taken_proof],
            layouts: None,
            caller: None,
            site: handed,
            provided: None,
        })
    }
}
