//! Names, types and literals as Swift writes them.

use super::super::{Case, Generic, Literal, Param, Relation, Requirement, Throws, Type};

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
pub(super) fn identifier(name: &str) -> String {
    if KEYWORDS.contains(&name) {
        format!("`{name}`")
    } else {
        name.to_owned()
    }
}

/// An argument's label: a keyword needs no escaping there but those that begin a parameter's
/// own declaration.
pub(super) fn argument_label(label: &str) -> String {
    match label {
        "inout" | "var" | "let" => format!("`{label}`"),
        _ => label.to_owned(),
    }
}

/// `<A, B>` of generic arguments, or nothing for none.
fn arguments_text(arguments: &[Type]) -> String {
    if arguments.is_empty() {
        String::new()
    } else {
        let arguments: Vec<String> = arguments.iter().map(type_text).collect();
        format!("<{}>", arguments.join(", "))
    }
}

pub(super) fn generics_text(generics: &[String]) -> String {
    if generics.is_empty() {
        String::new()
    } else {
        let names: Vec<String> = generics.iter().map(|name| identifier(name)).collect();
        format!("<{}>", names.join(", "))
    }
}

/// `<T, W0: P>` of generic parameters, or nothing for none.
pub(super) fn generic_params_text(generics: &[Generic]) -> String {
    if generics.is_empty() {
        return String::new();
    }
    let generics: Vec<String> = generics
        .iter()
        .map(|generic| match &generic.conforms {
            Some(conforms) => format!("{}: {}", identifier(&generic.name), type_text(conforms)),
            None => identifier(&generic.name),
        })
        .collect();
    format!("<{}>", generics.join(", "))
}

/// ` where A == B, ..` of same-type requirements, or nothing for none.
pub(super) fn requirements_text(requirements: &[Requirement]) -> String {
    if requirements.is_empty() {
        return String::new();
    }
    let requirements: Vec<String> = requirements
        .iter()
        .map(|requirement| {
            let relation = match requirement.relation {
                Relation::Same => " ==",
                Relation::Conforms => ":",
            };
            format!(
                "{}{relation} {}",
                type_text(&requirement.left),
                type_text(&requirement.right)
            )
        })
        .collect();
    format!(" where {}", requirements.join(", "))
}

pub(super) fn case_text(case: &Case) -> String {
    if case.fields.is_empty() {
        return format!("case {}", identifier(&case.name));
    }
    let fields: Vec<String> = case
        .fields
        .iter()
        .map(|(label, ty)| match label {
            Some(label) => format!("{}: {}", identifier(label), type_text(ty)),
            None => type_text(ty),
        })
        .collect();
    format!("case {}({})", identifier(&case.name), fields.join(", "))
}

pub(super) fn label_text(label: Option<&str>) -> String {
    label.map(|label| format!("{label}: ")).unwrap_or_default()
}

pub(super) fn param_text(param: &Param) -> String {
    let label = match &param.label {
        Some(label) if *label == param.name => String::new(),
        Some(label) => format!("{} ", identifier(label)),
        None => "_ ".to_owned(),
    };
    let inout = if param.inout { "inout " } else { "" };
    // A function a parameter takes may be kept, as a Rust closure may be, unless its witness
    // requires a nonescaping function or the parameter is `inout`.
    let escaping = if param.escaping && !param.inout && matches!(param.ty, Type::Function { .. }) {
        "@escaping "
    } else {
        ""
    };
    format!(
        "{label}{}: {inout}{escaping}{}",
        identifier(&param.name),
        type_text(&param.ty)
    )
}

pub(super) fn throws_text(throws: Option<&Throws>) -> String {
    throws
        .map(|throws| format!(" throws({})", type_text(&throws.ty)))
        .unwrap_or_default()
}

/// The source of `ty`.
pub fn type_text(ty: &Type) -> String {
    match ty {
        Type::Named { path, arguments } => {
            let path: Vec<String> = path.iter().map(|part| identifier(part)).collect();
            format!("{}{}", path.join("."), arguments_text(arguments))
        }
        Type::Tuple(parts) => {
            let parts: Vec<String> = parts.iter().map(type_text).collect();
            format!("({})", parts.join(", "))
        }
        Type::Metatype(base) => format!("{}.Type", type_text(base)),
        Type::Function {
            params,
            throws,
            output,
        } => {
            // A function a function takes may be kept, as a closure literal's parameter says.
            let params: Vec<String> = params
                .iter()
                .map(|param| match param {
                    Type::Function { .. } => format!("@escaping {}", type_text(param)),
                    Type::Named { .. }
                    | Type::Tuple(_)
                    | Type::Metatype(_)
                    | Type::Conforming
                    | Type::Any
                    | Type::Existential(_)
                    | Type::Opaque(_)
                    | Type::Member { .. } => type_text(param),
                })
                .collect();
            let throws = throws.as_ref().map_or_else(String::new, |thrown| {
                format!(" throws({})", type_text(thrown))
            });
            format!("({}){throws} -> {}", params.join(", "), type_text(output))
        }
        Type::Conforming => "Self".to_owned(),
        Type::Any => "Any".to_owned(),
        Type::Existential(protocol) => format!("any {}", type_text(protocol)),
        Type::Opaque(protocols) => {
            let protocols: Vec<String> = protocols.iter().map(type_text).collect();
            format!("some {}", protocols.join(" & "))
        }
        Type::Member {
            base,
            name,
            arguments,
        } => format!(
            "{}.{}{}",
            type_text(base),
            identifier(name),
            arguments_text(arguments)
        ),
    }
}

pub(super) fn literal_text(literal: &Literal) -> String {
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
