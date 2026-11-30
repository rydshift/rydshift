//! Expressions as Swift writes them.

use super::super::{Argument, Cast, Expression, Statement, Type};
use super::Printer;
use super::text::{argument_label, identifier, literal_text, throws_text, type_text};

/// Where an expression is written: alone, or as part of a larger one that would bind it
/// otherwise than its tree says without parentheses.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Position {
    Alone,
    Operand,
}

fn parenthesized(text: String, position: Position) -> String {
    match position {
        Position::Alone => text,
        Position::Operand => format!("({text})"),
    }
}

impl Printer {
    pub(super) fn expression(&self, expression: &Expression, position: Position) -> String {
        match expression {
            Expression::Name(name) => identifier(name),
            Expression::Member(base, member) => {
                format!(
                    "{}.{}",
                    self.expression(base, Position::Operand),
                    identifier(member)
                )
            }
            Expression::Call { callee, arguments } => {
                let arguments: Vec<String> = arguments
                    .iter()
                    .map(|argument| self.argument(argument))
                    .collect();
                format!(
                    "{}({})",
                    self.expression(callee, Position::Operand),
                    arguments.join(", ")
                )
            }
            Expression::Try { value, .. } => parenthesized(
                format!("try {}", self.expression(value, Position::Alone)),
                position,
            ),
            Expression::Await(value) => parenthesized(
                format!("await {}", self.expression(value, Position::Alone)),
                position,
            ),
            Expression::Literal(literal) => literal_text(literal),
            Expression::Binary { operator, lhs, rhs } => parenthesized(
                format!(
                    "{} {operator} {}",
                    self.expression(lhs, Position::Operand),
                    self.expression(rhs, Position::Operand)
                ),
                position,
            ),
            Expression::Prefix { operator, operand } => parenthesized(
                format!("{operator}{}", self.expression(operand, Position::Operand)),
                position,
            ),
            Expression::Tuple(parts) => {
                let parts: Vec<String> = parts
                    .iter()
                    .map(|part| self.expression(part, Position::Alone))
                    .collect();
                format!("({})", parts.join(", "))
            }
            Expression::Array(elements) => {
                let elements: Vec<String> = elements
                    .iter()
                    .map(|element| self.expression(element, Position::Alone))
                    .collect();
                format!("[{}]", elements.join(", "))
            }
            Expression::TypeName(ty) => type_text(&ty.inferred()),
            Expression::Implicit(member) => format!(".{}", identifier(member)),
            Expression::SelfValue => "self".to_owned(),
            Expression::SuperInit => "super.init()".to_owned(),
            Expression::Whole(base) => format!("{}[...]", self.expression(base, Position::Operand)),
            Expression::Subscript { base, index } => format!(
                "{}[{}]",
                self.expression(base, Position::Operand),
                self.expression(index, Position::Alone)
            ),
            Expression::Indexed { base, arguments } => {
                let arguments: Vec<String> = arguments
                    .iter()
                    .map(|argument| self.argument(argument))
                    .collect();
                format!(
                    "{}[{}]",
                    self.expression(base, Position::Operand),
                    arguments.join(", ")
                )
            }
            Expression::FunctionValue { value, .. } | Expression::Contextual(value) => {
                self.expression(value, position)
            }
            Expression::Cast { value, ty, cast } => {
                let operator = match cast {
                    Cast::Up => "as",
                    Cast::Down => "as?",
                };
                format!(
                    "({} {operator} {})",
                    self.expression(value, Position::Operand),
                    type_text(ty)
                )
            }
            // A function's or an existential's type is parenthesized before `.self`, which would
            // otherwise bind to the function's result or the protocol.
            Expression::Metatype(ty @ (Type::Function { .. } | Type::Existential(_))) => {
                format!("({}).self", type_text(ty))
            }
            Expression::Metatype(ty) => format!("{}.self", type_text(&ty.inferred())),
            Expression::Forced(value) => format!("{}!", self.expression(value, Position::Operand)),
            Expression::InOut(place) => format!("&{}", self.expression(place, Position::Operand)),
            Expression::Typed { literal, ty } => {
                format!("({} as {})", literal_text(literal), type_text(ty))
            }
            Expression::Closure {
                params,
                throws,
                output,
                body,
            } => {
                // A function a closure is handed may be stored, as a `MutRef`'s setter stores it.
                let params: Vec<String> = params
                    .iter()
                    .map(|(name, ty)| {
                        if ty.holds_opaque() {
                            return identifier(name);
                        }
                        let escaping = if matches!(ty, Type::Function { .. }) {
                            "@escaping "
                        } else {
                            ""
                        };
                        format!("{}: {escaping}{}", identifier(name), type_text(ty))
                    })
                    .collect();
                self.closure(
                    &format!("({}){}", params.join(", "), throws_text(throws.as_ref())),
                    output,
                    body,
                )
            }
            Expression::Asynchronous {
                throws,
                output,
                body,
            } => self.closure(
                &format!("() async{}", throws_text(throws.as_ref())),
                output,
                body,
            ),
        }
    }

    /// A closure of `signature`, its parameters and effects, that gives `output` and runs `body`.
    fn closure(&self, signature: &str, output: &Type, body: &[Statement]) -> String {
        let mut nested = Printer {
            output: String::new(),
            depth: self.depth.saturating_add(1),
            main_actor: self.main_actor,
        };
        for statement in body {
            nested.statement(statement);
        }
        let mut closing = String::new();
        for _ in 0..self.depth {
            closing.push_str("    ");
        }
        // A closure cannot give an opaque type by name: Swift infers what it gives.
        let given = if output.holds_opaque() {
            String::new()
        } else {
            format!(" -> {}", type_text(output))
        };
        format!("{{ {signature}{given} in\n{}{closing}}}", nested.output)
    }

    fn argument(&self, argument: &Argument) -> String {
        let value = self.expression(&argument.value, Position::Alone);
        match &argument.label {
            Some(label) => format!("{}: {value}", argument_label(label)),
            None => value,
        }
    }
}
