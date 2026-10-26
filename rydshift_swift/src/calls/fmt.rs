//! `std::fmt`: templates, their arguments, and printing.

use rydshift_ir::call::{Call, Proof, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::format::{Align, Count, DebugHex, Placeholder};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::fmt::{FmtFunction, FmtTrait, FormatterMethod, Written};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use crate::body::Lowering;
use crate::runtime::{MODULE, Runtime, panic_type};
use crate::swift::{
    Argument, Expression as SwiftExpression, Literal, Statement, Type as SwiftType,
};
use crate::types;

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

/// The runtime's `name` of the integer type `int`: `Integer<Swift.Int32>.Display`.
fn integer_witness(int: IntType, name: &str) -> SwiftExpression {
    SwiftExpression::TypeName(SwiftType::Named {
        path: vec![MODULE.to_owned(), Runtime::Integer.as_str().to_owned()],
        arguments: vec![types::integer(int)],
    })
    .member(name)
}

/// The name a formatting trait's implementation has in the runtime.
const fn trait_name(trait_id: FmtTrait) -> &'static str {
    match trait_id {
        FmtTrait::Display => "Display",
        FmtTrait::Debug => "Debug",
        FmtTrait::Octal => "Octal",
        FmtTrait::LowerHex => "LowerHex",
        FmtTrait::UpperHex => "UpperHex",
        FmtTrait::Binary => "Binary",
        FmtTrait::LowerExp => "LowerExp",
        FmtTrait::UpperExp => "UpperExp",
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
            FmtFunction::ArgumentNew(trait_id) => {
                let witness = match call.proofs.first() {
                    Some(proof) => self.fmt_witness(trait_id, proof, span)?,
                    None => {
                        self.module
                            .error(span, "rydshift: a formatting argument without its impl");
                        return None;
                    }
                };
                let value = self.one(arguments, span, out)?;
                Some(self.fmt_argument(&witness, value, out))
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
                if !matches!(
                    receiver.ty.peel_references(),
                    Type::Std(StdType::Formatter, _)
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
                Some(formatter.member(method).call(vec![value]).tried())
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
            FmtFunction::ArgumentsAsStr
            | FmtFunction::Format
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

    /// The runtime's `Argument` that writes `value` by the implementation `witness`.
    pub(crate) fn fmt_argument(
        &mut self,
        witness: &SwiftExpression,
        value: SwiftExpression,
        out: &mut Vec<Statement>,
    ) -> SwiftExpression {
        self.written_by(Runtime::Argument, witness, value, out)
    }

    /// The runtime's `wrapper` that writes `value` by the implementation `witness`: an
    /// `Argument`, or a `DynDebug`. The value is held where it is evaluated, which the wrapper
    /// then writes when it is formatted.
    pub(crate) fn written_by(
        &mut self,
        wrapper: Runtime,
        witness: &SwiftExpression,
        value: SwiftExpression,
        out: &mut Vec<Statement>,
    ) -> SwiftExpression {
        let value = self.spill(value, out);
        let formatter = self.fresh("formatter");
        wrapper.value().call(vec![SwiftExpression::Closure {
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
        }])
    }

    /// `value` as a `&dyn Debug`, which writes it by the impl `proof` selects.
    fn debug_of(
        &mut self,
        value: SwiftExpression,
        proof: &Proof,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let witness = self.fmt_witness(FmtTrait::Debug, proof, span)?;
        Some(self.written_by(Runtime::DynDebug, &witness, value, out))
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

    /// The implementation of `trait_id` that `proof` selects, as a namespace whose `fmt`
    /// formats a value of its type.
    pub(crate) fn fmt_witness(
        &mut self,
        trait_id: FmtTrait,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        match &proof.source {
            ProofSource::Standard => self.standard_fmt(trait_id, &proof.trait_ref.self_ty, span),
            ProofSource::Local(implementation) => self.local_witness(*implementation, span),
            ProofSource::Builtin
            | ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. }
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_) => self.module.unsupported(
                Some(span),
                "a formatting impl other than the standard library's",
            ),
        }
    }

    /// The standard library's implementation of `trait_id` for `ty`.
    fn standard_fmt(
        &mut self,
        trait_id: FmtTrait,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let name = trait_name(trait_id);
        let runtime = |runtime: Runtime| runtime.value().member(name);
        match (ty, trait_id) {
            (Type::Reference { pointee, .. }, _) => self.standard_fmt(trait_id, pointee, span),
            (
                Type::Int(int),
                FmtTrait::Display
                | FmtTrait::Debug
                | FmtTrait::Octal
                | FmtTrait::LowerHex
                | FmtTrait::UpperHex
                | FmtTrait::Binary,
            ) => Some(integer_witness(*int, name)),
            (Type::Bool, FmtTrait::Display | FmtTrait::Debug) => Some(runtime(Runtime::Boolean)),
            (Type::Char, FmtTrait::Display | FmtTrait::Debug) => Some(runtime(Runtime::Char)),
            (Type::Str, FmtTrait::Display | FmtTrait::Debug) => Some(runtime(Runtime::Str)),
            (Type::Unit, FmtTrait::Debug) => Some(runtime(Runtime::Unit)),
            (
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Parameter(_)
                | Type::Projection { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Adt(..)
                | Type::Std(..)
                | Type::Host(_),
                FmtTrait::Display
                | FmtTrait::Debug
                | FmtTrait::Octal
                | FmtTrait::LowerHex
                | FmtTrait::UpperHex
                | FmtTrait::Binary
                | FmtTrait::LowerExp
                | FmtTrait::UpperExp,
            ) => self.module.unsupported(
                Some(span),
                "this formatting of this type of the standard library",
            ),
        }
    }
}
