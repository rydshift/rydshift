//! `format_args!` under `formatting = "template"`: one template literal, made where the
//! arguments are, of templates whose every placeholder is a plain `{}` of `Display`.

use oxc_ast::ast::Expression as JsExpression;

use super::super::TsCodegen;
use super::super::runtime::fmt::FmtMethod;
use crate::codegen::traits::Codegen;
use crate::ir::call::{Call, CallItem, Proof};
use crate::ir::expression::{Expression, ExpressionKind};
use crate::ir::format::{Piece, Placeholder};
use crate::ir::std_item::fmt::{FmtFunction, FmtTrait};
use crate::ir::std_item::{StdItem, StdType};
use crate::ir::symbol::{LocalId, SpanId};
use crate::ir::types::Type;
use crate::translation::Formatting;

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
        | Type::Never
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
        | Type::Projection { .. } => false,
    }
}

/// An argument of a template: the value it writes, and the proof of its `Display`.
struct Displayed<'e> {
    value: &'e Expression,
    proof: Option<&'e Proof>,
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
    if *through != FmtTrait::Display {
        return Err(format!(
            "rydshift: `formatting = \"template\"` writes `{{}}` of `Display` alone: `{}` is written by `formatting = \"exact\"`",
            through.placeholder()
        ));
    }
    let Some(value) = arguments.first() else {
        return Err("rydshift: an argument of a template has no value".to_owned());
    };
    Ok(Displayed {
        value,
        proof: proofs.first(),
        span: element.span,
    })
}

impl<'a> TsCodegen<'_, 'a> {
    /// Whether `local` is bound to the arguments of a `format_args!` a template is made of,
    /// which are kept for the template in place of the array the runtime would format.
    pub(in crate::codegen::typescript) fn keeps_template_arguments(
        &self,
        local: LocalId,
        initializer: Option<&Expression>,
    ) -> bool {
        let Some((Made::Array(elements), ty)) = initializer
            .and_then(|initializer| Some((argument_array(initializer)?, &initializer.ty)))
        else {
            return false;
        };
        if self.decided().formatting != Formatting::Template || !arguments_array(ty) {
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
        let js = &self.js;
        let mut texts = Vec::new();
        let mut placeholders = Vec::new();
        let mut pending = String::new();
        for piece in template {
            match piece {
                Piece::Literal(text) => pending.push_str(text),
                Piece::Placeholder(placeholder) if plain(placeholder) => {
                    texts.push(std::mem::take(&mut pending));
                    placeholders.push(placeholder.argument);
                }
                Piece::Placeholder(_) => {
                    return self.rejected(
                        span,
                        "rydshift: `formatting = \"template\"` writes a plain `{}` alone: a width, a precision, a fill, an alignment, a sign, `0` or `#` is written by `formatting = \"exact\"`",
                    );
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
