//! `Formatter`'s methods, and the `Debug` builders it gives, each the runtime's of its name.

use rydshift_ir::call::{Call, Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::{BuilderMethod, DebugBuilder, FmtTrait, FormatterMethod};
use rydshift_ir::symbol::SpanId;

use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement};

/// How a formatter's method is reached: a property of its options, or a method that writes.
enum Reached {
    Property(&'static str),
    Written(&'static str),
}

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn formatter_method(
        &mut self,
        method: FormatterMethod,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let reached = match method {
            FormatterMethod::WriteStr => Reached::Written("writeStr"),
            FormatterMethod::DebugCLikeEnumWriteStr => Reached::Written("debugCLikeEnumWriteStr"),
            FormatterMethod::Pad => Reached::Written("pad"),
            FormatterMethod::PadIntegral => Reached::Written("padIntegral"),
            FormatterMethod::DebugStructFieldsFinish => Reached::Written("debugStructFieldsFinish"),
            FormatterMethod::DebugTupleFieldsFinish => Reached::Written("debugTupleFieldsFinish"),
            FormatterMethod::DebugStruct => Reached::Written("debugStruct"),
            FormatterMethod::DebugTuple => Reached::Written("debugTuple"),
            FormatterMethod::DebugList => Reached::Written("debugList"),
            FormatterMethod::DebugSet => Reached::Written("debugSet"),
            FormatterMethod::DebugMap => Reached::Written("debugMap"),
            FormatterMethod::Alternate => Reached::Property("alternate"),
            FormatterMethod::Width => Reached::Property("widthCount"),
            FormatterMethod::Precision => Reached::Property("precisionCount"),
            FormatterMethod::Fill => Reached::Property("fill"),
            FormatterMethod::SignPlus => Reached::Property("signPlus"),
            FormatterMethod::SignMinus => Reached::Property("signMinus"),
            FormatterMethod::SignAwareZeroPad => Reached::Property("zeroPad"),
            // What it gives is an `Option<fmt::Alignment>`, which a program matches by its
            // variants.
            FormatterMethod::Align => {
                return self.module.unsupported(Some(span), "`Formatter::align`");
            }
        };
        let mut values = self.operands(arguments.iter(), out)?.into_iter();
        let Some(formatter) = values.next() else {
            self.module.error(
                span,
                "rydshift: a method of a formatter without the formatter",
            );
            return None;
        };
        Some(match reached {
            Reached::Property(name) => formatter.member(name),
            Reached::Written(name) => formatter.member(name).call(values.collect()).tried(),
        })
    }

    pub(super) fn builder_call(
        &mut self,
        builder: DebugBuilder,
        method: BuilderMethod,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let name = match method {
            BuilderMethod::Entries => {
                return self.builder_entries(builder, call, arguments, span, out);
            }
            BuilderMethod::Field => "field",
            BuilderMethod::Entry => "entry",
            BuilderMethod::Key => "key",
            BuilderMethod::Value => "value",
            BuilderMethod::Finish => "finish",
            BuilderMethod::FinishNonExhaustive => "finishNonExhaustive",
        };
        let mut values = self.operands(arguments.iter(), out)?.into_iter();
        let Some(written) = values.next() else {
            self.module.error(
                span,
                "rydshift: a method of a `Debug` builder without the builder",
            );
            return None;
        };
        Some(written.member(name).call(values.collect()).tried())
    }

    /// `entries` of a list, a set or a map: the iterator of what `IntoIterator` makes of its
    /// argument, and the witness of the `Debug` of each part of an item.
    fn builder_entries(
        &mut self,
        builder: DebugBuilder,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let shown = match builder {
            DebugBuilder::List | DebugBuilder::Set => 1,
            DebugBuilder::Map => 2,
            DebugBuilder::Struct | DebugBuilder::Tuple => {
                self.module.error(
                    span,
                    "rydshift: `entries` of a `Debug` builder of a struct or a tuple",
                );
                return None;
            }
        };
        let [receiver, entries] = arguments else {
            self.module.error(
                span,
                "rydshift: a builder's `entries` without the builder and its entries",
            );
            return None;
        };
        // Rust drops each entry once it is written, and what made them once they end.
        for ty in call.type_arguments.iter().chain([&entries.ty]) {
            if self.module.has_glue(ty, span)? {
                return self.module.unsupported(
                    Some(span),
                    "the entries of a `Debug` builder that drop a value with a destructor",
                );
            }
        }
        // The `Debug` of each part of an entry, in the order the call proves them.
        let shows: Vec<&Proof> = call
            .proofs
            .iter()
            .filter(|proof| {
                proof.trait_ref.trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Debug))
            })
            .take(shown)
            .collect();
        if shows.len() != shown {
            self.module.error(
                span,
                "rydshift: a builder's entries without the `Debug` of what they show",
            );
            return None;
        }
        let mut witnesses = Vec::new();
        for proof in shows {
            witnesses.push(SwiftExpression::Metatype(
                self.module.witness_type(proof, span)?,
            ));
        }
        let mut values = self
            .operands([receiver, entries].into_iter(), out)?
            .into_iter();
        let (Some(written), Some(entries_value)) = (values.next(), values.next()) else {
            self.module.error(
                span,
                "rydshift: a builder's `entries` without the builder and its entries",
            );
            return None;
        };
        let iterator = self.iterator_of(entries_value, &entries.ty, &call.proofs, span)?;
        let mut handed = vec![iterator];
        handed.extend(witnesses);
        Some(written.member("entries").call(handed).tried())
    }
}
