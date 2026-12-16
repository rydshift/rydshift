//! `String` and `str`.

pub(super) mod searched;

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::slice::generic_index;
use rydshift_ir::std_item::string::StringFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use self::searched::Searched;
use super::indexing::text::TextSlice;
use super::iterators::owning::Called;
use super::ranges::slice_bounds;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn string_call(
        &mut self,
        function: StringFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        // `get` of text by a range takes the range apart, as an index of the text does.
        if function == StringFunction::Get
            && let [text, range] = arguments
        {
            // An index of a type generic code is handed reaches what its `SliceIndex` does.
            if generic_index(&range.ty) {
                return self.generic_got(&call.proofs, text, range, false, span, out);
            }
            return self.text_sliced(text, range, TextSlice::Get, None, span, out);
        }
        // `get_mut` lends the text by the witness of its `SliceIndex<str>`, which every range has.
        if function == StringFunction::GetMut
            && let [text, range] = arguments
        {
            return self.generic_got(&call.proofs, text, range, true, span, out);
        }
        let mut values = self.operands(arguments.iter(), out)?;
        // A closure pattern that owns a value is dropped once the search ends, or held by the
        // split that steps it, by its searcher where a clone of the split clones it.
        let owned = if function == StringFunction::Split
            && searched::searcher_owns(Searched::Split, arguments)
        {
            Vec::new()
        } else {
            self.owned_closures(&mut values, arguments, None, Called::ByReference, span, out)?
        };
        let mut values = values.into_iter();
        let mut receiver = || {
            let receiver = values.next();
            if receiver.is_none() {
                self.module
                    .error(span, "rydshift: a method of text without the text");
            }
            receiver
        };
        // A method of `str` is called with a `&str`, which a `String` derefs to before.
        let made = match function {
            StringFunction::New => Runtime::RustString.value().call(Vec::new()),
            // `as_mut_str` lends the text to be written; `as_str` and `Deref` read it.
            StringFunction::Deref if matches!(output, Type::Reference { mutable: true, .. }) => {
                receiver()?.member("lentStr").call(Vec::new())
            }
            StringFunction::Deref => receiver()?.member("str"),
            StringFunction::Len => receiver()?.member("len"),
            StringFunction::Capacity => receiver()?.member("capacity"),
            StringFunction::Reserve | StringFunction::ReserveExact => {
                let text = receiver()?;
                let method = if function == StringFunction::Reserve {
                    "reserve"
                } else {
                    "reserveExact"
                };
                text.member(method).call(values.collect()).tried()
            }
            StringFunction::TryReserve => receiver()?.member("tryReserve").call(values.collect()),
            StringFunction::TryReserveExact => {
                receiver()?.member("tryReserveExact").call(values.collect())
            }
            StringFunction::ShrinkToFit => receiver()?.member("shrinkToFit").call(Vec::new()),
            StringFunction::ShrinkTo => receiver()?.member("shrinkTo").call(values.collect()),
            StringFunction::IsEmpty => receiver()?.member("isEmpty"),
            StringFunction::Push => {
                let text = receiver()?;
                text.member("push").call(values.collect()).tried()
            }
            StringFunction::PushStr => {
                let text = receiver()?;
                text.member("pushStr").call(values.collect()).tried()
            }
            StringFunction::Clear => receiver()?.member("clear").call(Vec::new()),
            StringFunction::Remove => {
                let text = receiver()?;
                text.member("remove").call(values.collect()).tried()
            }
            StringFunction::Find => {
                let text = receiver()?;
                self.patterned(text, "find", arguments, values.next(), span)?
            }
            StringFunction::Rfind => {
                let text = receiver()?;
                self.patterned(text, "rfind", arguments, values.next(), span)?
            }
            StringFunction::Contains => {
                let text = receiver()?;
                self.patterned(text, "contains", arguments, values.next(), span)?
            }
            StringFunction::StartsWith => {
                let text = receiver()?;
                self.patterned(text, "startsWith", arguments, values.next(), span)?
            }
            StringFunction::EndsWith => {
                let text = receiver()?;
                self.patterned(text, "endsWith", arguments, values.next(), span)?
            }
            StringFunction::StripPrefix => {
                let text = receiver()?;
                self.patterned(text, "stripPrefix", arguments, values.next(), span)?
            }
            StringFunction::StripSuffix => {
                let text = receiver()?;
                self.patterned(text, "stripSuffix", arguments, values.next(), span)?
            }
            StringFunction::Truncate => {
                let text = receiver()?;
                text.member("truncate").call(values.collect()).tried()
            }
            StringFunction::Pop => receiver()?.member("pop").call(Vec::new()),
            // The closure is handed each `char` in order.
            StringFunction::Retain => {
                let text = receiver()?;
                text.member("retain").call(values.collect()).tried()
            }
            // An index that starts no `char` panics.
            StringFunction::Insert => {
                let text = receiver()?;
                text.member("insert").call(values.collect()).tried()
            }
            StringFunction::InsertStr => {
                let text = receiver()?;
                text.member("insertStr").call(values.collect()).tried()
            }
            // A line is lent as the text of it.
            StringFunction::Lines => receiver()?.member("lines").call(Vec::new()),
            // The text of the range is given up at once, as its `char`s.
            StringFunction::Drain => {
                if !arguments
                    .get(1)
                    .is_some_and(|range| slice_bounds(&range.ty))
                {
                    self.module.error(
                        span,
                        "rydshift: a resolved string range was not normalized to slice bounds",
                    );
                    return None;
                }
                let text = receiver()?;
                text.member("drain").call(values.collect()).tried()
            }
            // The range is replaced where it starts and ends at a `char`.
            StringFunction::ReplaceRange => {
                if !arguments
                    .get(1)
                    .is_some_and(|range| slice_bounds(&range.ty))
                {
                    self.module.error(
                        span,
                        "rydshift: a resolved string range was not normalized to slice bounds",
                    );
                    return None;
                }
                let text = receiver()?;
                text.member("replaceRange").call(values.collect()).tried()
            }
            StringFunction::Trim => receiver()?.member("trim").call(Vec::new()),
            StringFunction::TrimStart => receiver()?.member("trimStart").call(Vec::new()),
            StringFunction::TrimEnd => receiver()?.member("trimEnd").call(Vec::new()),
            StringFunction::Chars => Runtime::Chars.value().call(vec![receiver()?]),
            StringFunction::CharIndices => Runtime::CharIndices.value().call(vec![receiver()?]),
            // `Bytes` is `Copied` of a slice's iterator, which the runtime's `Elements` of the
            // text's bytes is, read by position wherever, as `Bytes` is `TrustedRandomAccess`.
            StringFunction::Bytes => SwiftExpression::TypeName(Runtime::Elements.ty(Vec::new()))
                .call(vec![
                    receiver()?.member("bytes"),
                    SwiftExpression::Implicit("coercible".to_owned()),
                ]),
            StringFunction::Parse => {
                let text = receiver()?;
                let Type::Std(StdType::Result, parts) = output.peel_references() else {
                    self.module
                        .error(span, "rydshift: text parsed as other than a `Result`");
                    return None;
                };
                return self.parsed_by(text, parts.first(), &call.proofs, span);
            }
            StringFunction::ToUppercase => {
                receiver()?.member("toUppercase").call(Vec::new()).tried()
            }
            StringFunction::ToLowercase => {
                receiver()?.member("toLowercase").call(Vec::new()).tried()
            }
            StringFunction::ToAsciiUppercase => {
                receiver()?.member("toAsciiUppercase").call(Vec::new())
            }
            StringFunction::ToAsciiLowercase => {
                receiver()?.member("toAsciiLowercase").call(Vec::new())
            }
            StringFunction::MakeAsciiUppercase | StringFunction::MakeAsciiLowercase => {
                let text = receiver()?;
                let method = if function == StringFunction::MakeAsciiUppercase {
                    "toAsciiUppercase"
                } else {
                    "toAsciiLowercase"
                };
                let changed = text.clone().member("value").member(method).call(Vec::new());
                out.push(Statement::Assign {
                    target: text.member("value"),
                    value: changed.member("str"),
                });
                SwiftExpression::Tuple(Vec::new())
            }
            StringFunction::AsBytes => receiver()?.member("bytes"),
            StringFunction::SplitWhitespace => {
                receiver()?.member("splitWhitespace").call(Vec::new())
            }
            // The text is repeated whole, its length checked as `slice::repeat` checks it.
            StringFunction::Repeat => {
                let text = receiver()?;
                text.member("repeat").call(values.collect()).tried()
            }
            StringFunction::EqIgnoreAsciiCase => {
                let text = receiver()?;
                text.member("eqIgnoreAsciiCase").call(values.collect())
            }
            // An index that starts no `char` panics.
            StringFunction::SplitOff => {
                let text = receiver()?;
                text.member("splitOff").call(values.collect()).tried()
            }
            StringFunction::Split => {
                self.searched(Searched::Split, values.collect(), arguments, span)?
            }
            StringFunction::SplitOnce => {
                self.searched(Searched::SplitOnce, values.collect(), arguments, span)?
            }
            StringFunction::Replace => {
                self.searched(Searched::Replace, values.collect(), arguments, span)?
            }
            StringFunction::TrimMatches => {
                self.searched(Searched::TrimMatches, values.collect(), arguments, span)?
            }
            StringFunction::TrimStartMatches => self.searched(
                Searched::TrimStartMatches,
                values.collect(),
                arguments,
                span,
            )?,
            StringFunction::TrimEndMatches => {
                self.searched(Searched::TrimEndMatches, values.collect(), arguments, span)?
            }
            StringFunction::Index | StringFunction::Get | StringFunction::GetMut => {
                self.module.error(
                    span,
                    "rydshift: resolved text indexing did not lower through the indexing path",
                );
                return None;
            }
        };
        self.patterns_released(made, owned, function == StringFunction::Split, output, span)
    }

    /// `text`'s method `name` of a pattern: a `char`, text or a closure of a `char`, which the
    /// runtime's `Str` matches by its overloads, and a `String` matched as its text.
    fn patterned(
        &self,
        text: SwiftExpression,
        name: &str,
        arguments: &[Expression],
        pattern: Option<SwiftExpression>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let (Some(argument), Some(pattern)) = (arguments.get(1), pattern) else {
            self.module.error(
                span,
                "rydshift: a method of text by a pattern without its pattern",
            );
            return None;
        };
        self.patterned_by(text, name, &argument.ty, pattern, span)
    }

    /// The same, of `pattern`, the value of a pattern of type `ty`.
    pub(in crate::calls) fn patterned_by(
        &self,
        text: SwiftExpression,
        name: &str,
        ty: &Type,
        pattern: SwiftExpression,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let (pattern, may_panic) = match ty {
            Type::Function { .. } => (pattern, true),
            Type::Reference {
                mutable: false,
                pointee,
            } if matches!(**pointee, Type::Function { .. }) => (pattern, true),
            Type::Reference {
                mutable: true,
                pointee,
            } if matches!(**pointee, Type::Function { .. }) => (pattern.member("value"), true),
            _ => match ty.peel_references() {
                Type::Char | Type::Str => (pattern, false),
                Type::Std(StdType::String, _) => (pattern.member("str"), false),
                Type::Array { element, .. } if **element == Type::Char => {
                    (SwiftExpression::Whole(Box::new(pattern)), true)
                }
                Type::Slice(element) if **element == Type::Char => (pattern, true),
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Int(_)
                | Type::Float(_)
                | Type::Parameter(_)
                | Type::Projection { .. }
                | Type::Reference { .. }
                | Type::RawPointer { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Adt(..)
                | Type::Std(..)
                | Type::Host(_) => {
                    self.module.error(
                        span,
                        "rydshift: rustc resolved a text pattern outside the sealed `Pattern` implementations",
                    );
                    return None;
                }
            },
        };
        let called = text.member(name).call(vec![pattern]);
        Some(if may_panic { called.tried() } else { called })
    }
}
