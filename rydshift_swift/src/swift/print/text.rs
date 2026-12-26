//! Names, types and literals as Swift writes them.

use super::super::{Case, Generic, Literal, Param, Relation, Requirement, Throws, Type};

/// Whether `name` is a word Swift reserves, which a name takes in backticks.
fn is_keyword(name: &str) -> bool {
    matches!(
        name,
        "Any"
            | "Protocol"
            | "Self"
            | "Type"
            | "as"
            | "associatedtype"
            | "break"
            | "case"
            | "catch"
            | "class"
            | "continue"
            | "default"
            | "defer"
            | "deinit"
            | "do"
            | "else"
            | "enum"
            | "extension"
            | "fallthrough"
            | "false"
            | "fileprivate"
            | "for"
            | "func"
            | "guard"
            | "if"
            | "import"
            | "in"
            | "init"
            | "inout"
            | "internal"
            | "is"
            | "let"
            | "nil"
            | "open"
            | "operator"
            | "private"
            | "protocol"
            | "public"
            | "repeat"
            | "rethrows"
            | "return"
            | "self"
            | "some"
            | "static"
            | "struct"
            | "subscript"
            | "super"
            | "switch"
            | "throw"
            | "throws"
            | "true"
            | "try"
            | "typealias"
            | "var"
            | "where"
            | "while"
            | "any"
            | "await"
    )
}

/// Writes `name` as Swift reads it into `out`.
pub(super) fn write_identifier(out: &mut String, name: &str) {
    if is_keyword(name) {
        out.push('`');
        out.push_str(name);
        out.push('`');
    } else {
        out.push_str(name);
    }
}

/// `name` as Swift reads it.
pub(super) fn identifier(name: &str) -> String {
    let mut out = String::with_capacity(name.len().saturating_add(2));
    write_identifier(&mut out, name);
    out
}

/// Writes an argument's label into `out`: a keyword needs no escaping there but those that begin
/// a parameter's own declaration.
pub(super) fn write_argument_label(out: &mut String, label: &str) {
    match label {
        "inout" | "var" | "let" => {
            out.push('`');
            out.push_str(label);
            out.push('`');
        }
        _ => out.push_str(label),
    }
}

/// Writes `<A, B>` of generic arguments into `out`, or nothing for none.
fn write_arguments(out: &mut String, arguments: &[Type]) {
    if arguments.is_empty() {
        return;
    }
    out.push('<');
    for (index, argument) in arguments.iter().enumerate() {
        if index > 0 {
            out.push_str(", ");
        }
        write_type(out, argument);
    }
    out.push('>');
}

pub(super) fn generics_text(generics: &[String]) -> String {
    if generics.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    out.push('<');
    for (index, name) in generics.iter().enumerate() {
        if index > 0 {
            out.push_str(", ");
        }
        write_identifier(&mut out, name);
    }
    out.push('>');
    out
}

/// `<T, W0: P>` of generic parameters, or nothing for none.
pub(super) fn generic_params_text(generics: &[Generic]) -> String {
    if generics.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    out.push('<');
    for (index, generic) in generics.iter().enumerate() {
        if index > 0 {
            out.push_str(", ");
        }
        write_identifier(&mut out, &generic.name);
        if let Some(conforms) = &generic.conforms {
            out.push_str(": ");
            write_type(&mut out, conforms);
        }
    }
    out.push('>');
    out
}

/// ` where A == B, ..` of same-type requirements, or nothing for none.
pub(super) fn requirements_text(requirements: &[Requirement]) -> String {
    if requirements.is_empty() {
        return String::new();
    }
    let mut out = String::from(" where ");
    for (index, requirement) in requirements.iter().enumerate() {
        if index > 0 {
            out.push_str(", ");
        }
        write_type(&mut out, &requirement.left);
        match requirement.relation {
            Relation::Same => out.push_str(" == "),
            Relation::Conforms => out.push_str(": "),
        }
        write_type(&mut out, &requirement.right);
    }
    out
}

