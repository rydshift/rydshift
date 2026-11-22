//! What `pixi run generate:erased-iterators` writes: the runtime's erased witness of `Iterator`
//! (`ErasedIterator`), whose every requirement, of `IteratorWitness` and of
//! `IteratorProvidedWitness`, opens the impl's witness and calls its own. The requirements are
//! read from the runtime's protocols as they are, so a requirement added there is forwarded once
//! the generator runs again, and the gate fails until it does.

use std::path::Path;

/// Where the erased witness is written, below the repository's root.
pub const OUTPUT: &str = "mirror/swift/Sources/RydshiftMirror/lang/erased/ErasedIterators.swift";

/// Each protocol whose requirements the erased witness forwards: its file below the root and the
/// line that opens its declaration.
const PROTOCOLS: [(&str, &str); 2] = [
    (
        "mirror/swift/Sources/RydshiftMirror/iter/IteratorWitness.swift",
        "public protocol IteratorWitness<Item>: IteratorProvidedWitness {",
    ),
    (
        "mirror/swift/Sources/RydshiftMirror/iter/Provided.swift",
        "public protocol IteratorProvidedWitness {",
    ),
];

/// The generic parameter each forward opens the impl's witness as.
const OPENED: &str = "Opened";

/// A requirement as its declaration reads.
struct Requirement {
    name: String,
    /// Each generic parameter and the protocol it conforms to, where it names one.
    generics: Vec<(String, Option<String>)>,
    generics_text: String,
    params: Vec<Param>,
    params_text: String,
    throws: bool,
    output: Option<String>,
    clauses: Vec<String>,
}

struct Param {
    label: String,
    name: String,
    ty: String,
}

/// The declaration of the protocol that `opening` opens in `text`, up to the brace that closes
/// it at the margin.
fn protocol_body<'text>(text: &'text str, opening: &str) -> Result<&'text str, String> {
    let start = text
        .find(opening)
        .ok_or_else(|| format!("no `{opening}` in the runtime"))?;
    let rest = text
        .get(start.saturating_add(opening.len())..)
        .unwrap_or_default();
    let end = rest
        .find("\n}\n")
        .ok_or_else(|| format!("`{opening}` does not end"))?;
    Ok(rest.get(..end).unwrap_or_default())
}

/// `text` without its line comments, which a protocol's declarations write nowhere else.
fn uncommented(text: &str) -> String {
    text.lines()
        .map(|line| {
            line.find("//")
                .map_or(line, |at| line.get(..at).unwrap_or(line))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Each `static func` declaration of `body`, its whitespace one space.
fn declarations(body: &str) -> Vec<String> {
    let body = uncommented(body);
    let words: Vec<&str> = body.split_whitespace().collect();
    let text = words.join(" ");
    let mut found = Vec::new();
    let mut rest = text.as_str();
    while let Some(at) = rest.find("static func ") {
        let declaration = rest.get(at..).unwrap_or_default();
        let after = declaration.get("static func ".len()..).unwrap_or_default();
        let end = ["static func ", "associatedtype "]
            .iter()
            .filter_map(|marker| after.find(marker))
            .min()
            .map_or(declaration.len(), |end| {
                end.saturating_add("static func ".len())
            });
        found.push(declaration.get(..end).unwrap_or_default().trim().to_owned());
        rest = declaration.get(end..).unwrap_or_default();
    }
    found
}

/// Where the bracket that `text` opens at its start closes, counting `(`, `[` and `<`, and no
/// `>` of an arrow.
fn closing(text: &str) -> Option<usize> {
    let mut depth = 0_usize;
    let mut previous = ' ';
    for (at, character) in text.char_indices() {
        match character {
            '(' | '[' | '<' => depth = depth.saturating_add(1),
            '>' if previous == '-' => {}
            ')' | ']' | '>' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(at);
                }
            }
            _ => {}
        }
        previous = character;
    }
    None
}

/// `text` split at each comma outside a bracket.
fn split_top(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0_usize;
    let mut previous = ' ';
    let mut current = String::new();
    for character in text.chars() {
        match character {
            '(' | '[' | '<' => depth = depth.saturating_add(1),
            '>' if previous == '-' => {}
            ')' | ']' | '>' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                parts.push(current.trim().to_owned());
                current.clear();
                previous = character;
                continue;
            }
            _ => {}
        }
        current.push(character);
        previous = character;
    }
    if !current.trim().is_empty() {
        parts.push(current.trim().to_owned());
    }
    parts
}

