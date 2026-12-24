//! The standard library's functions that the resolver has nothing to decide about, each the
//! runtime's: a static or a method of one of its types, including the current process identity.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::cell::CellFunction;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use self::called::{Called, Panics, closure_call, proved};
use self::choices::Chooser;
use self::members::{LibraryMember, library_member};
use self::pieces::{LocatedChange, Split, Trimmed};
use self::special::Special;
use super::strings::searched::Searched;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::changed_in_place;

mod arrays;
pub(super) mod called;
mod choices;
mod kept_buffers;
mod members;
mod owned;
mod pieces;
mod placed_bytes;
mod runs;
mod special;

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn library_call(
        &mut self,
        function: LibraryFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &'ir Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if let Some(placed) = self.placed_bytes_text(function, arguments, span, out) {
            return placed;
        }
        if self.unplaced_bytes_text(function, span) {
            return self.unread_in(arguments, |lowering| {
                lowering.library_function(function, call, arguments, output, span, out)
            });
        }
        self.library_function(function, call, arguments, output, span, out)
    }

    /// The call of the library's `function`, made as the runtime's member for it makes it.
    fn library_function(
        &mut self,
        function: LibraryFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &'ir Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if let Some(kept) = self.kept_buffer_call(function, arguments, span, out) {
            return kept;
        }
        let runtime = match library_member(function) {
            LibraryMember::Called(called, panics) => (called, panics),
            LibraryMember::Special(special) => match special {
                // `thread::panicking`: whether a destructor a panic unwinds through runs.
                Special::ThreadPanicking => {
                    return Some(Runtime::Panics.value().member("panicking"));
                }
                Special::ProcessId => {
                    return Some(Runtime::Process.value().member("id").call(Vec::new()));
                }
                Special::DefaultHasherNew => {
                    return Some(Runtime::DefaultHasher.value().call(Vec::new()));
                }
                // What searches text by a pattern is made of the searcher its pattern is.
                Special::StrRsplit => {
                    return self.text_search(Searched::Rsplit, arguments, output, span, out);
                }
                Special::StrSplitn => {
                    return self.text_search(Searched::Splitn, arguments, output, span, out);
                }
                Special::StrRsplitn => {
                    return self.text_search(Searched::Rsplitn, arguments, output, span, out);
                }
                Special::StrSplitTerminator => {
                    return self.text_search(
                        Searched::SplitTerminator,
                        arguments,
                        output,
                        span,
                        out,
                    );
                }
                Special::StrRsplitTerminator => {
                    return self.text_search(
                        Searched::RsplitTerminator,
                        arguments,
                        output,
                        span,
                        out,
                    );
                }
                Special::StrSplitInclusive => {
                    return self.text_search(
                        Searched::SplitInclusive,
                        arguments,
                        output,
                        span,
                        out,
                    );
                }
                Special::StrMatches => {
                    return self.text_search(Searched::Matches, arguments, output, span, out);
                }
                Special::StrRmatches => {
                    return self.text_search(Searched::Rmatches, arguments, output, span, out);
                }
                Special::StrMatchIndices => {
                    return self.text_search(Searched::MatchIndices, arguments, output, span, out);
                }
                Special::StrRmatchIndices => {
                    return self.text_search(Searched::RmatchIndices, arguments, output, span, out);
                }
                Special::StrRsplitOnce => {
                    return self.text_search(Searched::RsplitOnce, arguments, output, span, out);
                }
                Special::StrReplacen => {
                    return self.text_search(Searched::Replacen, arguments, output, span, out);
                }
                // A borrow of what a result holds is what it holds, and a copy of a shared one Swift's
                // own.
                Special::ResultAsRef => return self.one(arguments, span, out),
                // A shared borrow is the value Swift copies; a `&mut` of a `Copy` value, which is no
                // object of the runtime's, is read through its place.
                Special::ResultCopied => {
                    let Some(Type::Std(StdType::Result, parts)) =
                        arguments.first().map(|result| &result.ty)
                    else {
                        self.module
                            .error(span, "rydshift: `Result::copied` of what is no result");
                        return None;
                    };
                    let Some(Type::Reference { mutable, pointee }) = parts.first() else {
                        self.module.error(
                            span,
                            "rydshift: `Result::copied` of a result of no reference",
                        );
                        return None;
                    };
                    if !*mutable {
                        return self.one(arguments, span, out);
                    }
                    let result = self.one(arguments, span, out)?;
                    let held = self.fresh("held");
                    let place = self.ty(
                        &Type::Reference {
                            mutable: true,
                            pointee: pointee.clone(),
                        },
                        span,
                    )?;
                    let read = SwiftExpression::Closure {
                        params: vec![(held.clone(), place)],
                        throws: None,
                        output: self.ty(pointee, span)?,
                        body: vec![Statement::Return(Some(
                            SwiftExpression::Name(held).member("value"),
                        ))],
                    };
                    return Some(result.member("map").call(vec![read]).tried());
                }
                Special::ArrayFromFn => {
                    return self.array_from_fn(arguments, output, span, out);
                }
                // What has no state but its type's is made by the type's initializer.
                Special::WeakNew => {
                    return Some(
                        SwiftExpression::TypeName(self.ty(output, span)?).call(Vec::new()),
                    );
                }
                // Rust's `map` of an array drops what it has made and what is left as a panic
                // unwinds through it, which the runtime's is handed the glue of.
                Special::ArrayMap => {
                    if self.array_map_drops(arguments, output, span)? {
                        return self.dropping_array_map(arguments, output, span, out);
                    }
                    (Called::Method("map"), Panics::May)
                }
                Special::ResultIter => {
                    let result = arguments.first()?;
                    let value = self.one(arguments, span, out)?;
                    return self.result_items(value, &result.ty, false, span, out);
                }
                // `into_owned` and `to_mut` of a `Cow`, handed the `ToOwned` of what it borrows; a
                // `&mut` of an object of the runtime's that `to_mut` gives is the object.
                Special::CowIntoOwned => {
                    let (_, owned) = self.cow_parts(arguments, span)?;
                    let handed = self.owning_handed(call, owned, span)?;
                    let cow = self.one(arguments, span, out)?;
                    return Some(cow.member("intoOwned").call(handed).tried());
                }
                Special::CowToMut => {
                    let (cow_type, owned) = self.cow_parts(arguments, span)?;
                    let mut handed = vec![self.one(arguments, span, out)?];
                    handed.extend(self.owning_handed(call, owned, span)?);
                    let method = if changed_in_place(owned) {
                        "toMutObject"
                    } else {
                        "toMut"
                    };
                    return Some(
                        SwiftExpression::TypeName(self.ty(cow_type, span)?)
                            .member(method)
                            .call(handed)
                            .tried(),
                    );
                }
                // A borrow of what a bound holds is what it holds.
                Special::BoundAsRef => return self.one(arguments, span, out),
                Special::BoundCloned => {
                    let Some(proof) = proved(call, StdTrait::Clone) else {
                        self.module
                            .error(span, "rydshift: `cloned` without the `Clone` it clones by");
                        return None;
                    };
                    let witness = self.module.witness_type(proof, span)?;
                    let bound = self.one(arguments, span, out)?;
                    return Some(
                        bound
                            .member("cloned")
                            .call(vec![SwiftExpression::Metatype(witness)])
                            .tried(),
                    );
                }
                Special::ArcNew => {
                    return self.cell_call(CellFunction::RcNew, call, arguments, output, span, out);
                }
                Special::MutexNew => {
                    let values = self.operands(arguments.iter(), out)?;
                    return Some(SwiftExpression::TypeName(self.ty(output, span)?).call(values));
                }
                Special::MutexIsPoisoned => {
                    return Some(self.one(arguments, span, out)?.member("isPoisoned"));
                }
                Special::PoisonErrorNew => {
                    let values = self.operands(arguments.iter(), out)?;
                    return Some(SwiftExpression::TypeName(self.ty(output, span)?).call(values));
                }
                // As `Option`'s: its location is handed to nothing.
                Special::ResultUnwrapOrElse => {
                    self.caller_consumed = true;
                    (Called::Method("unwrapOrElse"), Panics::May)
                }
                Special::CmpMaxBy => {
                    return self.chosen_by(Chooser::MaxBy, call, arguments, span, out);
                }
                Special::CmpMinBy => {
                    return self.chosen_by(Chooser::MinBy, call, arguments, span, out);
                }
                Special::CmpMaxByKey => {
                    return self.chosen_by(Chooser::MaxByKey, call, arguments, span, out);
                }
                Special::CmpMinByKey => {
                    return self.chosen_by(Chooser::MinByKey, call, arguments, span, out);
                }
                // A size of zero panics.
                // A size of zero panics.
                Special::SliceChunksExact => {
                    return self.slices_call("chunksExact", Panics::May, arguments, span, out);
                }
                Special::SliceEscapeAscii => {
                    return self.slices_call("escapeAscii", Panics::Never, arguments, span, out);
                }
                Special::SliceUtf8Chunks => {
                    return self.slices_call("utf8Chunks", Panics::Never, arguments, span, out);
                }
                // What decodes is made an iterator of its units as its `IntoIterator` makes one.
                Special::CharDecodeUtf16 => {
                    let Some(units) = arguments.first() else {
                        self.module
                            .error(span, "rydshift: `decode_utf16` without its units");
                        return None;
                    };
                    let value = self.one(arguments, span, out)?;
                    let iterator = self.iterator_of(value, &units.ty, &call.proofs, span)?;
                    return Some(
                        Runtime::Char
                            .value()
                            .member("decodeUtf16")
                            .call(vec![iterator]),
                    );
                }
                Special::StrStripCircumfix => {
                    return self.strip_circumfix(arguments, span, out);
                }
                Special::StrTrimPrefix => {
                    return self.trim_affix(Trimmed::Prefix, arguments, span, out);
                }
                Special::StrTrimSuffix => {
                    return self.trim_affix(Trimmed::Suffix, arguments, span, out);
                }
                Special::SliceCopyFromSlice => {
                    return self.located_slice_change(
                        LocatedChange::CopyFromSlice,
                        call,
                        arguments,
                        span,
                        out,
                    );
                }
                Special::SliceCopyWithin => {
                    return self.located_slice_change(
                        LocatedChange::CopyWithin,
                        call,
                        arguments,
                        span,
                        out,
                    );
                }
                Special::SliceFillWith => {
                    return self.fill_with(arguments, output, span, out);
                }
                Special::SliceSplitFirst => {
                    return self.split_end(Split::First, arguments, span, out);
                }
                Special::SliceSplitLast => {
                    return self.split_end(Split::Last, arguments, span, out);
                }
            },
        };
        let closures = closure_call(function);
        self.library_runtime_call(runtime, closures, arguments, output, span, out)
    }

    /// `method` of the slice `arguments` begin with, the runtime's static of `Slices` of its
    /// element, which panics as `panics` says.
    fn slices_call(
        &mut self,
        method: &str,
        panics: Panics,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(Type::Slice(element)) = arguments.first().map(|slice| slice.ty.peel_references())
        else {
            // rustc makes the receiver the slice the method is of, through `Deref` or unsizing.
            self.module.error(
                span,
                "rydshift: a method of a slice of what rustc made no slice",
            );
            return None;
        };
        let slices = Runtime::Slices.ty(vec![self.ty(element, span)?]);
        let values = self.operands(arguments.iter(), out)?;
        let called = SwiftExpression::TypeName(slices)
            .member(method)
            .call(values);
        Some(match panics {
            Panics::May => called.tried(),
            Panics::Never => called,
        })
    }
}
