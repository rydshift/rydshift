//! Swift source from the syntax tree.

mod expressions;
mod text;

use super::{Catch, Declaration, Expression, File, Function, Statement, Type};
use expressions::Position;
pub use text::type_text;
use text::{
    case_text, generic_params_text, generics_text, identifier, label_text, param_text,
    requirements_text, throws_text,
};

/// The source of `file`.
pub fn print_file(file: &File) -> String {
    let mut printer = Printer {
        output: String::new(),
        depth: 0,
        main_actor: false,
    };
    for import in &file.imports {
        printer.line(&format!("import {import}"));
    }
    for declaration in &file.declarations {
        printer.line("");
        printer.declaration(declaration);
    }
    printer.output
}

struct Printer {
    output: String,
    depth: usize,
    /// Whether what is being written is of a declaration of the main actor's.
    main_actor: bool,
}

/// What a declaration of the main actor's is marked with.
const MAIN_ACTOR: &str = "@MainActor ";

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

    /// What a local function is marked with: where what declares it runs.
    fn isolated(&self) -> &'static str {
        if self.main_actor { MAIN_ACTOR } else { "" }
    }

    fn declaration(&mut self, declaration: &Declaration) {
        self.declared(declaration, "");
    }

    /// `declaration`, marked with `isolated`: where it runs.
    fn declared(&mut self, declaration: &Declaration, isolated: &str) {
        match declaration {
            Declaration::MainActor(inner) => {
                let outer = std::mem::replace(&mut self.main_actor, true);
                self.declared(inner, MAIN_ACTOR);
                self.main_actor = outer;
            }
            Declaration::Function(function) => self.function(function, isolated),
            // Swift runs the entry on the main actor.
            Declaration::Entry(main) => {
                self.line("@main");
                self.line("enum RydshiftMain {");
                self.indented(|printer| printer.function(main, ""));
                self.line("}");
            }
            Declaration::Namespace { name, members } => {
                self.line(&format!("{isolated}public enum {} {{", identifier(name)));
                self.members(members);
                self.line("}");
            }
            Declaration::Extension { path, members } => {
                let path: Vec<String> = path.iter().map(|part| identifier(part)).collect();
                self.line(&format!("{isolated}extension {} {{", path.join(".")));
                self.members(members);
                self.line("}");
            }
            Declaration::Conformance {
                path,
                protocol,
                requirements,
                members,
            } => {
                let path: Vec<String> = path.iter().map(|part| identifier(part)).collect();
                self.line(&format!(
                    "{isolated}extension {}: {}{} {{",
                    path.join("."),
                    type_text(protocol),
                    requirements_text(requirements)
                ));
                self.members(members);
                self.line("}");
            }
            Declaration::Struct {
                name,
                generics,
                requirements,
                members,
            } => {
                self.line(&format!(
                    "{isolated}public struct {}{}{} {{",
                    identifier(name),
                    generics_text(generics),
                    requirements_text(requirements)
                ));
                self.members(members);
                self.line("}");
            }
            Declaration::Enum {
                name,
                generics,
                requirements,
                cases,
                members,
            } => {
                self.line(&format!(
                    "{isolated}public enum {}{}{} {{",
                    identifier(name),
                    generics_text(generics),
                    requirements_text(requirements)
                ));
                self.indented(|printer| {
                    for case in cases {
                        printer.line(&case_text(case));
                    }
                });
                if !cases.is_empty() && !members.is_empty() {
                    self.line("");
                }
                self.members(members);
                self.line("}");
            }
            Declaration::Stored { name, ty } => {
                self.line(&format!(
                    "public var {}: {}",
                    identifier(name),
                    type_text(ty)
                ));
            }
            Declaration::Static { name, ty, value } => {
                self.binding(
                    "nonisolated(unsafe) public static var",
                    name,
                    Some(ty),
                    Some(value),
                );
            }
            Declaration::Computed { name, ty, get, set } => {
                self.line(&format!(
                    "public var {}: {} {{",
                    identifier(name),
                    type_text(ty)
                ));
                self.indented(|printer| {
                    printer.line("get {");
                    printer.block(get);
                    printer.line("}");
                    if let Some(set) = set {
                        printer.line("set {");
                        printer.block(set);
                        printer.line("}");
                    }
                });
                self.line("}");
            }
            Declaration::Protocol { name, members } => {
                self.line(&format!("public protocol {} {{", identifier(name)));
                self.members(members);
                self.line("}");
            }
            Declaration::AssociatedType {
                name,
                conforms,
                requirements,
            } => {
                let conforms = conforms
                    .as_ref()
                    .map(|protocol| format!(": {}", type_text(protocol)))
                    .unwrap_or_default();
                self.line(&format!(
                    "associatedtype {}{conforms}{}",
                    identifier(name),
                    requirements_text(requirements)
                ));
            }
            Declaration::TypeAlias { name, ty } => {
                self.line(&format!(
                    "public typealias {} = {}",
                    identifier(name),
                    type_text(ty)
                ));
            }
            Declaration::Witness {
                name,
                generics,
                conforms,
                requirements,
                members,
            } => {
                let conforms = if conforms.is_empty() {
                    String::new()
                } else {
                    let conforms: Vec<String> = conforms
                        .iter()
                        .map(|protocol| format!("{isolated}{}", type_text(protocol)))
                        .collect();
                    format!(": {}", conforms.join(", "))
                };
                self.line(&format!(
                    "{isolated}public enum {}{}{conforms}{} {{",
                    identifier(name),
                    generic_params_text(generics),
                    requirements_text(requirements)
                ));
                self.members(members);
                self.line("}");
            }
            Declaration::Class {
                name,
                superclass,
                conforms,
                members,
            } => {
                let inherited: Vec<String> = std::iter::once(superclass)
                    .chain(conforms)
                    .map(type_text)
                    .collect();
                // An adapter's object is the main actor's, which the platform calls it on.
                self.line(&format!(
                    "{MAIN_ACTOR}public final class {}: {} {{",
                    identifier(name),
                    inherited.join(", ")
                ));
                self.members(members);
                self.line("}");
            }
            Declaration::Deinit(body) => {
                self.line("isolated deinit {");
                self.block(body);
                self.line("}");
            }
            Declaration::Initializer { params, body } => {
                let params: Vec<String> = params.iter().map(param_text).collect();
                self.line(&format!("public init({}) {{", params.join(", ")));
                self.block(body);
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

    fn function(&mut self, function: &Function, isolated: &str) {
        let access = if function.body.is_some() {
            "public "
        } else {
            ""
        };
        self.function_of(function, &format!("{isolated}{access}"));
    }

    fn function_of(&mut self, function: &Function, access: &str) {
        let params: Vec<String> = function.params.iter().map(param_text).collect();
        let modifiers = if function.is_static { "static " } else { "" };
        let signature = format!(
            "{access}{modifiers}func {}{}({}){} -> {}{}",
            identifier(&function.name),
            generic_params_text(&function.generics),
            params.join(", "),
            throws_text(function.throws.as_ref()),
            type_text(&function.output),
            requirements_text(&function.requirements)
        );
        match &function.body {
            Some(body) => {
                self.line(&format!("{signature} {{"));
                self.block(body);
                self.line("}");
            }
            None => self.line(&signature),
        }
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
