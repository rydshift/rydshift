//! Standard trait methods selected from their resolved self type and proof.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource, StdTraitMethodName, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::cell::CellFunction;
use rydshift_ir::std_item::collection::{CollectionFunction, CollectionKind};
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::num::NumFunction;
use rydshift_ir::std_item::ops::OpsFunction;
use rydshift_ir::std_item::option_result::OptionResultFunction;
use rydshift_ir::std_item::string::StringFunction;
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::std_item::{StdItem, StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::format::StdCall;
use super::super::runtime::dynamic::AnyMember;
use super::super::runtime::ordering::TraitMethod;
use super::super::types::boxed_mutable_reference;
use crate::index::CrateIndex;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn standard_trait_call(
        &self,
        method: StdTraitMethodName,
        proofs: &[Proof],
        layouts: Option<LayoutSite>,
        arguments: &[&Expression],
        output: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(proof) = proofs.first() else {
            return self.rejected(span, "rydshift: standard trait method without its proof");
        };
        match method {
            StdTraitMethodName::Write(written) => {
                return self.write_call(written, proof, arguments, span);
            }
            StdTraitMethodName::View(view) => return self.view_call(view, proof, arguments, span),
            StdTraitMethodName::ToString => return self.text_call(proof, arguments, span),
            StdTraitMethodName::ToOwned => return self.owned_call(proof, arguments, span),
            StdTraitMethodName::TypeId => return self.type_id_call(proof, arguments, span),
            StdTraitMethodName::Hash => return self.hash_call(proofs, arguments, span),
            StdTraitMethodName::RangeBounds(method) => {
                return self.range_bounds_call(method, proofs, arguments, span);
            }
            StdTraitMethodName::Hasher(method) => {
                return self.hasher_call(method, proof, arguments, span);
            }
            // Every proof of `Error` hands its record, a trait object's through its vtable.
            StdTraitMethodName::Source => {
                let Some(record) = self.trait_record(proof, span) else {
                    return self.js.undefined();
                };
                return self.js.call(
                    self.js.member(record, TraitMethod::Source.as_str()),
                    self.operands(arguments),
                );
            }
            StdTraitMethodName::Sum | StdTraitMethodName::Product | StdTraitMethodName::Extend => {
                return self.accumulation_call(method, proofs, arguments, span);
            }
            // A collection whose impl a bound hands in or the crate writes is made by that impl,
            // handed the iterable's record.
            StdTraitMethodName::FromIterator
                if !matches!(proof.source, ProofSource::Standard | ProofSource::Builtin) =>
            {
                return self.accumulation_call(method, proofs, arguments, span);
            }
            StdTraitMethodName::From
            | StdTraitMethodName::Into
            | StdTraitMethodName::Deref
            | StdTraitMethodName::DerefMut
            | StdTraitMethodName::IndexMut
            | StdTraitMethodName::TryFrom
            | StdTraitMethodName::TryInto
            | StdTraitMethodName::IntoIterator
            | StdTraitMethodName::FromIterator
            | StdTraitMethodName::Index
            | StdTraitMethodName::FromStr
            | StdTraitMethodName::Format(_) => {}
        }
        if matches!(proof.source, ProofSource::Local(_)) {
            let Some(record) = self.trait_record(proof, span) else {
                return self.js.undefined();
            };
            let member = match method {
                StdTraitMethodName::From => TraitMethod::From.as_str(),
                StdTraitMethodName::Deref => TraitMethod::Deref.as_str(),
                StdTraitMethodName::DerefMut => TraitMethod::DerefMut.as_str(),
                StdTraitMethodName::IndexMut => TraitMethod::IndexMut.as_str(),
                StdTraitMethodName::TryFrom => TraitMethod::TryFrom.as_str(),
                StdTraitMethodName::TryInto => TraitMethod::TryInto.as_str(),
                StdTraitMethodName::IntoIterator => TraitMethod::IntoIter.as_str(),
                StdTraitMethodName::FromIterator => TraitMethod::FromIter.as_str(),
                StdTraitMethodName::Index => TraitMethod::Index.as_str(),
                StdTraitMethodName::Hash => TraitMethod::Hash.as_str(),
                StdTraitMethodName::FromStr => TraitMethod::FromStr.as_str(),
                StdTraitMethodName::Format(_) => TraitMethod::Fmt.as_str(),
                StdTraitMethodName::View(view) => TraitMethod::of_view(view).as_str(),
                StdTraitMethodName::ToString => TraitMethod::ToString.as_str(),
                StdTraitMethodName::ToOwned => TraitMethod::ToOwned.as_str(),
                StdTraitMethodName::Sum => TraitMethod::Sum.as_str(),
                StdTraitMethodName::Product => TraitMethod::Product.as_str(),
                StdTraitMethodName::Extend => TraitMethod::Extend.as_str(),
                StdTraitMethodName::TypeId => AnyMember::TypeId.as_str(),
                StdTraitMethodName::Source => TraitMethod::Source.as_str(),
                StdTraitMethodName::Into => {
                    return self.rejected(span, "rydshift: Into must dispatch through From");
                }
                StdTraitMethodName::Hasher(_) | StdTraitMethodName::RangeBounds(_) => {
                    return self.rejected(span, "rydshift: this method dispatches before its impl");
                }
                StdTraitMethodName::Write(written) => TraitMethod::of_written(written).as_str(),
            };
            return self
                .js
                .call(self.js.member(record, member), self.operands(arguments));
        }
        // What a bound proves is the record's: no standard impl stands for a type parameter.
        if let Some(member) = bound_member(method)
            && matches!(
                proof.source,
                ProofSource::EnclosingBound { .. } | ProofSource::AssociatedTypeBound { .. }
            )
        {
            let Some(record) = self.trait_record(proof, span) else {
                return self.js.undefined();
            };
            return self.js.call(
                self.js.member(record, member.as_str()),
                self.operands(arguments),
            );
        }
        if let StdTraitMethodName::Format(_) = method {
            let Some(record) = self.fmt_record_for_bound(proof, span) else {
                return self.js.undefined();
            };
            return self.js.call(
                self.js.member(record, TraitMethod::Fmt.as_str()),
                self.operands(arguments),
            );
        }
        // What a bound proves is made by the record it is handed.
        if matches!(
            proof.source,
            ProofSource::EnclosingBound { .. } | ProofSource::AssociatedTypeBound { .. }
        ) && method == StdTraitMethodName::IntoIterator
        {
            let Some(record) = self.trait_record(proof, span) else {
                return self.js.undefined();
            };
            return self.js.call(
                self.js.member(record, TraitMethod::IntoIter.as_str()),
                self.operands(arguments),
            );
        }
        // Every iterator is `IntoIterator` as itself: the impl's bound proves the type it is
        // for an iterator.
        if method == StdTraitMethodName::IntoIterator
            && proof.nested.iter().any(|bound| {
                bound.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator)
                    && bound.trait_ref.self_ty == proof.trait_ref.self_ty
            })
        {
            return match self.operands(arguments).into_iter().next() {
                Some(iterator) => iterator,
                None => self.rejected(span, "rydshift: IntoIterator call without a value"),
            };
        }
        // A `Cow` is made from what it borrows or owns, and dereferences to it.
        if let Type::Std(StdType::Cow, _) = proof.trait_ref.self_ty.peel_references() {
            if method == StdTraitMethodName::Deref {
                return self.cow_deref(arguments, span);
            }
            if method == StdTraitMethodName::From
                && let Some(source) = proof.trait_ref.arguments.first()
            {
                return self.cow_from(source, arguments, span);
            }
        }
        // An `AssertUnwindSafe` holds its value at `0`.
        if let Type::Std(StdType::AssertUnwindSafe, _) = proof.trait_ref.self_ty.peel_references()
            && method == StdTraitMethodName::Deref
        {
            return match self.operands(arguments).into_iter().next() {
                Some(wrapper) => self.js.member(wrapper, "0"),
                None => self.rejected(span, "rydshift: `deref` without its `AssertUnwindSafe`"),
            };
        }
        let item = match method {
            StdTraitMethodName::From => from_item(&proof.trait_ref.self_ty),
            StdTraitMethodName::Deref => deref_item(&proof.trait_ref.self_ty, self.index),
            StdTraitMethodName::DerefMut => Some(StdItem::Ops(OpsFunction::DerefMut)),
            StdTraitMethodName::IndexMut => Some(StdItem::Ops(OpsFunction::IndexMut)),
            StdTraitMethodName::TryFrom => Some(StdItem::Num(NumFunction::TryFrom)),
            StdTraitMethodName::TryInto => Some(StdItem::Num(NumFunction::TryInto)),
            StdTraitMethodName::IntoIterator => into_iterator_item(&proof.trait_ref.self_ty),
            StdTraitMethodName::FromIterator => from_iterator_item(&proof.trait_ref.self_ty),
            StdTraitMethodName::Index => index_item(&proof.trait_ref.self_ty),
            StdTraitMethodName::Hash => None,
            StdTraitMethodName::FromStr => Some(StdItem::String(StringFunction::Parse)),
            StdTraitMethodName::Format(_)
            | StdTraitMethodName::Into
            | StdTraitMethodName::View(_)
            | StdTraitMethodName::ToString
            | StdTraitMethodName::ToOwned
            | StdTraitMethodName::Sum
            | StdTraitMethodName::Product
            | StdTraitMethodName::Extend
            | StdTraitMethodName::TypeId
            | StdTraitMethodName::Source
            | StdTraitMethodName::Hasher(_)
            | StdTraitMethodName::RangeBounds(_) => None,
            StdTraitMethodName::Write(_) => None,
        };
        let Some(item) = item else {
            return self.rejected(
                span,
                "rydshift: this impl of a standard trait is not generated",
            );
        };
        // `from_str` parses by the proof of `FromStr` itself, as `str::parse` does.
        if method == StdTraitMethodName::FromStr
            || method == StdTraitMethodName::From && matches!(item, StdItem::Num(NumFunction::From))
        {
            return self.std_call(
                StdCall {
                    item,
                    impls: proofs,
                    layouts,
                    caller: None,
                },
                arguments,
                output,
                span,
            );
        }
        // What the impl is bound by, then what the call itself needs.
        let implementations: Vec<Proof> = proof
            .nested
            .iter()
            .chain(proofs.get(1..).unwrap_or_default())
            .cloned()
            .collect();
        self.std_call(
            StdCall {
                item,
                impls: &implementations,
                layouts,
                caller: None,
            },
            arguments,
            output,
            span,
        )
    }
}