pub(super) fn case_text(case: &Case) -> String {
    let mut out = String::from(if case.indirect {
        "indirect case "
    } else {
        "case "
    });
    write_identifier(&mut out, &case.name);
    if !case.fields.is_empty() {
        out.push('(');
        for (index, (label, ty)) in case.fields.iter().enumerate() {
            if index > 0 {
                out.push_str(", ");
            }
            if let Some(label) = label {
                write_identifier(&mut out, label);
                out.push_str(": ");
            }
            write_type(&mut out, ty);
        }
        out.push(')');
    }
    out
}

pub(super) fn write_label(out: &mut String, label: Option<&str>) {
    if let Some(label) = label {
        out.push_str(label);
        out.push_str(": ");
    }
}

pub(super) fn param_text(param: &Param) -> String {
    let mut out = String::new();
    match &param.label {
        Some(label) if *label == param.name => {}
        Some(label) => {
            write_identifier(&mut out, label);
            out.push(' ');
        }
        None => out.push_str("_ "),
    }
    write_identifier(&mut out, &param.name);
    out.push_str(": ");
    if param.inout {
        out.push_str("inout ");
    }
    // A function a parameter takes may be kept, as a Rust closure may be, unless its witness
    // requires a nonescaping function or the parameter is `inout`.
    if param.escaping && !param.inout && matches!(param.ty, Type::Function { .. }) {
        out.push_str("@escaping ");
    }
    write_type(&mut out, &param.ty);
    out
}

pub(super) fn write_throws(out: &mut String, throws: Option<&Throws>) {
    if let Some(throws) = throws {
        out.push_str(" throws(");
        write_type(out, &throws.ty);
        out.push(')');
    }
}

pub(super) fn throws_text(throws: Option<&Throws>) -> String {
    let mut out = String::new();
    write_throws(&mut out, throws);
    out
}

/// Writes the source of `ty` into `out`.
pub(super) fn write_type(out: &mut String, ty: &Type) {
    match ty {
        Type::Named { path, arguments } => {
            for (index, part) in path.iter().enumerate() {
                if index > 0 {
                    out.push('.');
                }
                write_identifier(out, part);
            }
            write_arguments(out, arguments);
        }
        Type::Tuple(parts) => {
            out.push('(');
            for (index, part) in parts.iter().enumerate() {
                if index > 0 {
                    out.push_str(", ");
                }
                write_type(out, part);
            }
            out.push(')');
        }
        Type::Metatype(base) => {
            write_type(out, base);
            out.push_str(".Type");
        }
        Type::Function {
            params,
            throws,
            output,
        } => {
            out.push('(');
            // A function a function takes may be kept, as a closure literal's parameter says.
            for (index, param) in params.iter().enumerate() {
                if index > 0 {
                    out.push_str(", ");
                }
                if matches!(param, Type::Function { .. }) {
                    out.push_str("@escaping ");
                }
                write_type(out, param);
            }
            out.push(')');
            if let Some(thrown) = throws {
                out.push_str(" throws(");
                write_type(out, thrown);
                out.push(')');
            }
            out.push_str(" -> ");
            write_type(out, output);
        }
        Type::Conforming => out.push_str("Self"),
        Type::Any => out.push_str("Any"),
        Type::Existential(protocol) => {
            out.push_str("any ");
            write_type(out, protocol);
        }
        Type::Opaque(protocols) => {
            out.push_str("some ");
            for (index, protocol) in protocols.iter().enumerate() {
                if index > 0 {
                    out.push_str(" & ");
                }
                write_type(out, protocol);
            }
        }
        Type::Member {
            base,
            name,
            arguments,
        } => {
            write_type(out, base);
            out.push('.');
            write_identifier(out, name);
            write_arguments(out, arguments);
        }
    }
}

/// The source of `ty`.
pub fn type_text(ty: &Type) -> String {
    let mut out = String::new();
    write_type(&mut out, ty);
    out
}

pub(super) fn write_literal(out: &mut String, literal: &Literal) {
    match literal {
        Literal::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
        Literal::Integer {
            magnitude,
            negative,
        } => {
            if *negative {
                out.push('-');
            }
            out.push_str(&magnitude.to_string());
        }
        Literal::Float(text) => out.push_str(text),
        Literal::String(text) => {
            out.push('"');
            for character in text.chars() {
                escape(character, out);
            }
            out.push('"');
        }
        Literal::Nil => out.push_str("nil"),
        Literal::Scalar(character) => {
            out.push('"');
            escape(*character, out);
            out.push('"');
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
