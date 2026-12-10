//! `format_args!` under `formatting = "template"`: one template literal, made where the
//! arguments are. A placeholder a template cannot write is rendered by the exact formatter.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Call, CallItem, Proof};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::format::{Piece, Placeholder};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::fmt::{FmtFunction, FmtTrait};
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::fmt::FmtMethod;
use super::super::runtime::format_spec::{FormatField, FormatValue};

/// Whether `placeholder` asks for nothing but its argument's `Display`.
fn plain(placeholder: &Placeholder) -> bool {
    placeholder.fill == ' '
        && placeholder.align.is_none()
        && !placeholder.sign_plus
        && !placeholder.sign_minus
        && !placeholder.alternate
        && !placeholder.zero_pad
        && placeholder.debug_hex.is_none()
        && placeholder.width.is_none()
        && placeholder.precision.is_none()
}

/// What `format_args!` hands `Arguments::new`, under the borrows, copies, temporaries and the
/// unsizing to a slice around it.
enum Made<'e> {
    /// An array of its arguments.
    Array(&'e [Expression]),
    /// The local the array is bound to.
    Bound(LocalId),
}

fn argument_array(arguments: &Expression) -> Option<Made<'_>> {
    if let ExpressionKind::Array(elements) = &arguments.kind {
        return Some(Made::Array(elements));
    }
    if let ExpressionKind::Local(local) = &arguments.kind {
        return Some(Made::Bound(*local));
    }
    if let ExpressionKind::Scope { value, .. }
    | ExpressionKind::Temporary { value, .. }
    | ExpressionKind::Borrow { place: value, .. }
    | ExpressionKind::Deref(value)
    | ExpressionKind::Coerce { operand: value, .. }
    | ExpressionKind::Copy { operand: value, .. } = &arguments.kind
    {
        return argument_array(value);
    }
    None
}

/// Whether `ty` is an array of `Argument`s, which is what `format_args!` makes.
fn arguments_array(ty: &Type) -> bool {
    matches!(ty, Type::Array { element, .. } if matches!(element.as_ref(), Type::Std(StdType::FmtArgument, _)))
}

/// Whether a value of `ty` is written by a template as it is: an integer, a `bool`, a `char`
/// or text, which JavaScript writes as Rust's `Display` does. A shared borrow is what it
/// borrows.
fn written_as_it_is(ty: &Type) -> bool {
    match ty {
        Type::Reference {
            mutable: false,
            pointee,
        } => written_as_it_is(pointee),
        Type::Int(_) | Type::Bool | Type::Char | Type::Str => true,
        Type::Std(StdType::String, _) => true,
        Type::Reference { mutable: true, .. }
        | Type::Unit
        | Type::RawPointer { .. }
        | Type::Never
        | Type::Float(_)
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Adt(..)
        | Type::Std(_, _)
        | Type::Parameter(_)
        | Type::Projection { .. } => false,
    }
}

/// An argument of a template: the value it writes, and the proof of its `Display`.
struct Displayed<'e> {
    value: &'e Expression,
    proof: Option<&'e Proof>,
    through: FmtTrait,
    span: SpanId,
}

/// `element` as an argument of a template, or why a template cannot write it.
fn displayed_argument(element: &Expression) -> Result<Displayed<'_>, String> {
    let ExpressionKind::Call {
        call:
            Call {
                item: CallItem::Std(StdItem::Fmt(FmtFunction::ArgumentNew(through))),
                proofs,
                ..
            },
        arguments,
    } = &element.kind
    else {
        return Err(
            "rydshift: an argument of a template is not one `format_args!` makes".to_owned(),
        );
    };
    let Some(value) = arguments.first() else {
        return Err("rydshift: an argument of a template has no value".to_owned());
    };
    Ok(Displayed {
        value,
        proof: proofs.first(),
        through: *through,
        span: element.span,
    })
}