/// The member of a record a call of `method` through a bound calls, for the methods whose bounds
/// hand a record of the trait's own.
fn bound_member(method: StdTraitMethodName) -> Option<TraitMethod> {
    match method {
        StdTraitMethodName::Deref => Some(TraitMethod::Deref),
        StdTraitMethodName::DerefMut => Some(TraitMethod::DerefMut),
        StdTraitMethodName::IndexMut => Some(TraitMethod::IndexMut),
        StdTraitMethodName::TryFrom => Some(TraitMethod::TryFrom),
        StdTraitMethodName::TryInto => Some(TraitMethod::TryInto),
        StdTraitMethodName::From
        | StdTraitMethodName::Into
        | StdTraitMethodName::IntoIterator
        | StdTraitMethodName::FromIterator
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
        | StdTraitMethodName::RangeBounds(_) => None,
        StdTraitMethodName::Write(written) => Some(TraitMethod::of_written(written)),
    }
}

fn from_item(ty: &Type) -> Option<StdItem> {
    CollectionKind::of(ty)
        .map(|kind| StdItem::Collection(CollectionFunction::From(kind)))
        .or(Some(StdItem::Num(NumFunction::From)))
}

fn deref_item(ty: &Type, index: &CrateIndex<'_>) -> Option<StdItem> {
    Some(match ty.peel_references() {
        Type::Std(StdType::Rc, _) => StdItem::Cell(CellFunction::RcDeref),
        Type::Std(StdType::Ref | StdType::RwLockReadGuard | StdType::PeekMut, _) => {
            StdItem::Cell(CellFunction::RefDeref)
        }
        Type::Std(StdType::RefMut | StdType::MutexGuard | StdType::RwLockWriteGuard, _) => {
            StdItem::Cell(CellFunction::RefMutDeref)
        }
        // A pinned mutable borrow of a value-like type is the reference object.
        Type::Std(StdType::Pin, pinned)
            if matches!(
                pinned.first(),
                Some(Type::Reference { mutable: true, pointee })
                    if boxed_mutable_reference(pointee, index)
            ) =>
        {
            StdItem::Cell(CellFunction::RefMutDeref)
        }
        // A string, a vector, a box and what a `Cow` or a pinned value holds share their
        // representation with what they dereference to.
        Type::Std(
            StdType::String | StdType::Vec | StdType::Box | StdType::ManuallyDrop | StdType::Pin,
            _,
        )
        | Type::Str
        | Type::Slice(_) => StdItem::String(StringFunction::Deref),
        // Nothing else has a standard impl: a type parameter's is the record its bound hands.
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Adt(_, _)
        | Type::Std(_, _)
        | Type::Parameter(_)
        | Type::Projection { .. } => return None,
    })
}

