//! Calls of the methods of the standard library's traits through the witness of the impl their
//! proof selects: an impl a bound hands in or the crate writes, whose witness has its methods,
//! and the runtime's witness of a view, of the ends of a range and of a type's identity.

use rydshift_ir::call::std_methods::{RangeBoundsMethod, StdTraitMethodName};
use rydshift_ir::call::{Call, Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::Written;
use rydshift_ir::std_item::io::{BufReadMethod, IoReadMethod, IoWriteMethod, SeekMethod};
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::{CallerLocation, SpanId, StdPanicSite};

use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Literal, Statement};
use crate::types::changed_in_place;

/// Whether the impl `proof` selects is one a bound hands in or the crate writes, whose methods
/// its witness has.
pub(crate) fn handed(proof: &Proof) -> bool {
    matches!(
        proof.source,
        ProofSource::Local(_)
            | ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. }
    )
}

/// The name of `method` in the runtime's protocol of its trait, where a call goes through one.
fn witnessed_name(method: StdTraitMethodName) -> Option<&'static str> {
    Some(match method {
        StdTraitMethodName::From => "from",
        StdTraitMethodName::Into => "into",
        StdTraitMethodName::TryFrom => "tryFrom",
        StdTraitMethodName::TryInto => "tryInto",
        StdTraitMethodName::FromStr => "fromStr",
        StdTraitMethodName::ToString => "toString",
        StdTraitMethodName::ToOwned => "toOwned",
        StdTraitMethodName::Report => "report",
        StdTraitMethodName::BuildHasher => "buildHasher",
        StdTraitMethodName::Deref => "deref",
        StdTraitMethodName::DerefMut => "derefMut",
        StdTraitMethodName::Index => "index",
        StdTraitMethodName::IndexMut => "indexMut",
        StdTraitMethodName::IntoIterator => "intoIter",
        StdTraitMethodName::View(ViewTrait::AsRef) => "asRef",
        StdTraitMethodName::View(ViewTrait::AsMut) => "asMut",
        StdTraitMethodName::View(ViewTrait::Borrow) => "borrow",
        StdTraitMethodName::View(ViewTrait::BorrowMut) => "borrowMut",
        StdTraitMethodName::FromIterator => "fromIter",
        StdTraitMethodName::Sum => "sum",
        StdTraitMethodName::Product => "product",
        StdTraitMethodName::Extend => "extend",
        StdTraitMethodName::ExtendOne => "extendOne",
        StdTraitMethodName::ExtendReserve => "extendReserve",
        StdTraitMethodName::Source => "source",
        StdTraitMethodName::Write(Written::Arguments) => "writeFmt",
        StdTraitMethodName::Write(Written::Text) => "writeStr",
        StdTraitMethodName::Write(Written::Char) => "writeChar",
        StdTraitMethodName::IoWrite(IoWriteMethod::Write) => "write",
        StdTraitMethodName::IoWrite(IoWriteMethod::WriteAll) => "writeAll",
        StdTraitMethodName::IoWrite(IoWriteMethod::WriteFmt) => "writeFmt",
        StdTraitMethodName::IoWrite(IoWriteMethod::Flush) => "flush",
        StdTraitMethodName::IoWrite(IoWriteMethod::WriteVectored) => "writeVectored",
        StdTraitMethodName::IoWrite(IoWriteMethod::IsWriteVectored) => "isWriteVectored",
        StdTraitMethodName::IoWrite(IoWriteMethod::WriteAllVectored) => "writeAllVectored",
        StdTraitMethodName::IoRead(IoReadMethod::Read) => "read",
        StdTraitMethodName::IoRead(IoReadMethod::ReadExact) => "readExact",
        StdTraitMethodName::IoRead(IoReadMethod::ReadToEnd) => "readToEnd",
        StdTraitMethodName::IoRead(IoReadMethod::ReadToString) => "readToString",
        StdTraitMethodName::IoRead(IoReadMethod::ReadVectored) => "readVectored",
        StdTraitMethodName::IoRead(IoReadMethod::IsReadVectored) => "isReadVectored",
        StdTraitMethodName::IoRead(IoReadMethod::ReadBuf) => "readBuf",
        StdTraitMethodName::IoRead(IoReadMethod::ReadBufExact) => "readBufExact",
        StdTraitMethodName::BufRead(BufReadMethod::FillBuf) => "fillBuf",
        StdTraitMethodName::BufRead(BufReadMethod::Consume) => "consume",
        StdTraitMethodName::BufRead(BufReadMethod::ReadUntil) => "readUntil",
        StdTraitMethodName::BufRead(BufReadMethod::SkipUntil) => "skipUntil",
        StdTraitMethodName::BufRead(BufReadMethod::ReadLine) => "readLine",
        StdTraitMethodName::Seek(SeekMethod::Seek) => "seek",
        StdTraitMethodName::Seek(SeekMethod::Rewind) => "rewind",
        StdTraitMethodName::Seek(SeekMethod::StreamPosition) => "streamPosition",
        StdTraitMethodName::Seek(SeekMethod::SeekRelative) => "seekRelative",
        StdTraitMethodName::RangeBounds(RangeBoundsMethod::StartBound) => "startBound",
        StdTraitMethodName::RangeBounds(RangeBoundsMethod::EndBound) => "endBound",
        StdTraitMethodName::RangeBounds(RangeBoundsMethod::Contains) => "contains",
        // The adapters a reader is made into are the runtime's, which `read_adapter` makes.
        StdTraitMethodName::IoRead(
            IoReadMethod::Bytes | IoReadMethod::Chain | IoReadMethod::Take,
        )
        | StdTraitMethodName::BufRead(BufReadMethod::Split | BufReadMethod::Lines)
        | StdTraitMethodName::Hash
        | StdTraitMethodName::Format(_)
        | StdTraitMethodName::TypeId
        | StdTraitMethodName::Hasher(_) => return None,
    })
}