/// Where ` where ` starts in `text`, outside a bracket.
fn where_at(text: &str) -> Option<usize> {
    let mut depth = 0_usize;
    let mut previous = ' ';
    for (at, character) in text.char_indices() {
        match character {
            '(' | '[' | '<' => depth = depth.saturating_add(1),
            '>' if previous == '-' => {}
            ')' | ']' | '>' => depth = depth.saturating_sub(1),
            ' ' if depth == 0
                && text
                    .get(at..)
                    .is_some_and(|rest| rest.starts_with(" where ")) =>
            {
                return Some(at);
            }
            _ => {}
        }
        previous = character;
    }
    None
}

fn parse(declaration: &str) -> Result<Requirement, String> {
    let fail = |what: &str| format!("{what} in `{declaration}`");
    let rest = declaration
        .strip_prefix("static func ")
        .ok_or_else(|| fail("no `static func`"))?;
    let name: String = rest
        .chars()
        .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
        .collect();
    let mut rest = rest.get(name.len()..).unwrap_or_default();
    let mut generics = Vec::new();
    let mut generics_text = String::new();
    if rest.starts_with('<') {
        let end = closing(rest).ok_or_else(|| fail("generics that do not close"))?;
        generics_text = rest.get(..=end).unwrap_or_default().to_owned();
        for generic in split_top(rest.get(1..end).unwrap_or_default()) {
            match generic.split_once(':') {
                Some((name, conforms)) => {
                    generics.push((name.trim().to_owned(), Some(conforms.trim().to_owned())))
                }
                None => generics.push((generic, None)),
            }
        }
        rest = rest.get(end.saturating_add(1)..).unwrap_or_default();
    }
    if !rest.starts_with('(') {
        return Err(fail("no parameters"));
    }
    let end = closing(rest).ok_or_else(|| fail("parameters that do not close"))?;
    let params_text = rest.get(..=end).unwrap_or_default().to_owned();
    let mut params = Vec::new();
    for param in split_top(rest.get(1..end).unwrap_or_default()) {
        let (names, ty) = param
            .split_once(':')
            .ok_or_else(|| fail("a parameter without a type"))?;
        let names: Vec<&str> = names.split_whitespace().collect();
        let (label, name) = match names.as_slice() {
            [name] => ((*name).to_owned(), (*name).to_owned()),
            [label, name] => ((*label).to_owned(), (*name).to_owned()),
            _ => return Err(fail("a parameter of more than a label and a name")),
        };
        params.push(Param {
            label,
            name,
            ty: ty.trim().to_owned(),
        });
    }
    let mut rest = rest.get(end.saturating_add(1)..).unwrap_or_default().trim();
    let throws = rest.starts_with("throws(Panic)");
    if throws {
        rest = rest.get("throws(Panic)".len()..).unwrap_or_default().trim();
    } else if rest.starts_with("throws") {
        return Err(fail("an untyped `throws`"));
    }
    let (signature, clauses) = match where_at(rest) {
        Some(at) => (
            rest.get(..at).unwrap_or_default(),
            split_top(
                rest.get(at.saturating_add(" where ".len())..)
                    .unwrap_or_default(),
            ),
        ),
        None => (rest, Vec::new()),
    };
    let output = match signature.trim().strip_prefix("->") {
        Some(output) => Some(output.trim().to_owned()),
        None if signature.trim().is_empty() => None,
        None => return Err(fail("text after the parameters")),
    };
    Ok(Requirement {
        name,
        generics,
        generics_text,
        params,
        params_text,
        throws,
        output,
        clauses,
    })
}

/// Whether `ty` names the protocol's `Value` itself, and not a member of that name.
fn names_value(ty: &str) -> bool {
    let mut previous = ' ';
    let mut word = String::new();
    for character in ty.chars().chain(std::iter::once(' ')) {
        if character.is_ascii_alphanumeric() || character == '_' {
            if word.is_empty() && previous == '.' {
                word.push('.');
            }
            word.push(character);
        } else {
            if word == "Value" {
                return true;
            }
            word.clear();
            previous = character;
        }
    }
    false
}

/// What the forward hands the impl's requirement for a witness `generic`, bound by `conforms`,
/// that the requirement asks of the iterator itself: the impl's own witness of `Iterator`, and
/// the runtime's recasting witness of the others, which reads the impl's iterator as the
/// enum's.
fn witness_of_self(generic: &str, conforms: &str) -> Result<String, String> {
    Ok(match conforms {
        "IteratorWitness" => format!("{OPENED}.self"),
        "DoubleEndedIteratorWitness" => format!("RecastDoubleEnded<{generic}, {OPENED}>.self"),
        "ExactSizeIteratorWitness" => format!("RecastExactSize<{generic}, {OPENED}>.self"),
        "CloneWitness" => format!("RecastClone<{generic}, {OPENED}.Value>.self"),
        other => {
            return Err(format!(
                "no recasting witness of `{other}` of the iterator for `{generic}`"
            ));
        }
    })
}

