//! Swift statements, each printed as the lines of the block it is in.

use super::super::{Catch, Expression, Statement, Type};
use super::Printer;
use super::expressions::Position;
use super::text::{identifier, label_text, type_text};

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
                let text = self.expression(expression, Position::Alone);
                self.line(&text);
            }
            Statement::Assign { target, value } => {
                let text = format!(
                    "{} = {}",
                    self.expression(target, Position::Operand),
                    self.expression(value, Position::Alone)
                );
                self.line(&text);
            }
            Statement::Return(value) => match value {
                Some(value) => {
                    let text = format!("return {}", self.expression(value, Position::Alone));
                    self.line(&text);
                }
                None => self.line("return"),
            },
            Statement::If {
                condition,
                then,
                otherwise,
            } => {
                let text = format!("if {} {{", self.expression(condition, Position::Alone));
                self.line(&text);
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
                self.line(&format!(
                    "switch {} {{",
                    self.expression(value, Position::Alone)
                ));
                self.indented(|printer| {
                    for (literal, body) in cases {
                        let value = printer
                            .expression(&Expression::Literal(literal.clone()), Position::Alone);
                        printer.line(&format!("case {value}:"));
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
                self.line(&format!("if #available({platform} {version}, *) {{"));
                self.block(then);
                self.line("} else {");
                self.block(otherwise);
                self.line("}");
            }
            Statement::Loop { label, body } => {
                self.line(&format!("{}while true {{", label_text(label.as_deref())));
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
                self.line(&format!(
                    "{}for {}: {} in {} {{",
                    label_text(label.as_deref()),
                    identifier(name),
                    type_text(ty),
                    self.expression(sequence, Position::Alone)
                ));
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
                self.line(&format!(
                    "{}while let {}: {} = {} {{",
                    label_text(label.as_deref()),
                    identifier(name),
                    type_text(ty),
                    self.expression(value, Position::Alone)
                ));
                self.block(body);
                self.line("}");
            }
            Statement::Throw(value) => {
                let text = format!("throw {}", self.expression(value, Position::Alone));
                self.line(&text);
            }
            Statement::Break(label) => match label {
                Some(label) => self.line(&format!("break {label}")),
                None => self.line("break"),
            },
            Statement::Continue(label) => match label {
                Some(label) => self.line(&format!("continue {label}")),
                None => self.line("continue"),
            },
            Statement::IfCase {
                case,
                bindings,
                value,
                then,
            } => {
                let pattern = if bindings.is_empty() {
                    format!(".{}", identifier(case))
                } else {
                    let bindings: Vec<String> = bindings
                        .iter()
                        .map(|binding| match binding {
                            Some(name) => format!("let {}", identifier(name)),
                            None => "_".to_owned(),
                        })
                        .collect();
                    format!(".{}({})", identifier(case), bindings.join(", "))
                };
                let text = format!(
                    "if case {pattern} = {} {{",
                    self.expression(value, Position::Alone)
                );
                self.line(&text);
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
                let thrown = catch.as_ref().map_or_else(String::new, |catch| {
                    format!(" throws({})", type_text(&catch.thrown))
                });
                self.line(&format!("{}do{thrown} {{", label_text(label.as_deref())));
                self.block(body);
                match catch {
                    Some(Catch { name, body, .. }) => {
                        self.line(&format!("}} catch let {} {{", identifier(name)));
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
        let mut text = format!("{keyword} {}", identifier(name));
        // An opaque type is the one its value's maker gives, which Swift infers: an annotation
        // would be an opaque type of its own.
        let inferred = value.is_some() && ty.is_some_and(Type::holds_opaque);
        if let Some(ty) = ty
            && !inferred
        {
            text.push_str(&format!(": {}", type_text(ty)));
        }
        if let Some(value) = value {
            text.push_str(&format!(" = {}", self.expression(value, Position::Alone)));
        }
        self.line(&text);
    }
}
