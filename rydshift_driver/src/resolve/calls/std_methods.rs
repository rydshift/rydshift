//! A call of a method of a standard trait, through the proof of the impl it selects.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgsRef, TraitRef as RustTraitRef, TyKind};
use rustc_span::sym;
use rydshift_ir::call::{
    Call, CallItem, ProofSource, RangeBoundsMethod, StdTraitMethod, StdTraitMethodName, TraitId,
    TraitMethodId,
};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::collection::CollectionFunction;
use rydshift_ir::std_item::io::{IoFunction, IoStream, IoWriteMethod};
use rydshift_ir::std_item::{StdItem, StdTrait, StdType};

use super::super::body::BodyResolver;
use super::super::paths::std_path;
use super::non_zero::non_zero_function;
use super::site::{CallOperands, CallSite};

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// Whether `method` is one of `fmt::Write` on a `String` or a `Formatter`, or of `io::Write`
    /// on a standard stream or its lock: a writer of the standard library's, which is a function
    /// of its own rather than a call through the impl a bound or the crate hands.
    pub(super) fn writes_to_std_writer(
        &self,
        method: StdTraitMethod,
        generic_args: GenericArgsRef<'tcx>,
    ) -> bool {
        let Some(writer) = generic_args.types().next() else {
            return false;
        };
        let TyKind::Adt(adt, _) = writer.peel_refs().kind() else {
            return false;
        };
        let Some(writer) = StdType::parse(&std_path(self.resolver.tcx, adt.did())) else {
            return false;
        };
        if method.trait_id == StdTrait::FmtWrite {
            matches!(writer, StdType::String | StdType::Formatter)
        } else {
            method.trait_id == StdTrait::IoWrite && IoStream::of_writer(writer).is_some()
        }
    }

    /// A method of `io::Write` on a handle of a standard stream or its lock, by reference or
    /// not: a write to that stream.
    pub(super) fn io_write_item(
        &self,
        path: &str,
        generic_args: GenericArgsRef<'tcx>,
    ) -> Option<StdItem> {
        let method = IoWriteMethod::parse(path)?;
        let TyKind::Adt(adt, _) = generic_args.types().next()?.peel_refs().kind() else {
            return None;
        };
        let stream = IoStream::of_writer(StdType::parse(&std_path(self.resolver.tcx, adt.did()))?)?;
        Some(StdItem::Io(IoFunction::Write(stream, method)))
    }

    /// The call of `method`, the method `def_id` of a standard trait, at `generic_args`: the
    /// unsupported call it is reported as where it cannot be made.
    pub(super) fn std_trait_method_call(
        &mut self,
        method: StdTraitMethod,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        site: &CallSite<'tcx>,
        operands: CallOperands<'_>,
    ) -> Result<ExpressionKind, Box<Expression>> {
        let span = site.span;
        // A conversion between a `NonZero` and its integer is the integer's own, checked where
        // it may be zero.
        if let Some(function) = self.non_zero_conversion(method.method, generic_args) {
            return Ok(non_zero_function(
                function,
                self.std_arguments(def_id, generic_args, site, operands),
            ));
        }
        // A collection whose impl a bound hands in or the crate writes is made by that impl.
        if method.method == StdTraitMethodName::FromIterator
            && let Some(call) = self.recorded_collection(def_id, generic_args, site)
        {
            return Ok(ExpressionKind::Call {
                call,
                arguments: self.resolved_operands(operands),
            });
        }
        let mut types = generic_args.types();
        let Some(self_ty) = types.next() else {
            return Err(Box::new(
                self.unsupported_call(site, "a standard trait call without Self"),
            ));
        };
        let self_ty = match method.method {
            StdTraitMethodName::From | StdTraitMethodName::FromIterator => {
                self.ty(site.output, span)
            }
            StdTraitMethodName::Into
            | StdTraitMethodName::Deref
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
            | StdTraitMethodName::Sum
            | StdTraitMethodName::Product
            | StdTraitMethodName::Extend
            | StdTraitMethodName::TypeId
            | StdTraitMethodName::Source
            | StdTraitMethodName::Hasher(_)
            | StdTraitMethodName::Write(_)
            | StdTraitMethodName::IoWrite(_)
            | StdTraitMethodName::IoRead(_)
            | StdTraitMethodName::BufRead(_)
            | StdTraitMethodName::Seek(_)
            | StdTraitMethodName::RangeBounds(_)
            | StdTraitMethodName::Report => self.ty(self_ty, span),
        };
        let trait_ref = TraitRef {
            trait_id: TraitId::Std(method.trait_id),
            self_ty,
            arguments: types.map(|ty| self.ty(ty, span)).collect(),
        };
        let Some(trait_def) = self.resolver.tcx.trait_of_assoc(def_id) else {
            return Err(Box::new(
                self.unsupported_call(site, "a trait method without its trait"),
            ));
        };
        let trait_arguments = self.resolver.tcx.mk_args_from_iter(
            generic_args
                .iter()
                .take(self.resolver.tcx.generics_of(trait_def).count()),
        );
        let selected = RustTraitRef::new(self.resolver.tcx, trait_def, trait_arguments);
        let mut proof = self.selected_proof(selected, span);
        // `Iterator::collect` is proved for the iterator it is called on. An iterator
        // of this crate, or one behind a bound, keeps that proof: it says how the
        // iterator yields. The collection it is gathered into is a standard one.
        let yields = (self.resolver.tcx.get_diagnostic_item(sym::Iterator) == Some(trait_def)
            && !matches!(proof.source, ProofSource::Standard | ProofSource::Builtin))
        .then(|| proof.clone());
        if yields.is_some() {
            proof.source = ProofSource::Standard;
        }
        proof.trait_ref = trait_ref.clone();
        // A collection built from values is handed what it builds itself with, and a
        // map or a set of the tree the layout it sorts them by.
        let built = self.built_collection(method.method, site.output, span);
        let layouts = built
            .and_then(|(kind, collection)| self.building_layouts(kind, collection, span))
            .or_else(|| self.built_vector(method.method, site.output, span));
        match (method.method, built) {
            (StdTraitMethodName::FromIterator, Some((kind, collection))) => {
                proof.nested = self
                    .collection_impls(CollectionFunction::Collect(kind), collection, span)
                    .into_boxed_slice();
            }
            (StdTraitMethodName::FromIterator, None) => proof.nested = Box::new([]),
            (StdTraitMethodName::From, Some((kind, collection))) => {
                proof.nested = self
                    .collection_impls(CollectionFunction::From(kind), collection, span)
                    .into_boxed_slice();
            }
            // `Into` is the `From` it holds.
            (StdTraitMethodName::Into, Some((kind, collection))) => {
                let nested =
                    self.collection_impls(CollectionFunction::From(kind), collection, span);
                for from in &mut proof.nested {
                    if from.trait_ref.trait_id == TraitId::Std(StdTrait::From) {
                        from.nested = nested.clone().into_boxed_slice();
                    }
                }
            }
            (
                StdTraitMethodName::From
                | StdTraitMethodName::Into
                | StdTraitMethodName::Deref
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
                | StdTraitMethodName::Sum
                | StdTraitMethodName::Product
                | StdTraitMethodName::Extend
                | StdTraitMethodName::TypeId
                | StdTraitMethodName::Source
                | StdTraitMethodName::Hasher(_)
                | StdTraitMethodName::Write(_)
                | StdTraitMethodName::IoWrite(_)
                | StdTraitMethodName::IoRead(_)
                | StdTraitMethodName::BufRead(_)
                | StdTraitMethodName::Seek(_)
                | StdTraitMethodName::RangeBounds(_)
                | StdTraitMethodName::Report,
                _,
            ) => {}
        }
        // `contains` compares the start with the item and the item with the end. An impl's own
        // is handed the record of each bound the trait's declares, the `PartialEq` of each
        // comparison among them, which follow.
        let mut types = generic_args.types().skip(1);
        let comparisons: Vec<_> = match (method.method, types.next(), types.next()) {
            (
                StdTraitMethodName::RangeBounds(RangeBoundsMethod::Contains),
                Some(end),
                Some(item),
            ) => {
                vec![
                    self.prove(StdTrait::PartialOrd, end, &[item], span),
                    self.prove(StdTrait::PartialOrd, item, &[end], span),
                    self.prove(StdTrait::PartialEq, end, &[item], span),
                    self.prove(StdTrait::PartialEq, item, &[end], span),
                ]
            }
            _ => Vec::new(),
        };
        // `hash` is handed the proof of its hasher's `Hasher`, by which one of the crate's is
        // made the runtime's.
        let hasher = (method.method == StdTraitMethodName::Hash)
            .then(|| generic_args.types().nth(1))
            .flatten()
            .map(|hasher| self.prove(StdTrait::Hasher, hasher, &[], span));
        Ok(ExpressionKind::Call {
            call: Call {
                item: CallItem::TraitMethod {
                    trait_id: trait_ref.trait_id,
                    method: TraitMethodId::Std(method),
                },
                type_arguments: std::iter::once(trait_ref.self_ty.clone())
                    .chain(trait_ref.arguments.iter().cloned())
                    .collect(),
                selected_self_ty: None,
                const_arguments: self.resolver.const_arguments(generic_args, span),
                proofs: std::iter::once(proof)
                    .chain(yields)
                    .chain(hasher)
                    .chain(comparisons)
                    .collect(),
                layouts,
                caller: None,
                site: None,
            },
            arguments: self.std_arguments(def_id, generic_args, site, operands),
        })
    }
}