impl<'a> TsCodegen<'_, 'a> {
    /// Whether `local` is bound to the arguments of a `format_args!` a template is made of,
    /// which are kept for the template in place of the array the runtime would format.
    pub(crate) fn keeps_template_arguments(
        &self,
        local: LocalId,
        initializer: Option<&Expression>,
    ) -> bool {
        let Some((Made::Array(elements), ty)) = initializer
            .and_then(|initializer| Some((argument_array(initializer)?, &initializer.ty)))
        else {
            return false;
        };
        if !self.templates() || !arguments_array(ty) {
            return false;
        }
        self.template_arguments
            .borrow_mut()
            .insert(local, elements.to_vec());
        true
    }

    /// `template` with `arguments`, written as one template literal in the runtime's arguments
    /// of a text already made.
    pub(super) fn template_arguments(
        &self,
        template: &[Piece],
        arguments: &Expression,
        span: SpanId,
    ) -> JsExpression<'a> {
        if self.needs_exact_placeholder(template, arguments) {
            return self.mixed_template_arguments(template, arguments, span);
        }
        let js = &self.js;
        let mut texts = Vec::new();
        let mut placeholders = Vec::new();
        let mut pending = String::new();
        for piece in template {
            match piece {
                Piece::Literal(text) => pending.push_str(text),
                Piece::Placeholder(placeholder) => {
                    texts.push(std::mem::take(&mut pending));
                    placeholders.push(placeholder.argument);
                }
            }
        }
        texts.push(pending);
        let elements = match argument_array(arguments) {
            Some(Made::Array(elements)) => Some(elements.to_vec()),
            Some(Made::Bound(local)) => self.template_arguments.borrow_mut().remove(&local),
            None => None,
        };
        let Some(elements) = elements else {
            return self.rejected(
                span,
                "rydshift: the arguments of a template are not the array `format_args!` makes",
            );
        };
        let mut displayed = Vec::with_capacity(elements.len());
        for element in &elements {
            match displayed_argument(element) {
                Ok(argument) => displayed.push(argument),
                Err(failure) => return self.rejected(element.span, failure),
            }
        }
        // Each value is read once, in order, as Rust makes the arguments, and written where its
        // placeholder is, by its `Display` once a placeholder, as Rust's formatting writes it.
        let in_order = placeholders.len() == displayed.len()
            && placeholders
                .iter()
                .enumerate()
                .all(|(position, argument)| position == *argument);
        let values = if in_order {
            displayed
                .iter()
                .map(|argument| {
                    let value = self.compile_expr(argument.value);
                    self.written(argument, value)
                })
                .collect()
        } else {
            let kept: Vec<String> = displayed
                .iter()
                .map(|argument| {
                    let name = self.temp("argument");
                    let value = self.compile_expr(argument.value);
                    self.push(js.let_decl(&name, None, Some(value), true));
                    name
                })
                .collect();
            let mut values = Vec::with_capacity(placeholders.len());
            for argument in &placeholders {
                let (Some(name), Some(displayed)) = (kept.get(*argument), displayed.get(*argument))
                else {
                    return self.rejected(
                        span,
                        "rydshift: a placeholder of a template names no argument",
                    );
                };
                values.push(self.written(displayed, js.ident(name)));
            }
            values
        };
        self.fmt_call(FmtMethod::Text, vec![js.template(&texts, values)])
    }

    /// Whether any placeholder needs the exact formatter.
    fn needs_exact_placeholder(&self, template: &[Piece], arguments: &Expression) -> bool {
        let elements = match argument_array(arguments) {
            Some(Made::Array(elements)) => Some(elements.to_vec()),
            Some(Made::Bound(local)) => self.template_arguments.borrow().get(&local).cloned(),
            None => None,
        };
        template.iter().any(|piece| match piece {
            Piece::Literal(_) => false,
            Piece::Placeholder(placeholder) if !plain(placeholder) => true,
            Piece::Placeholder(placeholder) => elements
                .as_ref()
                .and_then(|values| values.get(placeholder.argument))
                .and_then(|value| displayed_argument(value).ok())
                .is_none_or(|argument| argument.through != FmtTrait::Display),
        })
    }

    /// A template whose unsupported placeholders are individually rendered exactly.
    fn mixed_template_arguments(
        &self,
        template: &[Piece],
        arguments: &Expression,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let elements = match argument_array(arguments) {
            Some(Made::Array(elements)) => Some(elements.to_vec()),
            Some(Made::Bound(local)) => self.template_arguments.borrow_mut().remove(&local),
            None => None,
        };
        let Some(elements) = elements else {
            return self.rejected(
                span,
                "rydshift: the arguments of a template are not the array `format_args!` makes",
            );
        };

        let mut displayed = Vec::with_capacity(elements.len());
        let mut exact_names = Vec::with_capacity(elements.len());
        for element in &elements {
            let exact = match displayed_argument(element) {
                Ok(argument) => {
                    let value_name = self.temp("value");
                    let value = self.compile_expr(argument.value);
                    self.push(js.let_decl(&value_name, None, Some(value), true));
                    let formatter = argument
                        .proof
                        .and_then(|proof| self.fmt_formatter(proof, argument.span));
                    let Some(formatter) = formatter else {
                        return js.undefined();
                    };
                    let exact =
                        self.fmt_call(FmtMethod::Arg, vec![js.ident(&value_name), formatter]);
                    displayed.push(Some((value_name, argument)));
                    exact
                }
                Err(_) => {
                    displayed.push(None);
                    self.compile_expr(element)
                }
            };
            let exact_name = self.temp("formatArgument");
            self.push(js.let_decl(&exact_name, None, Some(exact), true));
            exact_names.push(exact_name);
        }
        let arguments_name = self.temp("formatArguments");
        self.push(js.let_decl(
            &arguments_name,
            None,
            Some(js.array(exact_names.iter().map(|name| js.ident(name)))),
            true,
        ));

        let mut texts = Vec::new();
        let mut values = Vec::new();
        let mut pending = String::new();
        for piece in template {
            match piece {
                Piece::Literal(text) => pending.push_str(text),
                Piece::Placeholder(placeholder) => {
                    texts.push(std::mem::take(&mut pending));
                    let direct = displayed.get(placeholder.argument).and_then(Option::as_ref);
                    if plain(placeholder)
                        && direct.is_some_and(|(_, argument)| argument.through == FmtTrait::Display)
                    {
                        let Some((name, argument)) = direct else {
                            return self.rejected(
                                span,
                                "rydshift: a placeholder of a template names no argument",
                            );
                        };
                        values.push(self.written(argument, js.ident(name)));
                    } else {
                        let composed = self.fmt_call(
                            FmtMethod::Compose,
                            vec![
                                js.array(vec![js.string(""), js.string("")]),
                                js.ident(&arguments_name),
                                js.array(vec![self.placeholder_spec(placeholder)]),
                            ],
                        );
                        values.push(js.call(self.runtime(RuntimeValue::Format), [composed]));
                    }
                }
            }
        }
        texts.push(pending);
        self.fmt_call(FmtMethod::Text, vec![js.template(&texts, values)])
    }

    /// A placeholder in the exact formatter's runtime schema.
    fn placeholder_spec(&self, placeholder: &Placeholder) -> JsExpression<'a> {
        let js = &self.js;
        let count = |count| match count {
            None => js.null(),
            Some(rydshift_ir::format::Count::Literal(value)) => js.number(f64::from(value)),
            Some(rydshift_ir::format::Count::Argument(index)) => js.object(vec![(
                FormatField::Arg.as_str().to_string(),
                js.number(f64::from(index)),
            )]),
        };
        let align = placeholder.align.map_or_else(
            || js.null(),
            |align| {
                js.string(match align {
                    rydshift_ir::format::Align::Left => FormatValue::Left.as_str(),
                    rydshift_ir::format::Align::Right => FormatValue::Right.as_str(),
                    rydshift_ir::format::Align::Center => FormatValue::Center.as_str(),
                })
            },
        );
        let sign = if placeholder.sign_plus {
            js.string(FormatValue::Plus.as_str())
        } else if placeholder.sign_minus {
            js.string(FormatValue::Minus.as_str())
        } else {
            js.null()
        };
        let debug_hex = placeholder.debug_hex.map_or_else(
            || js.null(),
            |hex| {
                js.string(match hex {
                    rydshift_ir::format::DebugHex::Lower => FormatValue::Lower.as_str(),
                    rydshift_ir::format::DebugHex::Upper => FormatValue::Upper.as_str(),
                })
            },
        );
        js.object(vec![
            (
                FormatField::Arg.as_str().to_string(),
                js.number(super::super::index_number(placeholder.argument)),
            ),
            (
                FormatField::Fill.as_str().to_string(),
                js.string(&placeholder.fill.to_string()),
            ),
            (FormatField::Align.as_str().to_string(), align),
            (FormatField::Sign.as_str().to_string(), sign),
            (
                FormatField::Alternate.as_str().to_string(),
                js.bool(placeholder.alternate),
            ),
            (
                FormatField::ZeroPad.as_str().to_string(),
                js.bool(placeholder.zero_pad),
            ),
            (
                FormatField::Width.as_str().to_string(),
                count(placeholder.width),
            ),
            (
                FormatField::Precision.as_str().to_string(),
                count(placeholder.precision),
            ),
            (FormatField::DebugHex.as_str().to_string(), debug_hex),
        ])
    }

    /// The text of `value`, an argument of a template: as it is, or written by its `Display`.
    fn written(&self, argument: &Displayed<'_>, value: JsExpression<'a>) -> JsExpression<'a> {
        if written_as_it_is(&argument.value.ty) {
            return value;
        }
        // A formatter that cannot be made is reported where it is made.
        let Some(formatter) = argument
            .proof
            .and_then(|proof| self.fmt_formatter(proof, argument.span))
        else {
            return self.js.undefined();
        };
        self.fmt_call(FmtMethod::Shown, vec![value, formatter])
    }
}