/// The forward of `requirement`.
fn forward(requirement: &Requirement) -> Result<String, String> {
    let fail = |what: String| format!("{what} of `{}`", requirement.name);
    // A witness the requirement asks of the iterator itself is handed at the impl's iterator.
    let mut of_self = Vec::new();
    for clause in &requirement.clauses {
        if !names_value(clause) {
            continue;
        }
        let Some(generic) = clause.strip_suffix(".Value == Value") else {
            return Err(fail(format!("a clause `{clause}` that names the iterator")));
        };
        let conforms = requirement
            .generics
            .iter()
            .find(|(name, _)| name == generic)
            .and_then(|(_, conforms)| conforms.clone())
            .ok_or_else(|| fail(format!("a clause of `{generic}`, no witness")))?;
        of_self.push((generic.to_owned(), conforms));
    }
    let mut arguments = Vec::new();
    for param in &requirement.params {
        let value = if param.ty == "Value" {
            format!("{} as! {OPENED}.Value", param.name)
        } else if param.ty == "MutRef<Value>" {
            format!("{}.recast({OPENED}.Value.self)", param.name)
        } else if names_value(&param.ty) {
            return Err(fail(format!("a parameter of `{}`", param.ty)));
        } else if let Some((generic, conforms)) = of_self
            .iter()
            .find(|(generic, _)| param.ty == format!("{generic}.Type"))
        {
            witness_of_self(generic, conforms)?
        } else {
            param.name.clone()
        };
        arguments.push(if param.label == "_" {
            value
        } else {
            format!("{}: {value}", param.label)
        });
    }
    let tried = if requirement.throws { "try " } else { "" };
    let effects = if requirement.throws {
        " throws(Panic)"
    } else {
        ""
    };
    let call = format!(
        "{tried}{OPENED}.{}({})",
        requirement.name,
        arguments.join(", ")
    );
    let (body, output) = match requirement.output.as_deref() {
        Some("MutRef<Value>") => (
            format!("{call}.recast(Value.self)"),
            " -> MutRef<Value>".to_owned(),
        ),
        Some(output) if names_value(output) => {
            return Err(fail(format!("an output `{output}`")));
        }
        Some(output) => (call, format!(" -> {output}")),
        None => (call, String::new()),
    };
    let clauses = if requirement.clauses.is_empty() {
        String::new()
    } else {
        format!(" where {}", requirement.clauses.join(", "))
    };
    Ok(format!(
        "    public static func {}{}{}{effects}{output}{clauses} {{\n        \
         func forwarded<{OPENED}: IteratorWitness<Item>>(_: {OPENED}.Type){effects}{output} {{\n            \
         {body}\n        \
         }}\n        \
         return {tried}forwarded(openedIterator)\n    \
         }}\n",
        requirement.name, requirement.generics_text, requirement.params_text
    ))
}

const HEADER: &str = "\
// Generated by `pixi run generate:erased-iterators` from `iter/IteratorWitness.swift` and
// `iter/Provided.swift`, by `tooling/src/erased_forwards.rs`. Do not edit.

/// `Iterator` of a value of an associated type generic over parameters of its own, which generic
/// code holds as `Any` (`ErasedAssociated.swift`), of the items its bound fixes: each requirement
/// opens the impl's witness `erased` gives, whose items are the same type, and calls the impl's
/// own, the iterator read back as the impl's type. A witness a requirement asks of the iterator
/// itself is handed at the impl's type: the impl's own of `Iterator`, and the runtime's recasting
/// witness of the others (`ErasedIterables.swift`).
public protocol ErasedIterator: IteratorWitness {
    static var erased: any IteratorWitness.Type { get }
}

extension ErasedIterator {
    /// The impl's witness, whose items are the enum's: a bound erases `Iterator` only where it
    /// fixes them.
    static var openedIterator: any IteratorWitness<Item>.Type {
        erased as! any IteratorWitness<Item>.Type
    }
";

/// The erased witness of `Iterator`, from the runtime's protocols below `root`.
pub fn generate(root: &Path) -> Result<String, String> {
    let mut text = HEADER.to_owned();
    for (file, opening) in PROTOCOLS {
        let source = std::fs::read_to_string(root.join(file))
            .map_err(|error| format!("cannot read {file}: {error}"))?;
        for declaration in declarations(protocol_body(&source, opening)?) {
            text.push('\n');
            text.push_str(&forward(&parse(&declaration)?)?);
        }
    }
    text.push_str("}\n");
    Ok(text)
}
