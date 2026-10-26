//! Swift source from the syntax tree.

use super::{
    Argument, Catch, Declaration, Expression, File, Function, Literal, Param, Statement, Type,
};

/// The words Swift reserves, which a name takes in backticks.
const KEYWORDS: &[&str] = &[
    "Any",
    "Protocol",
    "Self",
    "Type",
    "as",
    "associatedtype",
    "break",
    "case",
    "catch",
    "class",
    "continue",
    "default",
    "defer",
    "deinit",
    "do",
    "else",
    "enum",
    "extension",
    "fallthrough",
    "false",
    "fileprivate",
    "for",
    "func",
    "guard",
    "if",
    "import",
    "in",
    "init",
    "inout",
    "internal",
    "is",
    "let",
    "nil",
    "open",
    "operator",
    "private",
    "protocol",
    "public",
    "repeat",
    "rethrows",
    "return",
    "self",
    "some",
    "static",
    "struct",
    "subscript",
    "super",
    "switch",
    "throw",
    "throws",
    "true",
    "try",
    "typealias",
    "var",
    "where",
    "while",
    "any",
    "await",
];

/// `name` as Swift reads it.
fn identifier(name: &str) -> String {
    if KEYWORDS.contains(&name) {
        format!("`{name}`")
    } else {
        name.to_owned()
    }
}

/// The source of `file`.
pub fn print_file(file: &File) -> String {
    let mut printer = Printer::default();
    for import in &file.imports {
        printer.line(&format!("import {import}"));
    }
    for declaration in &file.declarations {
        printer.line("");
        printer.declaration(declaration);
    }
    printer.output
}

#[derive(Default)]
struct Printer {
    output: String,
    depth: usize,
}

/// Where an expression is written: alone, or as part of a larger one that would bind it
/// otherwise than its tree says without parentheses.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Position {
    Alone,
    Operand,
}

impl Printer {
    fn line(&mut self, text: &str) {
        if !text.is_empty() {
            for _ in 0..self.depth {
                self.output.push_str("    ");
            }
            self.output.push_str(text);
        }
        self.output.push('\n');
    }

    fn indented(&mut self, write: impl FnOnce(&mut Printer)) {
        self.depth = self.depth.saturating_add(1);
        write(self);
        self.depth = self.depth.saturating_sub(1);
    }

    fn declaration(&mut self, declaration: &Declaration) {
        match declaration {
            Declaration::Function(function) => self.function(function),
            Declaration::Namespace { name, members } => {
                self.line(&format!("public enum {} {{", identifier(name)));
                self.members(members);
                self.line("}");
            }
            Declaration::Extension { path, members } => {
                let path: Vec<String> = path.iter().map(|part| identifier(part)).collect();
                self.line(&format!("extension {} {{", path.join(".")));
                self.members(members);
                self.line("}");
            }
        }
    }

    fn members(&mut self, members: &[Declaration]) {
        self.indented(|printer| {
            for (index, member) in members.iter().enumerate() {
                if index != 0 {
                    printer.line("");
                }
                printer.declaration(member);
            }
        });
    }

    fn function(&mut self, function: &Function) {
        let generics = if function.generics.is_empty() {
            String::new()
        } else {
            let names: Vec<String> = function
                .generics
                .iter()
                .map(|name| identifier(name))
                .collect();
            format!("<{}>", names.join(", "))
        };
        let params: Vec<String> = function.params.iter().map(param_text).collect();
        let modifiers = if function.is_static { "static " } else { "" };
        self.line(&format!(
            "public {modifiers}func {}{generics}({}){} -> {} {{",
            identifier(&function.name),
            params.join(", "),
            throws_text(function.throws.as_ref()),
            type_text(&function.output)
        ));
        self.block(&function.body);
        self.line("}");
    }

    fn block(&mut self, statements: &[Statement]) {
        self.indented(|printer| {
            for statement in statements {
                printer.statement(statement);
            }
        });
    }

