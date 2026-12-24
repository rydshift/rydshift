//! `std::fmt`: templates, their arguments, and printing.

mod formatter;

use rydshift_ir::call::{Call, Proof};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::format::{Align, Count, DebugHex, Placeholder};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::fmt::{FmtFunction, Written};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::body::references::without_copy;
use crate::runtime::Runtime;
use crate::runtime::dyn_witness::DynWitness;
use crate::runtime::thrown::panics;
use crate::swift::{Argument, Expression as SwiftExpression, Literal, Statement};

/// The case of the runtime's `Alignment` that `align` is.
pub(crate) fn alignment_case(align: Align) -> &'static str {
    match align {
        Align::Left => "left",
        Align::Right => "right",
        Align::Center => "center",
    }
}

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
    let align = optional(
        placeholder
            .align
            .map(|align| SwiftExpression::Implicit(alignment_case(align).to_owned())),
    );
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
                // The `MutRef` of an addressed reference is held as it is.
                if let Some(kept) = self.pointer_argument(proof, arguments, span, out) {
                    let held = self.spill(kept, out);
                    return Some(self.written_held(Runtime::Argument, &witness, held));
                }
                let value = self.one(arguments, span, out)?;
                self.fmt_argument(&witness, value, &proof.trait_ref.self_ty, span, out)
            }
            // `Argument::from_usize` tracks its caller, the `format_args!` it is written by.
            FmtFunction::ArgumentCount => {
                let value = self.one(arguments, span, out)?;
                let Some(caller) = call.caller else {
                    self.module.error(
                        span,
                        "rydshift: a formatting count without its caller location",
                    );
                    return None;
                };
                let location = self.caller_location(caller, span)?;
                Some(
                    Runtime::Argument
                        .value()
                        .call_with(vec![
                            Argument {
                                label: Some("count".to_owned()),
                                value,
                            },
                            Argument {
                                label: Some("at".to_owned()),
                                value: location,
                            },
                        ])
                        .tried(),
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
                // A formatter, or a `String`, which is `fmt::Write` and never fails: the driver
                // writes to any other writer through its impl.
                if !matches!(
                    receiver.ty.peel_references(),
                    Type::Std(StdType::Formatter | StdType::String, _)
                ) {
                    self.module.error(
                        span,
                        "rydshift: a write of the standard library's to what is no formatter or string",
                    );
                    return None;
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
                // A `String`'s `write_str` and `write_char` push, which panics past its capacity.
                Some(formatter.member(method).call(vec![value]).tried())
            }
            FmtFunction::DebugStructFinish(_) => {
                let [formatter, name, named @ ..] = arguments else {
                    self.module.error(
                        span,
                        "rydshift: a `Debug` of a struct without its formatter",
                    );
                    return None;
                };
                let formatter = self.value(formatter, out)?;
                let name = self.value(name, out)?;
                let mut fields = Vec::new();
                for (pair, proof) in named.chunks(2).zip(&call.proofs) {
                    let [field, value] = pair else {
                        self.module.error(
                            span,
                            "rydshift: a field of a `Debug` of a struct without its name",
                        );
                        return None;
                    };
                    let field = self.value(field, out)?;
                    let value = self.shown_field(value, proof, out)?;
                    let shown = self.debug_of(value, proof, span, out)?;
                    fields.push(SwiftExpression::Tuple(vec![field, shown]));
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
                let [formatter, name, values @ ..] = arguments else {
                    self.module
                        .error(span, "rydshift: a `Debug` of a tuple without its formatter");
                    return None;
                };
                let formatter = self.value(formatter, out)?;
                let name = self.value(name, out)?;
                let mut fields = Vec::new();
                for (value, proof) in values.iter().zip(&call.proofs) {
                    let value = self.shown_field(value, proof, out)?;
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
            FmtFunction::Formatter(method) => self.formatter_method(method, arguments, span, out),
            FmtFunction::Builder(builder, method) => {
                self.builder_call(builder, method, call, arguments, span, out)
            }
            // Text the template is made of alone, which `format_args!` makes of one with no
            // placeholders.
            FmtFunction::ArgumentsAsStr => {
                let template = self.one(arguments, span, out)?;
                Some(template.member("asStr").call(Vec::new()))
            }
            // Where the crate reads where text lies, text with no arguments is copied.
            FmtFunction::Format => {
                let arguments = self.one(arguments, span, out)?;
                let format = if self.module.places_viewed_text() {
                    "placedFormat"
                } else {
                    "format"
                };
                Some(
                    Runtime::RustString
                        .value()
                        .member(format)
                        .call(vec![arguments])
                        .tried(),
                )
            }
        }
    }

    /// `fmt` of a formatting trait called as a function: the witness of the impl its proof
    /// selects, handed the value and the formatter.
    pub(crate) fn formatted(
        &mut self,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(proof) = call.proofs.first() else {
            self.module.error(
                span,
                "rydshift: a call of a formatting trait without its impl",
            );
            return None;
        };
        let witness = self.witness(proof, span)?;
        let values = self.operands(arguments.iter(), out)?;
        Some(witness.member("fmt").call(values).tried())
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
        Some(self.written_held(wrapper, witness, value))
    }

    /// The runtime's `wrapper` that writes `value`, held where it was evaluated, by the
    /// implementation `witness`.
    fn written_held(
        &mut self,
        wrapper: Runtime,
        witness: &SwiftExpression,
        value: SwiftExpression,
    ) -> SwiftExpression {
        let formatter = self.fresh("formatter");
        wrapper.value().call(vec![SwiftExpression::Closure {
            params: vec![(formatter.clone(), Runtime::Formatter.ty(Vec::new()))],
            throws: Some(panics()),
            output: Runtime::FmtResult.ty(Vec::new()),
            body: vec![Statement::Return(Some(
                witness
                    .clone()
                    .member("fmt")
                    .call(vec![value, SwiftExpression::Name(formatter)])
                    .tried(),
            ))],
        }])
    }

    /// The value a field of a derived `Debug` shows, which its witness takes: the place the
    /// references to it were made of, where that is of the type the impl is for, read as it is.
    fn shown_field(
        &mut self,
        field: &'ir Expression,
        proof: &Proof,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        // The proof writes the field's value, whichever reference it is reached through.
        self.unread_in(std::slice::from_ref(field), |lowering| {
            lowering.shown_value(field, proof, out)
        })
    }

    fn shown_value(
        &mut self,
        field: &'ir Expression,
        proof: &Proof,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let shown = &proof.trait_ref.self_ty;
        let mut reached = without_copy(field.unscoped());
        loop {
            if reached.ty == *shown {
                return self.value(reached, out);
            }
            let (ExpressionKind::Borrow { place: within, .. }
            | ExpressionKind::Coerce {
                operand: within, ..
            }
            | ExpressionKind::Deref(within)
            | ExpressionKind::Temporary { value: within, .. }) = &reached.kind
            else {
                return self.value(field, out);
            };
            reached = without_copy(within.unscoped());
        }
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
        self.written_by(
            Runtime::Dyn(DynWitness::Debug),
            &witness,
            value,
            ty,
            span,
            out,
        )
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
