//! Standard trait methods selected from their resolved self type and proof.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::std_methods::StdTraitMethodName;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::num::NumFunction;
use rydshift_ir::std_item::once::OnceFunction;
use rydshift_ir::std_item::ops::OpsFunction;
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::std_item::string::StringFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::{CallerLocation, SpanId};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::format::StdCall;
use super::super::runtime::RuntimeValue;
use super::super::runtime::dynamic::AnyMember;
use super::super::runtime::fmt::FmtMethod;
use super::super::runtime::methods::StrMethod;
use super::super::runtime::trait_records::TraitMethod;
use super::accumulation::records::gathering_type;
use super::bound_members::bound_member;
use super::std_trait_items::{
    deref_item, from_item, from_iterator_item, index_item, into_iterator_item,
};

/// A call of a standard trait's method: the method, the proof of its impl then of what the call
/// needs, the layouts it is handed, and the location it hands a method the runtime takes one for.
pub(crate) struct StdTraitCall<'c> {
    pub method: StdTraitMethodName,
    pub proofs: &'c [Proof],
    pub layouts: Option<LayoutSite>,
    pub caller: Option<CallerLocation>,
    pub site: Option<CallerLocation>,
}

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn standard_trait_call(
        &self,
        call: StdTraitCall<'_>,
        arguments: &[&Expression],
        output: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let StdTraitCall {
            method,
            proofs,
            layouts,
            caller,
            site,
        } = call;
        // `Index` and `IndexMut` are handed where they are called, which an impl that tracks its
        // caller reports, and so is a conversion through a bound
        // (`rydshift_ir::located::bound_hands_location`).
        let located = matches!(
            method,
            StdTraitMethodName::Index
                | StdTraitMethodName::IndexMut
                | StdTraitMethodName::From
                | StdTraitMethodName::Into
                | StdTraitMethodName::TryFrom
                | StdTraitMethodName::TryInto
        );
        let Some(proof) = proofs.first() else {
            return self.rejected(span, "rydshift: standard trait method without its proof");
        };
        match method {
            StdTraitMethodName::HashOne => return self.hash_one_call(proofs, arguments, span),
            StdTraitMethodName::Wake(method) => {
                return self.wake_call(method, proof, arguments, span);
            }
            // `report` and `build_hasher` are the record's, which the impl of the value's type
            // makes, an object's among them.
            StdTraitMethodName::Report | StdTraitMethodName::BuildHasher => {
                let Some(record) = self.trait_record(proof, span) else {
                    return self.js.undefined();
                };
                let member = if method == StdTraitMethodName::Report {
                    TraitMethod::Report
                } else {
                    TraitMethod::BuildHasher
                };
                let made = self.js.call(
                    self.js.member(record, member.as_str()),
                    self.operands(arguments),
                );
                // Code that names the hasher's type holds the hasher the runtime's wraps.
                return if member == TraitMethod::BuildHasher && !self.held_hasher(output) {
                    self.original_hasher(made, output)
                } else {
                    made
                };
            }
            StdTraitMethodName::Write(written) => {
                return self.write_call(
                    StdTrait::FmtWrite,
                    TraitMethod::of_written(written),
                    proof,
                    arguments,
                    span,
                );
            }
            StdTraitMethodName::IoWrite(written) => {
                return self.write_call(
                    StdTrait::IoWrite,
                    TraitMethod::of_io_written(written),
                    proof,
                    arguments,
                    span,
                );
            }
            StdTraitMethodName::IoRead(read) => {
                return self.io_read_call(read, proof, arguments, span);
            }
            StdTraitMethodName::BufRead(read) => {
                return self.buf_read_call(read, proof, arguments, span);
            }
            StdTraitMethodName::Seek(seek) => {
                return self.write_call(
                    StdTrait::Seek,
                    TraitMethod::of_seek(seek),
                    proof,
                    arguments,
                    span,
                );
            }
            StdTraitMethodName::View(view) => return self.view_call(view, proof, arguments, span),
            StdTraitMethodName::Descriptor(descriptor) => {
                return self.descriptor_call(descriptor, proof, arguments, caller, span);
            }
            StdTraitMethodName::ToString => return self.text_call(proof, arguments, span),
            StdTraitMethodName::ToOwned => return self.owned_call(proof, arguments, span),
            StdTraitMethodName::CloneInto => {
                return self.cloned_into_call(proof, arguments, span);
            }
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
                return self.error_method_call(TraitMethod::Source, proof, arguments, span);
            }
            StdTraitMethodName::Description => {
                return self.error_method_call(TraitMethod::Description, proof, arguments, span);
            }
            StdTraitMethodName::Cause => {
                return self.error_method_call(TraitMethod::Cause, proof, arguments, span);
            }
            StdTraitMethodName::Sum | StdTraitMethodName::Product | StdTraitMethodName::Extend => {
                return self.accumulation_call(method, proofs, arguments, caller.or(site), span);
            }
            StdTraitMethodName::ExtendOne | StdTraitMethodName::ExtendReserve => {
                return self.extension_method_call(method, proof, arguments, caller.or(site), span);
            }
            // A collection whose impl a bound hands in or the crate writes is made by that impl,
            // handed the iterable's record.
            // A tuple's is each field's default extended, which its record spells out.
            // A buffer of text or of a path pushes each item its record views.
            StdTraitMethodName::FromIterator
                if !matches!(proof.source, ProofSource::Standard | ProofSource::Builtin)
                    || matches!(proof.trait_ref.self_ty, Type::Tuple(_))
                    || matches!(
                        proof.trait_ref.self_ty,
                        Type::Std(StdType::Path(PathType::OsString | PathType::PathBuf), _)
                    ) =>
            {
                return self.accumulation_call(method, proofs, arguments, caller.or(site), span);
            }
            // The library's `try_from` of what is `Into` the type is its record, which calls that
            // `into` and hands it the library's line.
            StdTraitMethodName::TryFrom
                if proof
                    .nested
                    .iter()
                    .any(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::Into)) =>
            {
                let Some(record) = self.trait_record(proof, span) else {
                    return self.js.undefined();
                };
                return self.js.call(
                    self.js.member(record, TraitMethod::TryFrom.as_str()),
                    self.operands(arguments),
                );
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
                StdTraitMethodName::CloneInto => TraitMethod::CloneInto.as_str(),
                StdTraitMethodName::Sum => TraitMethod::Sum.as_str(),
                StdTraitMethodName::Product => TraitMethod::Product.as_str(),
                StdTraitMethodName::Extend => TraitMethod::Extend.as_str(),
                StdTraitMethodName::TypeId => AnyMember::TypeId.as_str(),
                StdTraitMethodName::Source => TraitMethod::Source.as_str(),
                StdTraitMethodName::Description => TraitMethod::Description.as_str(),
                StdTraitMethodName::Cause => TraitMethod::Cause.as_str(),
                StdTraitMethodName::Report => TraitMethod::Report.as_str(),
                StdTraitMethodName::BuildHasher => TraitMethod::BuildHasher.as_str(),
                StdTraitMethodName::Into => {
                    return self.rejected(span, "rydshift: Into must dispatch through From");
                }
                StdTraitMethodName::Hasher(_)
                | StdTraitMethodName::RangeBounds(_)
                | StdTraitMethodName::Wake(_)
                | StdTraitMethodName::Descriptor(_)
                | StdTraitMethodName::IoRead(_)
                | StdTraitMethodName::BufRead(_)
                | StdTraitMethodName::Seek(_)
                | StdTraitMethodName::ExtendOne
                | StdTraitMethodName::ExtendReserve
                | StdTraitMethodName::HashOne => {
                    return self.rejected(span, "rydshift: this method dispatches before its impl");
                }
                StdTraitMethodName::Write(written) => TraitMethod::of_written(written).as_str(),
                StdTraitMethodName::IoWrite(written) => {
                    TraitMethod::of_io_written(written).as_str()
                }
            };
            let mut values = self.operands(arguments);
            // An impl's method that tracks its caller takes the location the call hands, where
            // the record's method takes one.
            if located {
                values.extend(self.handed_caller(self.record_caller(proof, caller, site), span));
            }
            return self.js.call(self.js.member(record, member), values);
        }
        // What a bound proves is the record's: no standard impl stands for a type parameter. A
        // trait object's is the record of its vtable.
        if let Some(member) = bound_member(method)
            && matches!(
                proof.source,
                ProofSource::EnclosingBound { .. }
                    | ProofSource::AssociatedTypeBound { .. }
                    | ProofSource::Vtable { .. }
            )
        {
            let Some(record) = self.trait_record(proof, span) else {
                return self.js.undefined();
            };
            let mut values = self.operands(arguments);
            // An impl's method that tracks its caller takes the location the call hands, where
            // the record's method takes one.
            if located {
                values.extend(self.handed_caller(self.record_caller(proof, caller, site), span));
            }
            return self
                .js
                .call(self.js.member(record, member.as_str()), values);
        }
        if let StdTraitMethodName::Format(_) = method {
            let Some(record) = self.fmt_record_for_bound(proof, span) else {
                return self.js.undefined();
            };
            // A record's formatting method gives what its type leaves open.
            let called = self.js.call(
                self.js.member(record, TraitMethod::Fmt.as_str()),
                self.operands(arguments),
            );
            return self.fmt_call(FmtMethod::Outcome, vec![called]);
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
                return match self.operands(arguments).into_iter().next() {
                    Some(cow) => self.cow_deref(proof, cow, span),
                    None => self.rejected(span, "rydshift: `deref` without its `Cow`"),
                };
            }
            if method == StdTraitMethodName::From
                && let Some(source) = proof.trait_ref.types().next()
            {
                return self.cow_from(source, arguments, span);
            }
        }
        // An `AssertUnwindSafe` holds its value at `0`.
        if let Type::Std(StdType::AssertUnwindSafe, _) = proof.trait_ref.self_ty.peel_references() {
            if method == StdTraitMethodName::Deref {
                return match self.operands(arguments).into_iter().next() {
                    Some(wrapper) => self.js.member(wrapper, "0"),
                    None => self.rejected(span, "rydshift: `deref` without its `AssertUnwindSafe`"),
                };
            }
            if method == StdTraitMethodName::DerefMut {
                return match self.operands(arguments).into_iter().next() {
                    Some(wrapper) => self.deref_mut(arguments.first().copied(), wrapper, output),
                    None => {
                        self.rejected(span, "rydshift: `deref_mut` without its `AssertUnwindSafe`")
                    }
                };
            }
        }
        // A `&mut str` a `String` held as an object lends writes the string's text.
        if method == StdTraitMethodName::DerefMut
            && self.holds_string_objects()
            && matches!(
                proof.trait_ref.self_ty.peel_references(),
                Type::Std(StdType::String, _)
            )
        {
            return match self.operands(arguments).into_iter().next() {
                Some(string) => self.js.call(
                    self.runtime_member(RuntimeValue::RustString, StrMethod::LentStr.as_str()),
                    [string],
                ),
                None => self.rejected(span, "rydshift: `deref_mut` without its `String`"),
            };
        }
        // A boxed trait object is made of the value with the record of its impl, or of text.
        if method == StdTraitMethodName::From
            && let Type::Std(StdType::Box, held) = &proof.trait_ref.self_ty
            && matches!(held.first(), Some(Type::TraitObject(_)))
            && let Some(source) = proof.trait_ref.types().next()
        {
            return match self.operands(arguments).into_iter().next() {
                Some(value) => self
                    .standard_from(proof, source, value, span)
                    .unwrap_or_else(|| self.js.undefined()),
                None => self.rejected(span, "rydshift: `from` without its value"),
            };
        }
        let item = match method {
            StdTraitMethodName::From => from_item(&proof.trait_ref.self_ty),
            StdTraitMethodName::Deref => deref_item(&proof.trait_ref.self_ty, self.index),
            StdTraitMethodName::DerefMut
                if matches!(
                    proof.trait_ref.self_ty.peel_references(),
                    Type::Std(StdType::LazyCell | StdType::LazyLock, _)
                ) =>
            {
                Some(StdItem::Once(OnceFunction::LazyForceMut))
            }
            StdTraitMethodName::DerefMut => Some(StdItem::Ops(OpsFunction::DerefMut)),
            StdTraitMethodName::IndexMut => Some(StdItem::Ops(OpsFunction::IndexMut)),
            StdTraitMethodName::TryFrom => Some(StdItem::Num(NumFunction::TryFrom)),
            StdTraitMethodName::TryInto => Some(StdItem::Num(NumFunction::TryInto)),
            StdTraitMethodName::IntoIterator => into_iterator_item(&proof.trait_ref.self_ty),
            StdTraitMethodName::FromIterator => proof
                .trait_ref
                .types()
                .next()
                .and_then(|element| from_iterator_item(&proof.trait_ref.self_ty, element)),
            StdTraitMethodName::Index => index_item(&proof.trait_ref.self_ty),
            StdTraitMethodName::Hash => None,
            StdTraitMethodName::FromStr => Some(StdItem::String(StringFunction::Parse)),
            StdTraitMethodName::Format(_)
            | StdTraitMethodName::Into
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
            | StdTraitMethodName::HashOne => None,
            StdTraitMethodName::Write(_)
            | StdTraitMethodName::IoWrite(_)
            | StdTraitMethodName::IoRead(_)
            | StdTraitMethodName::BufRead(_)
            | StdTraitMethodName::Seek(_) => None,
        };
        let Some(item) = item else {
            return self.shunted_from_iter(method, proofs, arguments, span);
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
                    caller: caller.filter(|_| located),
                    site: site.filter(|_| located),
                },
                arguments,
                output,
                span,
            );
        }
        // What the impl is bound by, then what the call itself needs. A string is collected by the
        // `FromIterator` of what its items are, which only the impl's proof names of an iterator
        // of the program's.
        let collects_text = matches!(
            item,
            StdItem::Iter(
                IterFunction::CollectString
                    | IterFunction::CollectOptionString
                    | IterFunction::CollectResultString
            )
        );
        // The impl of what an option or a result holds is a shunt's: a standard collection
        // gathers by itself.
        let implementations: Vec<Proof> =
            collects_text
                .then_some(proof)
                .into_iter()
                .chain(proof.nested.iter().filter(|nested| {
                    nested.trait_ref.trait_id != TraitId::Std(StdTrait::FromIterator)
                }))
                .chain(proofs.get(1..).unwrap_or_default())
                .cloned()
                .collect();
        let gathering = (method == StdTraitMethodName::FromIterator)
            .then(|| gathering_type(&proof.trait_ref.self_ty))
            .flatten();
        let made = self.std_call(
            StdCall {
                item,
                impls: &implementations,
                layouts,
                caller: caller.filter(|_| located),
                site: site.filter(|_| located),
            },
            arguments,
            gathering.as_ref().unwrap_or(output),
            span,
        );
        if method == StdTraitMethodName::FromIterator {
            return self.gathered_as(&proof.trait_ref.self_ty, made);
        }
        made
    }
}
