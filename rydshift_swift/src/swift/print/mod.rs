//! Swift source from the syntax tree.

mod expressions;
mod statements;
mod text;

use super::{Declaration, File, Function, Statement};
pub use text::type_text;
use text::{
    case_text, generic_params_text, generics_text, identifier, param_text, requirements_text,
    throws_text,
};

/// The source of `file`.
pub fn print_file(file: &File) -> String {
    let mut printer = Printer {
        output: String::with_capacity(4096),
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

/// What a function Swift prefers any other of its name to is marked with.
const DISFAVORED: &str = "@_disfavoredOverload ";

impl Printer {
    pub(super) fn indent(&mut self) {
        for _ in 0..self.depth {
            self.output.push_str("    ");
        }
    }

    fn line(&mut self, text: &str) {
        if !text.is_empty() {
            self.indent();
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

    /// What reading a property runs, and what writing it does, each in its own block.
    fn accessors(&mut self, get: &[Statement], set: Option<&[Statement]>) {
        self.line("get {");
        self.block(get);
        self.line("}");
        if let Some(set) = set {
            self.line("set {");
            self.block(set);
            self.line("}");
        }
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
            Declaration::Disfavored(function) => {
                self.function(function, &format!("{DISFAVORED}{isolated}"));
            }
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
            Declaration::Extension {
                path,
                requirements,
                members,
            } => {
                let path: Vec<String> = path.iter().map(|part| identifier(part)).collect();
                self.line(&format!(
                    "{isolated}extension {}{} {{",
                    path.join("."),
                    requirements_text(requirements)
                ));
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
                conforms,
                requirements,
                members,
            } => {
                let conformance = conforms
                    .iter()
                    .map(type_text)
                    .collect::<Vec<_>>()
                    .join(", ");
                let conformance = if conformance.is_empty() {
                    String::new()
                } else {
                    format!(": {conformance}")
                };
                self.line(&format!(
                    "{isolated}public struct {}{}{conformance}{} {{",
                    identifier(name),
                    generics_text(generics),
                    requirements_text(requirements)
                ));
                self.members(members);
                self.line("}");
            }
            Declaration::GenericStruct {
                name,
                generics,
                conforms,
                requirements,
                members,
            } => {
                let conformance = conforms
                    .iter()
                    .map(type_text)
                    .collect::<Vec<_>>()
                    .join(", ");
                let conformance = if conformance.is_empty() {
                    String::new()
                } else {
                    format!(": {conformance}")
                };
                self.line(&format!(
                    "{isolated}public struct {}{}{conformance}{} {{",
                    identifier(name),
                    generic_params_text(generics),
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
                let keyword = if isolated.is_empty() {
                    "nonisolated(unsafe) public static var".to_owned()
                } else {
                    format!("{isolated}public static var")
                };
                self.binding(&keyword, name, Some(ty), Some(value));
            }
            Declaration::StaticComputed { name, ty, get, set } => {
                self.line(&format!(
                    "public static var {}: {} {{",
                    identifier(name),
                    type_text(ty)
                ));
                self.indented(|printer| match set {
                    Some(set) => printer.accessors(get, Some(set)),
                    None => printer.block(get),
                });
                self.line("}");
            }
            Declaration::Computed { name, ty, get, set } => {
                self.line(&format!(
                    "public var {}: {} {{",
                    identifier(name),
                    type_text(ty)
                ));
                self.indented(|printer| printer.accessors(get, set.as_deref()));
                self.line("}");
            }
            Declaration::Protocol {
                name,
                primary_associated,
                conforms,
                requirements,
                members,
            } => {
                let inherited = conforms
                    .iter()
                    .map(type_text)
                    .collect::<Vec<_>>()
                    .join(", ");
                let inherited = if inherited.is_empty() {
                    String::new()
                } else {
                    format!(": {inherited}")
                };
                self.line(&format!(
                    "public protocol {}{}{inherited}{} {{",
                    identifier(name),
                    generics_text(primary_associated),
                    requirements_text(requirements)
                ));
                self.members(members);
                self.line("}");
            }
            Declaration::AssociatedType {
                name,
                conforms,
                default,
                requirements,
            } => {
                let conforms = conforms
                    .as_ref()
                    .map(|protocol| format!(": {}", type_text(protocol)))
                    .unwrap_or_default();
                let default = default
                    .as_ref()
                    .map(|ty| format!(" = {}", type_text(ty)))
                    .unwrap_or_default();
                self.line(&format!(
                    "associatedtype {}{conforms}{default}{}",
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
            Declaration::FinalClass {
                name,
                generics,
                superclass,
                requirements,
                members,
            } => {
                self.line(&format!(
                    "{isolated}public final class {}{}: {}{} {{",
                    identifier(name),
                    generic_params_text(generics),
                    type_text(superclass),
                    requirements_text(requirements)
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
            Declaration::OverridingInitializer { params, body } => {
                let params: Vec<String> = params.iter().map(param_text).collect();
                self.line(&format!("public override init({}) {{", params.join(", ")));
                self.block(body);
                self.line("}");
            }
            Declaration::Override(function) => self.function_of(function, "public override "),
            Declaration::Private(function) => {
                self.function_of(function, &format!("{isolated}private "));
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
}