/// Whether `method` is one of `io::Write`, `io::Read`, `io::BufRead` or `io::Seek`, whose witness
/// takes the reader or the writer as a `MutRef`.
fn reads_or_writes(method: StdTraitMethodName) -> bool {
    matches!(
        method,
        StdTraitMethodName::IoWrite(_)
            | StdTraitMethodName::IoRead(_)
            | StdTraitMethodName::BufRead(_)
            | StdTraitMethodName::Seek(_)
    )
}

/// Whether `method` makes what it gives, or extends it, of what it takes in: a collection, a
/// sum or a product, which is handed how that is iterated.
fn takes_iterated(method: StdTraitMethodName) -> bool {
    match method {
        StdTraitMethodName::FromIterator
        | StdTraitMethodName::Extend
        | StdTraitMethodName::Sum
        | StdTraitMethodName::Product => true,
        StdTraitMethodName::ExtendOne
        | StdTraitMethodName::ExtendReserve
        | StdTraitMethodName::From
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
        | StdTraitMethodName::TypeId
        | StdTraitMethodName::Source
        | StdTraitMethodName::Hasher(_)
        | StdTraitMethodName::Write(_)
        | StdTraitMethodName::IoWrite(_)
        | StdTraitMethodName::IoRead(_)
        | StdTraitMethodName::BufRead(_)
        | StdTraitMethodName::Seek(_)
        | StdTraitMethodName::RangeBounds(_)
        | StdTraitMethodName::Report
        | StdTraitMethodName::BuildHasher => false,
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// A call of `method` through the witness of the impl it is of, where it goes through one:
    /// an impl a bound hands in or the crate writes, which the witness's method is, and a view,
    /// the ends of a range or a type's identity of the standard library's, which its runtime
    /// witness is. Nothing within where it does not.
    pub(crate) fn witnessed_call(
        &mut self,
        method: StdTraitMethodName,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let Some(proof) = call.proofs.first() else {
            return Some(None);
        };
        if method == StdTraitMethodName::TypeId {
            return self.type_id_of(proof, arguments, span, out).map(Some);
        }
        let Some(mut name) = witnessed_name(method) else {
            return Some(None);
        };
        let nested_handed = move |trait_id: StdTrait| -> Option<&'ir Proof> {
            proof.nested.iter().find(|nested| {
                nested.trait_ref.trait_id == TraitId::Std(trait_id) && handed(nested)
            })
        };
        let bound = matches!(
            proof.source,
            ProofSource::EnclosingBound { .. } | ProofSource::AssociatedTypeBound { .. }
        );
        if method == StdTraitMethodName::Extend && changed_in_place(&proof.trait_ref.self_ty) {
            name = "extendObject";
        }
        let forwarded_write = matches!(method, StdTraitMethodName::Write(_))
            && matches!(
                proof.trait_ref.self_ty,
                rydshift_ir::types::Type::Reference { mutable: true, .. }
            );
        // The line of the library's own a call made through one of its impls reports, where the
        // impl is one that tracks no caller.
        let mut library_site = None;
        let (proof, name) = if method == StdTraitMethodName::Source {
            // An error's source is the object's or the impl's own (`error_source`), but for a
            // bound's, which its witness gives.
            if !bound {
                return Some(None);
            }
            (proof, name)
        } else if handed(proof)
            || matches!(
                method,
                StdTraitMethodName::RangeBounds(_)
                    | StdTraitMethodName::Report
                    | StdTraitMethodName::BuildHasher
            )
        {
            // `report` and `build_hasher` are every impl's witness's, the standard library's and
            // an object's among them.
            (proof, name)
        } else if matches!(
            method,
            StdTraitMethodName::ExtendOne | StdTraitMethodName::ExtendReserve
        ) || method == StdTraitMethodName::Extend
            && matches!(
                proof.trait_ref.self_ty,
                rydshift_ir::types::Type::Tuple(_)
                    | rydshift_ir::types::Type::Std(
                        rydshift_ir::std_item::StdType::Path(
                            PathType::PathBuf | PathType::OsString
                        ),
                        _
                    )
            )
        {
            // Every impl's witness has its `extend_one` and `extend_reserve`, or Rust's defaults;
            // a tuple's `extend` is its witness's, each field's impl in turn, and a buffer of a
            // path's or of platform text pushes each item its witness views.
            (proof, name)
        } else if matches!(proof.source, ProofSource::Vtable { .. })
            && matches!(
                method,
                StdTraitMethodName::View(_)
                    | StdTraitMethodName::ToString
                    | StdTraitMethodName::Deref
                    | StdTraitMethodName::DerefMut
                    | StdTraitMethodName::Write(_)
            )
        {
            // An object of the runtime's views itself, dereferences itself, writes itself as a
            // string and is written to, by its own witness, which takes the `MutRef` a `&mut`
            // of an object is.
            (proof, name)
        } else if let StdTraitMethodName::View(view) = method
            && (!view.mutable() || !proof.trait_ref.types().next().is_some_and(changed_in_place))
        {
            // A view of the standard library's is its runtime witness, which takes a mutable
            // one's place as a `MutRef`: a `&mut` of an object of the runtime's is the object.
            (proof, name)
        } else if method == StdTraitMethodName::Into
            && let Some(from) = nested_handed(StdTrait::From)
        {
            // The standard library's `Into` is the `From` it is bound by, and its `TryInto` the
            // `TryFrom`. `into` tracks its caller and hands the location on to `from`.
            (from, "from")
        } else if method == StdTraitMethodName::TryInto
            && let Some(from) = nested_handed(StdTrait::TryFrom)
        {
            // `try_into` tracks no caller: the `try_from` it calls reports the library's line.
            library_site = Some(StdPanicSite::Library(LibrarySite::TryIntoTryFrom));
            (from, "tryFrom")
        } else if method == StdTraitMethodName::TryFrom
            && proof
                .nested
                .iter()
                .any(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::Into))
        {
            // The library's `try_from` of what is `Into` the type is its runtime witness, which
            // calls that `into` and hands it the library's line.
            (proof, name)
        } else if reads_or_writes(method) {
            // An `io::Write`, `io::Read`, `io::BufRead` or `io::Seek` of the standard library's is
            // its runtime witness.
            (proof, name)
        } else if matches!(method, StdTraitMethodName::Write(_))
            && let Some(writing) = proof
                .nested
                .iter()
                .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::FmtWrite))
        {
            (writing, name)
        } else {
            return Some(None);
        };
        // Whether vectored io is written or read in one call is asked of the value, which throws
        // nothing.
        let asked = matches!(
            method,
            StdTraitMethodName::IoWrite(IoWriteMethod::IsWriteVectored)
                | StdTraitMethodName::IoRead(IoReadMethod::IsReadVectored)
        );
        // A witness takes its reader or writer as a `MutRef`, and a `&mut` of an object of the
        // runtime's is the object.
        let in_place_writer = (reads_or_writes(method)
            || matches!(
                method,
                StdTraitMethodName::ExtendOne | StdTraitMethodName::ExtendReserve
            ))
            && !asked
            && call.type_arguments.first().is_some_and(changed_in_place);
        // A `&mut` of an object of the runtime's that changes in place is the object, which the
        // witness takes a `MutRef` of; a `&mut` of a trait object is its `MutRef` already.
        let in_place_view = (matches!(method, StdTraitMethodName::View(view) if view.mutable())
            || method == StdTraitMethodName::DerefMut
                && matches!(proof.source, ProofSource::Vtable { .. }))
            && changed_in_place(&proof.trait_ref.self_ty);
        let mut values = self.operands(arguments.iter(), out)?;
        if in_place_view && let Some(viewed) = values.first_mut() {
            *viewed = Runtime::MutRef
                .value()
                .member("of")
                .call(vec![viewed.clone()]);
        }
        if in_place_writer && let Some(writer) = values.first_mut() {
            *writer = Runtime::MutRef
                .value()
                .member("of")
                .call(vec![writer.clone()]);
        }
        if forwarded_write && let Some(writer) = values.first_mut() {
            *writer = writer.clone().member("value");
        }
        // A writer the resolver hands as the object itself is lent as the place of it, which an
        // object's witness takes.
        if matches!(method, StdTraitMethodName::Write(_))
            && matches!(proof.source, ProofSource::Vtable { .. })
            && let (Some(writer), Some(argument)) = (values.first_mut(), arguments.first())
            && matches!(argument.ty, rydshift_ir::types::Type::TraitObject(_))
        {
            let object = self.spill(writer.clone(), out);
            *writer = self.lent_object_reference(object, &argument.ty, span)?;
        }
        // What makes a collection, a sum or a product, or extends one, is handed how what it takes
        // is iterated.
        if takes_iterated(method) {
            let (Some(taken), Some(value)) = (call.proofs.get(1), values.pop()) else {
                self.module.error(
                    span,
                    "rydshift: a collection, a sum or a product made by an impl without what it takes",
                );
                return None;
            };
            values.push(value);
            values.push(SwiftExpression::Metatype(
                self.module.witness_type(taken, span)?,
            ));
        }
        // Rust's default `extend_one` hands the item to an `extend` that may leave it to drop.
        if method == StdTraitMethodName::ExtendOne {
            let item = proof.trait_ref.types().next();
            let glued = match item {
                Some(item) => self.module.has_glue(item, span)?,
                None => false,
            };
            values.push(match item.filter(|_| glued) {
                Some(item) => self.module.dropping_closure(item, span)?,
                None => SwiftExpression::Literal(Literal::Nil),
            });
        }
        // Generic code hands `to_owned` no drop of what a clone that panics leaves made: the
        // witnesses it is handed have nothing to drop there.
        if method == StdTraitMethodName::ToOwned {
            values.push(SwiftExpression::Literal(Literal::Nil));
        }
        // `contains` compares the start with the item and the item with the end, each by a
        // `PartialOrd` handed with the `PartialEq` it extends.
        if method == StdTraitMethodName::RangeBounds(RangeBoundsMethod::Contains) {
            let (Some(start), Some(end)) = (call.proofs.get(1), call.proofs.get(2)) else {
                self.module
                    .error(span, "rydshift: `contains` without its comparisons");
                return None;
            };
            for compared in [start, end] {
                values.extend(self.module.contains_comparison(compared, span)?);
            }
        }
        let called = self.witness(proof, span)?.member(name).call(values);
        let called = if asked { called } else { called.tried() };
        Some(Some(match library_site {
            Some(site) => self.hand_runtime_caller(called, CallerLocation::Std(site), span)?,
            None => called,
        }))
    }

    /// `Any::type_id` of what `arguments` borrows: the identity the witness of `proof` gives,
    /// once what is borrowed is evaluated. A witness generic code is handed is asked of the value,
    /// as a trait object's gives the identity of the value it was made of.
    fn type_id_of(
        &mut self,
        proof: &Proof,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if let ProofSource::Vtable { .. } = proof.source {
            return self.object_type_id(proof, arguments, span, out);
        }
        if let ProofSource::EnclosingBound { .. } | ProofSource::AssociatedTypeBound { .. } =
            proof.source
        {
            let mut values = self.operands(arguments.iter(), out)?.into_iter();
            let Some(value) = values.next() else {
                self.module.error(
                    span,
                    "rydshift: a call of `Any::type_id` without its receiver",
                );
                return None;
            };
            return Some(
                self.witness(proof, span)?
                    .member("typeId")
                    .call_with(vec![Argument {
                        label: Some("of".to_owned()),
                        value,
                    }]),
            );
        }
        for value in self.operands(arguments.iter(), out)? {
            out.push(Statement::Assign {
                target: SwiftExpression::name("_"),
                value,
            });
        }
        self.identity(proof, span)
    }

    /// The identity of the type `proof` proves `Any` of, which its witness gives.
    fn identity(&self, proof: &Proof, span: SpanId) -> Option<SwiftExpression> {
        Some(self.witness(proof, span)?.member("typeId").call(Vec::new()))
    }
}

impl SwiftCodegen<'_> {
    /// What `RangeBounds::contains` is handed of one of its comparisons, the `PartialOrd`
    /// `compared` proves: its witness, then that of the `PartialEq` it extends.
    pub(crate) fn contains_comparison(
        &self,
        compared: &Proof,
        span: SpanId,
    ) -> Option<[SwiftExpression; 2]> {
        let Some(equality) = compared
            .supertraits
            .iter()
            .find(|supertrait| supertrait.trait_ref.trait_id == TraitId::Std(StdTrait::PartialEq))
        else {
            self.error(
                span,
                "rydshift: a comparison of `contains` without the equality it extends",
            );
            return None;
        };
        Some([
            SwiftExpression::Metatype(self.witness_type(compared, span)?),
            SwiftExpression::Metatype(self.witness_type(equality, span)?),
        ])
    }
}
