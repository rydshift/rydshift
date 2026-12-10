//! Expressions as Swift writes them.

use super::super::{Argument, Cast, Expression, Statement, Throws, Type};
use super::Printer;
use super::text::{
    write_argument_label, write_identifier, write_literal, write_throws, write_type,
};

/// Where an expression is written: alone, or as part of a larger one that would bind it
/// otherwise than its tree says without parentheses.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Position {
    Alone,
    Operand,
}

impl Printer {
    pub(super) fn write_expression(&mut self, expression: &Expression, position: Position) {
        match expression {
            Expression::Name(name) => write_identifier(&mut self.output, name),
            Expression::Member(base, member) => {
                self.write_expression(base, Position::Operand);
                self.output.push('.');
                write_identifier(&mut self.output, member);
            }
            Expression::Call { callee, arguments } => {
                self.write_expression(callee, Position::Operand);
                self.output.push('(');
                self.write_arguments(arguments);
                self.output.push(')');
            }
            Expression::Try { value, .. } => {
                if position == Position::Operand {
                    self.output.push('(');
                }
                self.output.push_str("try ");
                self.write_expression(value, Position::Alone);
                if position == Position::Operand {
                    self.output.push(')');
                }
            }
            Expression::Await(value) => {
                if position == Position::Operand {
                    self.output.push('(');
                }
                self.output.push_str("await ");
                self.write_expression(value, Position::Alone);
                if position == Position::Operand {
                    self.output.push(')');
                }
            }
            Expression::Literal(literal) => write_literal(&mut self.output, literal),
            Expression::Binary { operator, lhs, rhs } => {
                if position == Position::Operand {
                    self.output.push('(');
                }
                self.write_expression(lhs, Position::Operand);
                self.output.push(' ');
                self.output.push_str(operator);
                self.output.push(' ');
                self.write_expression(rhs, Position::Operand);
                if position == Position::Operand {
                    self.output.push(')');
                }
            }
            Expression::Prefix { operator, operand } => {
                if position == Position::Operand {
                    self.output.push('(');
                }
                self.output.push_str(operator);
                self.write_expression(operand, Position::Operand);
                if position == Position::Operand {
                    self.output.push(')');
                }
            }
            Expression::Tuple(parts) => {
                self.output.push('(');
                for (index, part) in parts.iter().enumerate() {
                    if index > 0 {
                        self.output.push_str(", ");
                    }
                    self.write_expression(part, Position::Alone);
                }
                self.output.push(')');
            }
            Expression::Array(elements) => {
                self.output.push('[');
                for (index, element) in elements.iter().enumerate() {
                    if index > 0 {
                        self.output.push_str(", ");
                    }
                    self.write_expression(element, Position::Alone);
                }
                self.output.push(']');
            }
            Expression::TypeName(ty) => write_type(&mut self.output, &ty.inferred()),
            Expression::Implicit(member) => {
                self.output.push('.');
                write_identifier(&mut self.output, member);
            }
            Expression::SelfValue => self.output.push_str("self"),
            Expression::SuperInit => self.output.push_str("super.init()"),
            Expression::Whole(base) => {
                self.write_expression(base, Position::Operand);
                self.output.push_str("[...]");
            }
            Expression::Subscript { base, index } => {
                self.write_expression(base, Position::Operand);
                self.output.push('[');
                self.write_expression(index, Position::Alone);
                self.output.push(']');
            }
            Expression::Indexed { base, arguments } => {
                self.write_expression(base, Position::Operand);
                self.output.push('[');
                self.write_arguments(arguments);
                self.output.push(']');
            }
            Expression::FunctionValue { value, .. } | Expression::Contextual(value) => {
                self.write_expression(value, position);
            }
            Expression::Cast { value, ty, cast } => {
                let operator = match cast {
                    Cast::Up => " as ",
                    Cast::Down => " as? ",
                };
                self.output.push('(');
                self.write_expression(value, Position::Operand);
                self.output.push_str(operator);
                write_type(&mut self.output, ty);
                self.output.push(')');
            }
            // A function's or an existential's type is parenthesized before `.self`, which would
            // otherwise bind to the function's result or the protocol.
            Expression::Metatype(ty @ (Type::Function { .. } | Type::Existential(_))) => {
                self.output.push('(');
                write_type(&mut self.output, ty);
                self.output.push_str(").self");
            }
            Expression::Metatype(ty) => {
                write_type(&mut self.output, &ty.inferred());
                self.output.push_str(".self");
            }
            Expression::Forced(value) => {
                self.write_expression(value, Position::Operand);
                self.output.push('!');
            }
            Expression::InOut(place) => {
                self.output.push('&');
                self.write_expression(place, Position::Operand);
            }
            Expression::Typed { literal, ty } => {
                self.output.push('(');
                write_literal(&mut self.output, literal);
                self.output.push_str(" as ");
                write_type(&mut self.output, ty);
                self.output.push(')');
            }
            Expression::Closure {
                params,
                throws,
                output,
                body,
            } => {
                self.output.push_str("{ (");
                // A function a closure is handed may be stored, as a `MutRef`'s setter stores it.
                for (index, (name, ty)) in params.iter().enumerate() {
                    if index > 0 {
                        self.output.push_str(", ");
                    }
                    write_identifier(&mut self.output, name);
                    if !ty.holds_opaque() {
                        self.output.push_str(": ");
                        if matches!(ty, Type::Function { .. }) {
                            self.output.push_str("@escaping ");
                        }
                        write_type(&mut self.output, ty);
                    }
                }
                self.output.push(')');
                self.write_closure_tail(throws.as_ref(), output, body);
            }
            Expression::Asynchronous {
                throws,
                output,
                body,
            } => {
                self.output.push_str("{ () async");
                self.write_closure_tail(throws.as_ref(), output, body);
            }
        }
    }

    /// Finishes a closure header and writes its body directly into `self.output`.
    fn write_closure_tail(&mut self, throws: Option<&Throws>, output: &Type, body: &[Statement]) {
        write_throws(&mut self.output, throws);
        // A closure cannot give an opaque type by name: Swift infers what it gives.
        if !output.holds_opaque() {
            self.output.push_str(" -> ");
            write_type(&mut self.output, output);
        }
        self.output.push_str(" in\n");
        self.indented(|printer| {
            for statement in body {
                printer.statement(statement);
            }
        });
        self.indent();
        self.output.push('}');
    }

    fn write_arguments(&mut self, arguments: &[Argument]) {
        for (index, argument) in arguments.iter().enumerate() {
            if index > 0 {
                self.output.push_str(", ");
            }
            if let Some(label) = &argument.label {
                write_argument_label(&mut self.output, label);
                self.output.push_str(": ");
            }
            self.write_expression(&argument.value, Position::Alone);
        }
    }
}
