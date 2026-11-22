//! A requirement of the runtime's protocols, read from its declaration's text.

/// A requirement as its declaration reads.
pub(super) struct Requirement {
    pub(super) name: String,
    /// Each generic parameter and the protocol it conforms to, where it names one.
    pub(super) generics: Vec<(String, Option<String>)>,
    pub(super) generics_text: String,
    pub(super) params: Vec<Param>,
    pub(super) params_text: String,
    pub(super) throws: bool,
    pub(super) output: Option<String>,
    pub(super) clauses: Vec<String>,
}

pub(super) struct Param {
    pub(super) label: String,
    pub(super) name: String,
    pub(super) ty: String,
}

/// The declaration of the protocol that `opening` opens in `text`, up to the brace that closes
/// it at the margin.
pub(super) fn protocol_body<'text>(text: &'text str, opening: &str) -> Result<&'text str, String> {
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
pub(super) fn declarations(body: &str) -> Vec<String> {
    let body = uncommented(body);
    let words: Vec<&str> = body.split_whitespace().collect();
    let text = words.join(" ");
    let mut found = Vec::new();
    let mut rest = text.as_str();
    while let Some(at) = rest.find("static func ") {
        let declaration = rest.get(at..).unwrap_or_default();
        let after = declaration.get("static func ".len()..).unwrap_or_default();
        let end = ["static func ", "static var ", "associatedtype "]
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
pub(super) fn closing(text: &str) -> Option<usize> {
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
pub(super) fn split_top(text: &str) -> Vec<String> {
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

pub(super) fn parse(declaration: &str) -> Result<Requirement, String> {
    let fail = |what: &str| format!("{what} in `{declaration}`");
    let rest = declaration
        .strip_prefix("static func ")
        .ok_or_else(|| fail("no `static func`"))?;
    // A name that is a keyword, as `default`, is written between backticks, which it keeps.
    let quoted = rest
        .strip_prefix('`')
        .and_then(|quoted| quoted.find('`'))
        .map_or(0, |end| end.saturating_add(2));
    let unquoted: String = rest
        .chars()
        .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
        .collect();
    let name = match quoted {
        0 => unquoted,
        end => rest.get(..end).unwrap_or_default().to_owned(),
    };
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
    let (signature, clauses) = match rest.strip_prefix("where ") {
        // A requirement that gives nothing goes on with its clauses.
        Some(clauses) => ("", split_top(clauses)),
        None => match where_at(rest) {
            Some(at) => (
                rest.get(..at).unwrap_or_default(),
                split_top(
                    rest.get(at.saturating_add(" where ".len())..)
                        .unwrap_or_default(),
                ),
            ),
            None => (rest, Vec::new()),
        },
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
pub(super) fn names_value(ty: &str) -> bool {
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
