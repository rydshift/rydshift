//! Swift statements, each printed as the lines of the block it is in.

use super::super::{Catch, Expression, Statement, Type};
use super::Printer;
use super::expressions::Position;
use super::text::{write_identifier, write_label, write_literal, write_type};

impl Printer {
    pub(super) fn block(&mut self, statements: &[Statement]) {
        self.indented(|printer| {
            for statement in statements {
                printer.statement(statement);
            }
        });
    }

    pub(super) fn statement(&mut self, statement: &Statement) {
        match statement {
            Statement::Let { name, ty, value } => {
                self.binding("let", name, ty.as_ref(), value.as_ref())
            }
            Statement::Var { name, ty, value } => {
                self.binding("var", name, ty.as_ref(), value.as_ref())
            }
            Statement::Expression(expression) => {
                self.indent();
                self.write_expression(expression, Position::Alone);
                self.output.push('\n');
            }
            Statement::Assign { target, value } => {
                self.indent();
                self.write_expression(target, Position::Operand);
                self.output.push_str(" = ");
                self.write_expression(value, Position::Alone);
                self.output.push('\n');
            }
            Statement::Return(value) => match value {
                Some(value) => {
                    self.indent();
                    self.output.push_str("return ");
                    self.write_expression(value, Position::Alone);
                    self.output.push('\n');
                }
                None => self.line("return"),
            },
            Statement::If {
                condition,
                then,
                otherwise,
            } => {
                self.indent();
                self.output.push_str("if ");
                self.write_expression(condition, Position::Alone);
                self.output.push_str(" {\n");
                self.block(then);
                match otherwise {
                    Some(otherwise) => {
                        self.line("} else {");
                        self.block(otherwise);
                        self.line("}");
                    }
                    None => self.line("}"),
                }
            }
            Statement::Switch {
                value,
                cases,
                default,
            } => {
                self.indent();
                self.output.push_str("switch ");
                self.write_expression(value, Position::Alone);
                self.output.push_str(" {\n");
                self.indented(|printer| {
                    for (literal, body) in cases {
                        printer.indent();
                        printer.output.push_str("case ");
                        write_literal(&mut printer.output, literal);
                        printer.output.push_str(":\n");
                        printer.block(body);
                    }
                    printer.line("default:");
                    printer.block(default);
                });
                self.line("}");
            }
            Statement::IfAvailable {
                platform,
                version,
                then,
                otherwise,
            } => {
                self.indent();
                self.output.push_str("if #available(");
                self.output.push_str(platform);
                self.output.push(' ');
                self.output.push_str(version);
                self.output.push_str(", *) {\n");
                self.block(then);
                self.line("} else {");
                self.block(otherwise);
                self.line("}");
            }
            Statement::Loop { label, body } => {
                self.indent();
                write_label(&mut self.output, label.as_deref());
                self.output.push_str("while true {\n");
                self.block(body);
                self.line("}");
            }
            Statement::ForIn {
                label,
                name,
                ty,
                sequence,
                body,
            } => {
                self.indent();
                write_label(&mut self.output, label.as_deref());
                self.output.push_str("for ");
                if name == "_" {
                    self.output.push('_');
                } else {
                    write_identifier(&mut self.output, name);
                    self.output.push_str(": ");
                    write_type(&mut self.output, ty);
                }
                self.output.push_str(" in ");
                self.write_expression(sequence, Position::Alone);
                self.output.push_str(" {\n");
                self.block(body);
                self.line("}");
            }
            Statement::WhileLet {
                label,
                name,
                ty,
                value,
                body,
            } => {
                self.indent();
                write_label(&mut self.output, label.as_deref());
                self.output.push_str("while let ");
                write_identifier(&mut self.output, name);
                self.output.push_str(": ");
                write_type(&mut self.output, ty);
                self.output.push_str(" = ");
                self.write_expression(value, Position::Alone);
                self.output.push_str(" {\n");
                self.block(body);
                self.line("}");
            }
            Statement::Throw(value) => {
                self.indent();
                self.output.push_str("throw ");
                self.write_expression(value, Position::Alone);
                self.output.push('\n');
            }
            Statement::Break(label) => match label {
                Some(label) => {
                    self.indent();
                    self.output.push_str("break ");
                    self.output.push_str(label);
                    self.output.push('\n');
                }
                None => self.line("break"),
            },
            Statement::Continue(label) => match label {
                Some(label) => {
                    self.indent();
                    self.output.push_str("continue ");
                    self.output.push_str(label);
                    self.output.push('\n');
                }
                None => self.line("continue"),
            },
            Statement::IfCase {
                case,
                bindings,
                value,
                then,
            } => {
                self.indent();
                self.output.push_str("if case .");
                write_identifier(&mut self.output, case);
                if !bindings.is_empty() {
                    self.output.push('(');
                    for (index, binding) in bindings.iter().enumerate() {
                        if index > 0 {
                            self.output.push_str(", ");
                        }
                        match binding {
                            Some(name) => {
                                self.output.push_str("let ");
                                write_identifier(&mut self.output, name);
                            }
                            None => self.output.push('_'),
                        }
                    }
                    self.output.push(')');
                }
                self.output.push_str(" = ");
                self.write_expression(value, Position::Alone);
                self.output.push_str(" {\n");
                self.block(then);
                self.line("}");
            }
            // A local function runs where what declares it does, which Swift infers of a closure
            // and not of a function.
            Statement::Local(function) => self.function_of(function, self.isolated()),
            // The lowering of an async body splits it at each suspension, so none is left.
            Statement::Suspend { .. } => {
                self.line(
                    "Swift.fatalError(\"an async body that was not split where it suspends\")",
                );
            }
            Statement::Do { label, body, catch } => {
                self.indent();
                write_label(&mut self.output, label.as_deref());
                self.output.push_str("do");
                if let Some(catch) = catch {
                    self.output.push_str(" throws(");
                    write_type(&mut self.output, &catch.thrown);
                    self.output.push(')');
                }
                self.output.push_str(" {\n");
                self.block(body);
                match catch {
                    Some(Catch { name, body, .. }) => {
                        self.indent();
                        self.output.push_str("} catch let ");
                        write_identifier(&mut self.output, name);
                        self.output.push_str(" {\n");
                        self.block(body);
                        self.line("}");
                    }
                    None => self.line("}"),
                }
            }
            Statement::Defer(body) => {
                self.line("defer {");
                self.block(body);
                self.line("}");
            }
        }
    }

    pub(super) fn binding(
        &mut self,
        keyword: &str,
        name: &str,
        ty: Option<&Type>,
        value: Option<&Expression>,
    ) {
        self.indent();
        self.output.push_str(keyword);
        self.output.push(' ');
        write_identifier(&mut self.output, name);
        // An opaque type is the one its value's maker gives, which Swift infers: an annotation
        // would be an opaque type of its own.
        let inferred = value.is_some() && ty.is_some_and(Type::holds_opaque);
        if let Some(ty) = ty
            && !inferred
        {
            self.output.push_str(": ");
            write_type(&mut self.output, ty);
        }
        if let Some(value) = value {
            self.output.push_str(" = ");
            self.write_expression(value, Position::Alone);
        }
        self.output.push('\n');
    }
}
