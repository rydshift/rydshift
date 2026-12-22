//! A call of a method of a standard trait, through the proof of the impl it selects.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgsRef, TraitRef as RustTraitRef, Ty, TyKind};
use rustc_span::Span;
use rustc_span::sym;
use rydshift_ir::call::std_methods::{RangeBoundsMethod, StdTraitMethod, StdTraitMethodName};
use rydshift_ir::call::{Call, CallItem, Proof, ProofSource, TraitId, TraitMethodId};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::collection::CollectionFunction;
use rydshift_ir::std_item::future::FutureFunction;
use rydshift_ir::std_item::io::{IoFunction, IoStream, IoWriteMethod};
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::Type;

use super::super::body::BodyResolver;
use super::super::paths::std_path;
use super::non_zero::non_zero_function;
use super::site::{CallOperands, CallSite};

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// What an impl of `FromIterator` into `output` keeps of its bounds where the standard
    /// library builds no collection of it: for an option or a result, the impl of what it holds,
    /// which gathers the items' payloads; nothing for any other. `collect` is proved for its
    /// iterator, so the impl is selected here for `item`, what is gathered.
    fn held_gathering(&self, output: Ty<'tcx>, item: Option<Ty<'tcx>>, span: Span) -> Box<[Proof]> {
        let tcx = self.resolver.tcx;
        let TyKind::Adt(adt, _) = output.kind() else {
            return Box::new([]);
        };
        let (true, Some(from_iterator), Some(item)) = (
            [sym::Option, sym::Result]
                .into_iter()
                .any(|residual| tcx.is_diagnostic_item(residual, adt.did())),
            tcx.get_diagnostic_item(sym::FromIterator),
            item,
        ) else {
            return Box::new([]);
        };
        self.selected_proof(RustTraitRef::new(tcx, from_iterator, [output, item]), span)
            .nested
            .clone()
    }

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

    /// `item`, or what stands for it in the value of a static: a waker's table made there is a
    /// table of its own, and one made anywhere else a constant's.
    pub(super) fn of_static(&self, item: StdItem) -> StdItem {
        if item == StdItem::Future(FutureFunction::RawWakerVTableNew)
            && matches!(
                self.resolver.tcx.def_kind(self.owner),
                DefKind::Static { .. }
            )
        {
            return StdItem::Future(FutureFunction::RawWakerVTableOfStatic);
        }
        item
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
        if matches!(
            method.method,
            StdTraitMethodName::Sum | StdTraitMethodName::Product
        ) {
            return self
                .explicit_accumulation(method, generic_args, site, operands)
                .ok_or_else(|| {
                    Box::new(self.unsupported_call(site, "a sum or a product of no iterator"))
                });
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
        // `collect` is `Iterator`'s, generic over what it makes: the `FromIterator` it calls
        // takes the iterator's items.
        let collected_item = (method.method == StdTraitMethodName::FromIterator
            && self.resolver.tcx.trait_of_assoc(def_id)
                == self.resolver.tcx.get_diagnostic_item(sym::Iterator))
        .then(|| self.iterator_item(self_ty, self.typing_env))
        .flatten();
        // What `FromIterator` gathers: the item `collect`'s iterator yields, or `from_iter`'s
        // argument of the trait.
        let gathered_item = collected_item.or_else(|| generic_args.types().nth(1));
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
            | StdTraitMethodName::Write(_)
            | StdTraitMethodName::IoWrite(_)
            | StdTraitMethodName::IoRead(_)
            | StdTraitMethodName::BufRead(_)
            | StdTraitMethodName::Seek(_)
            | StdTraitMethodName::RangeBounds(_)
            | StdTraitMethodName::Report
            | StdTraitMethodName::Wake(_)
            | StdTraitMethodName::Descriptor(_)
            | StdTraitMethodName::BuildHasher
            | StdTraitMethodName::HashOne => self.ty(self_ty, span),
        };
        let trait_ref = TraitRef::of_types(
            TraitId::Std(method.trait_id),
            self_ty,
            match collected_item {
                Some(item) => vec![self.ty(item, span)],
                // What `hash_one` hashes is its own parameter, no argument of the trait.
                None if method.method == StdTraitMethodName::HashOne => Vec::new(),
                None => types.map(|ty| self.ty(ty, span)).collect(),
            },
        );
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
        // iterator yields, also where a `&mut` or a box of it is collected. The
        // collection it is gathered into is a standard one.
        let yields = (self.resolver.tcx.get_diagnostic_item(sym::Iterator) == Some(trait_def))
            .then(|| yielding(&proof))
            .flatten();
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
            (StdTraitMethodName::FromIterator, None) => {
                proof.nested = self.held_gathering(site.output, gathered_item, span);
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
                | StdTraitMethodName::Write(_)
                | StdTraitMethodName::IoWrite(_)
                | StdTraitMethodName::IoRead(_)
                | StdTraitMethodName::BufRead(_)
                | StdTraitMethodName::Seek(_)
                | StdTraitMethodName::RangeBounds(_)
                | StdTraitMethodName::Report
                | StdTraitMethodName::Wake(_)
                | StdTraitMethodName::Descriptor(_)
                | StdTraitMethodName::BuildHasher
                | StdTraitMethodName::HashOne,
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
        // `hash_one` is handed the `Hash` of what it hashes.
        let hashed = (method.method == StdTraitMethodName::HashOne)
            .then(|| generic_args.types().nth(1))
            .flatten();
        let hashing = hashed.map(|hashed| self.prove(StdTrait::Hash, hashed, &[], span));
        self.record_overloaded_index_layout(method.method, generic_args, span);
        Ok(ExpressionKind::Call {
            call: Call {
                item: CallItem::TraitMethod {
                    trait_id: trait_ref.trait_id,
                    method: TraitMethodId::Std(method),
                },
                type_arguments: std::iter::once(trait_ref.self_ty.clone())
                    .chain(trait_ref.types().cloned())
                    .chain(hashed.map(|hashed| self.ty(hashed, span)))
                    .collect(),
                selected_self_ty: None,
                const_arguments: self.resolver.const_arguments(generic_args, span),
                proofs: std::iter::once(proof)
                    .chain(yields)
                    .chain(hasher)
                    .chain(hashing)
                    .chain(comparisons)
                    .collect(),
                layouts,
                caller: None,
                site: None,
                provided: None,
            },
            arguments: self.std_arguments(def_id, generic_args, site, operands),
        })
    }
}

/// The proof of how the iterator `proof` proves yields, where it is of the crate's or a bound's:
/// `proof` itself, or the one a standard impl for a `&mut` or a box of it forwards to.
fn yielding(proof: &Proof) -> Option<Proof> {
    if !matches!(proof.source, ProofSource::Standard | ProofSource::Builtin) {
        return Some(proof.clone());
    }
    let forwarded = match &proof.trait_ref.self_ty {
        Type::Reference {
            mutable: true,
            pointee,
        } => pointee.as_ref(),
        Type::Std(StdType::Box, held) => held.first()?,
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Parameter(_)
        | Type::Projection { .. } => return None,
    };
    proof
        .nested
        .iter()
        .filter(|nested| {
            nested.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator)
                && nested.trait_ref.self_ty == *forwarded
        })
        .find_map(yielding)
}
