//! A sum, a product or an extend through the record of a bound or of an impl of the crate's.

use rustc_middle::ty::{GenericArgsRef, TraitRef};

use super::super::body::BodyResolver;
use super::super::selection::std_trait_def;
use super::site::CallSite;
use crate::ir::call::{
    Call, CallItem, ProofSource, StdTraitMethod, StdTraitMethodName, TraitId, TraitMethodId,
};
use crate::ir::std_item::iter::IterFunction;
use crate::ir::std_item::vec::VecFunction;
use crate::ir::std_item::{StdItem, StdTrait};

/// A method generic over an iterator or an iterable, whose trait a type implements to be
/// made of the items, or to take them in.
#[derive(Clone, Copy)]
enum Accumulation {
    Sum,
    Product,
    Extend,
}

impl Accumulation {
    fn of(item: StdItem) -> Option<Self> {
        if item == StdItem::Iter(IterFunction::Sum) {
            Some(Self::Sum)
        } else if item == StdItem::Iter(IterFunction::Product) {
            Some(Self::Product)
        } else if item == StdItem::Vec(VecFunction::Extend) {
            Some(Self::Extend)
        } else {
            None
        }
    }

    const fn trait_and_method(self) -> (StdTrait, StdTraitMethodName) {
        match self {
            Self::Sum => (StdTrait::Sum, StdTraitMethodName::Sum),
            Self::Product => (StdTrait::Product, StdTraitMethodName::Product),
            Self::Extend => (StdTrait::Extend, StdTraitMethodName::Extend),
        }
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
        let tcx = self.resolver.tcx;
        let span = site.span;
        let mut types = generic_args.types();
        // `sum` and `product` are `Iterator`'s, generic over what they make, which takes the
        // iterator's items; `extend` is the trait's own, generic over what it takes in.
        let (self_ty, argument, taken, taken_trait) = match accumulation {
            Accumulation::Sum | Accumulation::Product => {
                let iterator = types.next()?;
                let made = types.next()?;
                let item = self.iterator_item(iterator, self.typing_env)?;
                (made, item, iterator, StdTrait::Iterator)
            }
            Accumulation::Extend => {
                let extended = types.next()?;
                let element = types.next()?;
                let iterable = types.next()?;
                (extended, element, iterable, StdTrait::IntoIterator)
            }
        };
        let (trait_id, method) = accumulation.trait_and_method();
        let definition = std_trait_def(tcx, trait_id)?;
        let proof = self.selected_proof(TraitRef::new(tcx, definition, [self_ty, argument]), span);
        if matches!(proof.source, ProofSource::Standard | ProofSource::Builtin) {
            return None;
        }
        let taken_proof = self.prove(taken_trait, taken, &[], span);
        Some(Call {
            item: CallItem::TraitMethod {
                trait_id: TraitId::Std(trait_id),
                method: TraitMethodId::Std(StdTraitMethod { trait_id, method }),
            },
            type_arguments: vec![
                self.ty(self_ty, span),
                self.ty(argument, span),
                self.ty(taken, span),
            ],
            const_arguments: Vec::new(),
            proofs: vec![proof, taken_proof],
            layouts: None,
        })
    }
}