pub(super) fn into_iterator_item(ty: &Type) -> Option<StdItem> {
    if let Some(kind) = CollectionKind::of(ty) {
        return Some(StdItem::Collection(CollectionFunction::IntoIter(kind)));
    }
    // An option or a result is iterated as its payload: owned by value, borrowed through a
    // reference.
    let (borrowed, mutable, held) = match ty {
        Type::Reference { mutable, pointee } => (true, *mutable, pointee.as_ref()),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Adt(_, _)
        | Type::Std(_, _)
        | Type::Parameter(_)
        | Type::Projection { .. } => (false, false, ty),
    };
    let is_option = matches!(held, Type::Std(StdType::Option, _));
    let is_result = matches!(held, Type::Std(StdType::Result, _));
    let option_result = match (is_option, is_result, borrowed, mutable) {
        (true, _, false, _) => Some(OptionResultFunction::OptionIntoIter),
        (true, _, true, false) => Some(OptionResultFunction::OptionIter),
        (true, _, true, true) => Some(OptionResultFunction::OptionIterMut),
        (false, true, false, _) => Some(OptionResultFunction::ResultIntoIter),
        (false, true, true, false) => return Some(StdItem::Library(LibraryFunction::ResultIter)),
        (false, true, true, true) => Some(OptionResultFunction::ResultIterMut),
        (false, false, _, _) => None,
    };
    Some(match option_result {
        Some(function) => StdItem::OptionResult(function),
        None => StdItem::Vec(VecFunction::IntoIter),
    })
}