    fn statement(&mut self, statement: &Statement) {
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
            Statement::Loop { label, body } => {
                self.line(&format!("{}while true {{", label_text(label.as_deref())));
                self.block(body);
                self.line("}");
            }
            Statement::Break(label) => match label {
                Some(label) => self.line(&format!("break {label}")),
                None => self.line("break"),
            },
            Statement::Continue(label) => match label {
                Some(label) => self.line(&format!("continue {label}")),
                None => self.line("continue"),
            },
            Statement::Do { label, body, catch } => {
                self.line(&format!("{}do {{", label_text(label.as_deref())));
                self.block(body);
                match catch {
                    Some(Catch { name, body }) => {
                        self.line(&format!("}} catch let {} {{", identifier(name)));
                        self.block(body);
                        self.line("}");
                    }
                    None => self.line("}"),
                }
            }
        }
    }

    fn binding(
        &mut self,
        keyword: &str,
        name: &str,
        ty: Option<&Type>,
        value: Option<&Expression>,
    ) {
        let mut text = format!("{keyword} {}", identifier(name));
        if let Some(ty) = ty {
            text.push_str(&format!(": {}", type_text(ty)));
        }
        if let Some(value) = value {
            text.push_str(&format!(" = {}", self.expression(value, Position::Alone)));
        }
        self.line(&text);
    }

    fn expression(&self, expression: &Expression, position: Position) -> String {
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
            Expression::Try(value) => parenthesized(
                format!("try {}", self.expression(value, Position::Alone)),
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
            Expression::TypeName(ty) => type_text(ty),
            Expression::Implicit(member) => format!(".{}", identifier(member)),
            Expression::Typed { literal, ty } => {
                format!("({} as {})", literal_text(literal), type_text(ty))
            }
            Expression::Closure {
                params,
                throws,
                output,
                body,
            } => {
                let params: Vec<String> = params
                    .iter()
                    .map(|(name, ty)| format!("{}: {}", identifier(name), type_text(ty)))
                    .collect();
                let mut nested = Printer {
                    output: String::new(),
                    depth: self.depth.saturating_add(1),
                };
                for statement in body {
                    nested.statement(statement);
                }
                let mut closing = String::new();
                for _ in 0..self.depth {
                    closing.push_str("    ");
                }
                format!(
                    "{{ ({}){} -> {} in\n{}{closing}}}",
                    params.join(", "),
                    throws_text(throws.as_ref()),
                    type_text(output),
                    nested.output
                )
            }
        }
    }

    fn argument(&self, argument: &Argument) -> String {
        let value = self.expression(&argument.value, Position::Alone);
        match &argument.label {
            Some(label) => format!("{}: {value}", identifier(label)),
            None => value,
        }
    }
}

fn parenthesized(text: String, position: Position) -> String {
    match position {
        Position::Alone => text,
        Position::Operand => format!("({text})"),
    }
}

fn label_text(label: Option<&str>) -> String {
    label.map(|label| format!("{label}: ")).unwrap_or_default()
}

fn param_text(param: &Param) -> String {
    let label = match &param.label {
        Some(label) if *label == param.name => String::new(),
        Some(label) => format!("{} ", identifier(label)),
        None => "_ ".to_owned(),
    };
    let inout = if param.inout { "inout " } else { "" };
    format!(
        "{label}{}: {inout}{}",
        identifier(&param.name),
        type_text(&param.ty)
    )
}

fn throws_text(throws: Option<&Type>) -> String {
    throws
        .map(|error| format!(" throws({})", type_text(error)))
        .unwrap_or_default()
}

/// The source of `ty`.
pub fn type_text(ty: &Type) -> String {
    match ty {
        Type::Named { path, arguments } => {
            let path: Vec<String> = path.iter().map(|part| identifier(part)).collect();
            let path = path.join(".");
            if arguments.is_empty() {
                path
            } else {
                let arguments: Vec<String> = arguments.iter().map(type_text).collect();
                format!("{path}<{}>", arguments.join(", "))
            }
        }
        Type::Tuple(parts) => {
            let parts: Vec<String> = parts.iter().map(type_text).collect();
            format!("({})", parts.join(", "))
        }
    }
}

fn literal_text(literal: &Literal) -> String {
    match literal {
        Literal::Bool(value) => value.to_string(),
        Literal::Integer {
            magnitude,
            negative,
        } => {
            if *negative {
                format!("-{magnitude}")
            } else {
                magnitude.to_string()
            }
        }
        Literal::Float(text) => text.clone(),
        Literal::String(text) => {
            let mut quoted = String::from("\"");
            for character in text.chars() {
                escape(character, &mut quoted);
            }
            quoted.push('"');
            quoted
        }
        Literal::Nil => "nil".to_owned(),
        Literal::Scalar(character) => {
            let mut quoted = String::from("\"");
            escape(*character, &mut quoted);
            quoted.push('"');
            quoted
        }
    }
}

/// `character` as a Swift string literal holds it.
fn escape(character: char, quoted: &mut String) {
    match character {
        '\\' => quoted.push_str("\\\\"),
        '"' => quoted.push_str("\\\""),
        '\n' => quoted.push_str("\\n"),
        '\r' => quoted.push_str("\\r"),
        '\t' => quoted.push_str("\\t"),
        character if character.is_control() || !character.is_ascii() => {
            quoted.push_str(&format!("\\u{{{:x}}}", u32::from(character)));
        }
        character => quoted.push(character),
    }
}
