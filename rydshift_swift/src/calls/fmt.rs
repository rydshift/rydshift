//! `std::fmt`: templates, their arguments, and printing.

use rydshift_ir::call::{Call, Proof};
use rydshift_ir::expression::Expression;
use rydshift_ir::format::{Align, Count, DebugHex, Placeholder};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::fmt::{FmtFunction, FormatterMethod, Written};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::runtime::{Runtime, panic_type};
use crate::swift::{
    Argument, Expression as SwiftExpression, Literal, Statement, Type as SwiftType,
};

/// A placeholder of a template as the runtime's `Placeholder`.
pub(crate) fn placeholder(placeholder: &Placeholder) -> SwiftExpression {
    let labelled = |label: &str, value| Argument {
        label: Some(label.to_owned()),
        value,
    };
    let flag = |value: bool| SwiftExpression::Literal(Literal::Bool(value));
    let optional =
        |value: Option<SwiftExpression>| value.unwrap_or(SwiftExpression::Literal(Literal::Nil));
    let count = |count: Option<Count>| {
        optional(count.map(|count| {
            match count {
                Count::Literal(value) => SwiftExpression::Implicit("literal".to_owned())
                    .call(vec![SwiftExpression::index(usize::from(value))]),
                Count::Argument(index) => SwiftExpression::Implicit("argument".to_owned())
                    .call(vec![SwiftExpression::index(usize::from(index))]),
            }
        }))
    };
    let align = optional(placeholder.align.map(|align| {
        SwiftExpression::Implicit(
            match align {
                Align::Left => "left",
                Align::Right => "right",
                Align::Center => "center",
            }
            .to_owned(),
        )
    }));
    let debug_hex = optional(placeholder.debug_hex.map(|hex| {
        SwiftExpression::Implicit(
            match hex {
                DebugHex::Lower => "lower",
                DebugHex::Upper => "upper",
            }
            .to_owned(),
        )
    }));
    SwiftExpression::Call {
        callee: Box::new(Runtime::Piece.value().member("placeholder")),
        arguments: vec![Argument::unlabelled(SwiftExpression::Call {
            callee: Box::new(Runtime::Placeholder.value()),
            arguments: vec![
                labelled("argument", SwiftExpression::index(placeholder.argument)),
                labelled(
                    "fill",
                    SwiftExpression::Literal(Literal::Scalar(placeholder.fill)),
                ),
                labelled("align", align),
                labelled("signPlus", flag(placeholder.sign_plus)),
                labelled("signMinus", flag(placeholder.sign_minus)),
                labelled("alternate", flag(placeholder.alternate)),
                labelled("zeroPad", flag(placeholder.zero_pad)),
                labelled("debugHex", debug_hex),
                labelled("width", count(placeholder.width)),
                labelled("precision", count(placeholder.precision)),
            ],
        })],
    }
}

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn fmt_call(
        &mut self,
        function: FmtFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        match function {
            FmtFunction::ArgumentNew(_) => {
                let Some(proof) = call.proofs.first() else {
                    self.module
                        .error(span, "rydshift: a formatting argument without its impl");
                    return None;
                };
                let witness = self.witness(proof, span)?;
                let value = self.one(arguments, span, out)?;
                self.fmt_argument(&witness, value, &proof.trait_ref.self_ty, span, out)
            }
            FmtFunction::ArgumentCount => {
                let value = self.one(arguments, span, out)?;
                Some(
                    Runtime::Argument.value().call_labelled(
                        "count",
                        SwiftExpression::TypeName(SwiftType::named("Swift", &["Int"]))
                            .call(vec![value]),
                    ),
                )
            }
            FmtFunction::Print => {
                let value = self.one(arguments, span, out)?;
                Some(
                    Runtime::Io
                        .value()
                        .member("print")
                        .call(vec![value])
                        .tried(),
                )
            }
            FmtFunction::Eprint => {
                let value = self.one(arguments, span, out)?;
                Some(
                    Runtime::Io
                        .value()
                        .member("eprint")
                        .call(vec![value])
                        .tried(),
                )
            }
            FmtFunction::MustUse => self.one(arguments, span, out),
            FmtFunction::ArgumentsFromStr => {
                let text = self.one(arguments, span, out)?;
                Some(Runtime::Arguments.value().call_labelled("text", text))
            }
            FmtFunction::Write(written) => {
                let [receiver, value] = arguments else {
                    self.module.error(
                        span,
                        "rydshift: a write of other than one value to its writer",
                    );
                    return None;
                };
                // A formatter, or a `String`, which is `fmt::Write` and never fails.
                if !matches!(
                    receiver.ty.peel_references(),
                    Type::Std(StdType::Formatter | StdType::String, _)
                ) {
                    return self
                        .module
                        .unsupported(Some(span), "a write to this writer");
                }
                let mut values = self
                    .operands([receiver, value].into_iter(), out)?
                    .into_iter();
                let (Some(formatter), Some(value)) = (values.next(), values.next()) else {
                    self.module.error(
                        span,
                        "rydshift: a write of other than one value to its writer",
                    );
                    return None;
                };
                let method = match written {
                    Written::Arguments => "writeFmt",
                    Written::Text => "writeStr",
                    Written::Char => "writeChar",
                };
                let write = formatter.member(method).call(vec![value]);
                // A `String`'s `write_str` and `write_char` push, which cannot panic.
                let pushed = matches!(written, Written::Text | Written::Char)
                    && matches!(receiver.ty.peel_references(), Type::Std(StdType::String, _));
                Some(if pushed { write } else { write.tried() })
            }
            FmtFunction::DebugStructFinish(_) => {
                let mut values = self.operands(arguments.iter(), out)?.into_iter();
                let (Some(formatter), Some(name)) = (values.next(), values.next()) else {
                    self.module.error(
                        span,
                        "rydshift: a `Debug` of a struct without its formatter",
                    );
                    return None;
                };
                let rest: Vec<SwiftExpression> = values.collect();
                let mut fields = Vec::new();
                for (pair, proof) in rest.chunks(2).zip(&call.proofs) {
                    let [name, value] = pair else {
                        self.module.error(
                            span,
                            "rydshift: a field of a `Debug` of a struct without its name",
                        );
                        return None;
                    };
                    let shown = self.debug_of(value.clone(), proof, span, out)?;
                    fields.push(SwiftExpression::Tuple(vec![name.clone(), shown]));
                }
                Some(
                    Runtime::Formatter
                        .value()
                        .member("debugStruct")
                        .call(vec![formatter, name, SwiftExpression::Array(fields)])
                        .tried(),
                )
            }
            FmtFunction::DebugTupleFinish(_) => {
                let mut values = self.operands(arguments.iter(), out)?.into_iter();
                let (Some(formatter), Some(name)) = (values.next(), values.next()) else {
                    self.module
                        .error(span, "rydshift: a `Debug` of a tuple without its formatter");
                    return None;
                };
                let mut fields = Vec::new();
                for (value, proof) in values.zip(&call.proofs) {
                    fields.push(self.debug_of(value, proof, span, out)?);
                }
                Some(
                    Runtime::Formatter
                        .value()
                        .member("debugTuple")
                        .call(vec![formatter, name, SwiftExpression::Array(fields)])
                        .tried(),
                )
            }
            FmtFunction::Formatter(FormatterMethod::WriteStr) => {
                let mut values = self.operands(arguments.iter(), out)?.into_iter();
                let (Some(formatter), Some(text)) = (values.next(), values.next()) else {
                    self.module.error(
                        span,
                        "rydshift: a `write_str` without its formatter and text",
                    );
                    return None;
                };
                Some(formatter.member("writeStr").call(vec![text]).tried())
            }
            FmtFunction::Formatter(FormatterMethod::DebugCLikeEnumWriteStr) => {
                let mut values = self.operands(arguments.iter(), out)?.into_iter();
                let (Some(formatter), Some(names), Some(start)) =
                    (values.next(), values.next(), values.next())
                else {
                    self.module.error(
                        span,
                        "rydshift: a derived `Debug` of a fieldless enum without its formatter, names and start",
                    );
                    return None;
                };
                Some(
                    formatter
                        .member("debugCLikeEnumWriteStr")
                        .call(vec![names, start])
                        .tried(),
                )
            }
            FmtFunction::Format => {
                let arguments = self.one(arguments, span, out)?;
                Some(
                    Runtime::RustString
                        .value()
                        .member("format")
                        .call(vec![arguments])
                        .tried(),
                )
            }
            FmtFunction::ArgumentsAsStr
            | FmtFunction::Formatter(
                FormatterMethod::Pad
                | FormatterMethod::PadIntegral
                | FormatterMethod::Alternate
                | FormatterMethod::Width
                | FormatterMethod::Precision
                | FormatterMethod::Fill
                | FormatterMethod::Align
                | FormatterMethod::SignPlus
                | FormatterMethod::SignMinus
                | FormatterMethod::SignAwareZeroPad
                | FormatterMethod::DebugStructFieldsFinish
                | FormatterMethod::DebugStruct
                | FormatterMethod::DebugTuple
                | FormatterMethod::DebugList
                | FormatterMethod::DebugSet
                | FormatterMethod::DebugMap,
            )
            | FmtFunction::Builder(..) => self
                .module
                .unsupported(Some(span), &format!("`std::fmt`'s `{function:?}`")),
        }
    }

    /// The runtime's `Argument` that writes `value` by the implementation `witness`, which
    /// formats values of `ty`.
    pub(crate) fn fmt_argument(
        &mut self,
        witness: &SwiftExpression,
        value: SwiftExpression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        self.written_by(Runtime::Argument, witness, value, ty, span, out)
    }

    /// The runtime's `wrapper` that writes `value` by the implementation `witness`, which formats
    /// values of `ty`: an `Argument`, or a `DynDebug`. The value is held where it is evaluated, which the wrapper
    /// then writes when it is formatted.
    pub(crate) fn written_by(
        &mut self,
        wrapper: Runtime,
        witness: &SwiftExpression,
        value: SwiftExpression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let value = self.spill_typed(value, ty, span, out)?;
        let formatter = self.fresh("formatter");
        Some(wrapper.value().call(vec![SwiftExpression::Closure {
            params: vec![(formatter.clone(), Runtime::Formatter.ty(Vec::new()))],
            throws: Some(panic_type()),
            output: Runtime::FmtResult.ty(Vec::new()),
            body: vec![Statement::Return(Some(
                witness
                    .clone()
                    .member("fmt")
                    .call(vec![value, SwiftExpression::Name(formatter)])
                    .tried(),
            ))],
        }]))
    }

    /// `value` as a `&dyn Debug`, which writes it by the impl `proof` selects.
    fn debug_of(
        &mut self,
        value: SwiftExpression,
        proof: &Proof,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let witness = self.witness(proof, span)?;
        let ty = &proof.trait_ref.self_ty;
        self.written_by(Runtime::DynDebug, &witness, value, ty, span, out)
    }

    /// The value of the one argument of a call.
    pub(crate) fn one(
        &mut self,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let [argument] = arguments else {
            self.module
                .error(span, "rydshift: a call of one argument with other than one");
            return None;
        };
        self.value(argument, out)
    }

    /// The witness of the impl `proof` selects, as a value whose static functions are the
    /// impl's methods.
    pub(crate) fn witness(&self, proof: &Proof, span: SpanId) -> Option<SwiftExpression> {
        Some(SwiftExpression::TypeName(
            self.module.witness_type(proof, span)?,
        ))
    }
}