pub(super) fn from_iterator_item(ty: &Type) -> Option<StdItem> {
    if let Some(kind) = CollectionKind::of(ty) {
        return Some(StdItem::Collection(CollectionFunction::Collect(kind)));
    }
    let gathered = match ty.peel_references() {
        Type::Std(residual @ (StdType::Option | StdType::Result), parts) => {
            return fallible_collect_item(*residual == StdType::Option, parts.first()?);
        }
        Type::Std(StdType::String, _) => IterFunction::CollectString,
        Type::Std(StdType::Vec, _) => IterFunction::CollectVec,
        Type::Unit => IterFunction::CollectUnit,
        Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Adt(_, _)
        | Type::Std(_, _)
        | Type::Parameter(_)
        | Type::Projection { .. } => return None,
    };
    Some(StdItem::Iter(gathered))
}

/// `FromIterator` of `Option<C>` (`option`) or `Result<C, E>`, by what `C` is.
fn fallible_collect_item(option: bool, gathered: &Type) -> Option<StdItem> {
    if let Some(kind) = CollectionKind::of(gathered) {
        return Some(StdItem::Collection(if option {
            CollectionFunction::CollectOption(kind)
        } else {
            CollectionFunction::CollectResult(kind)
        }));
    }
    let function = match (gathered.peel_references(), option) {
        (Type::Std(StdType::Vec, _), true) => IterFunction::CollectOptionVec,
        (Type::Std(StdType::Vec, _), false) => IterFunction::CollectResultVec,
        (Type::Std(StdType::String, _), true) => IterFunction::CollectOptionString,
        (Type::Std(StdType::String, _), false) => IterFunction::CollectResultString,
        (Type::Unit, true) => IterFunction::CollectOptionUnit,
        (Type::Unit, false) => IterFunction::CollectResultUnit,
        (
            Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(_, _)
            | Type::Std(_, _)
            | Type::Parameter(_)
            | Type::Projection { .. },
            _,
        ) => return None,
    };
    Some(StdItem::Iter(function))
}

fn index_item(ty: &Type) -> Option<StdItem> {
    if let Some(kind) = CollectionKind::of(ty) {
        return Some(StdItem::Collection(CollectionFunction::Index(kind)));
    }
    if matches!(
        ty.peel_references(),
        Type::Str | Type::Std(StdType::String, _)
    ) {
        Some(StdItem::String(StringFunction::Index))
    } else {
        Some(StdItem::Ops(OpsFunction::Index))
    }
}
