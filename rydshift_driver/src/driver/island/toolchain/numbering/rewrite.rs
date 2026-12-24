//! The island's values written where C's headers and the `libc` crate define the names: each
//! definition's value replaced, whatever it was written as.

use rydshift_ir::island::numbering::LibcName;

use super::values::{IslandValues, c_literal, island_value, literal};

/// The names C defines as another of the names: the protocol families, and the local family.
const ALIASES: [(&str, LibcName); 6] = [
    ("PF_UNSPEC", LibcName::AfUnspec),
    ("PF_INET", LibcName::AfInet),
    ("PF_INET6", LibcName::AfInet6),
    ("PF_LOCAL", LibcName::AfUnix),
    ("PF_UNIX", LibcName::AfUnix),
    ("AF_LOCAL", LibcName::AfUnix),
];

/// The name `name` is, or stands for.
fn named(name: &str) -> Option<LibcName> {
    LibcName::parse(name).or_else(|| {
        ALIASES
            .iter()
            .find(|(alias, _)| *alias == name)
            .map(|(_, stands)| *stands)
    })
}

/// `header` with each `#define` of a name given the island's value.
pub(super) fn header(header: &str, island: &IslandValues) -> String {
    let mut text = String::with_capacity(header.len());
    for line in header.split_inclusive('\n') {
        text.push_str(&defined(line, island).unwrap_or_else(|| line.to_owned()));
    }
    text
}

/// `line`, where it defines a name, with the island's value: the directive and the name as the
/// header writes them, the value replaced.
fn defined(line: &str, island: &IslandValues) -> Option<String> {
    let rest = line.trim_start().strip_prefix('#')?;
    let rest = rest.trim_start().strip_prefix("define")?;
    if !rest.starts_with([' ', '\t']) {
        return None;
    }
    let rest = rest.trim_start();
    let end = rest
        .find(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
        .unwrap_or(rest.len());
    let (word, _) = rest.split_at(end);
    let name = named(word)?;
    let directive = line.get(..line.len().saturating_sub(rest.len()))?;
    let ending = if line.ends_with('\n') { "\n" } else { "" };
    let value = c_literal(name.family(), island_value(island, name));
    Some(format!("{directive}{word} {value}{ending}"))
}

/// `source`, a file of the `libc` crate, with each constant of a name given the island's value.
pub(in crate::driver::island) fn libc_constants(source: &str, island: &IslandValues) -> String {
    let mut text = String::with_capacity(source.len());
    for line in source.split_inclusive('\n') {
        text.push_str(&constant(line, island).unwrap_or_else(|| line.to_owned()));
    }
    text
}

/// `line`, where it declares a constant of a name on one line, with the island's value.
fn constant(line: &str, island: &IslandValues) -> Option<String> {
    let indent = line.len().saturating_sub(line.trim_start().len());
    let rest = line.trim_start().strip_prefix("pub const ")?;
    let (word, rest) = rest.split_once(':')?;
    let name = LibcName::parse(word)?;
    let (ty, _) = rest.split_once('=')?;
    if !line.trim_end().ends_with(';') {
        return None;
    }
    let ending = if line.ends_with('\n') { "\n" } else { "" };
    let value = literal(name.family(), island_value(island, name));
    Some(format!(
        "{}pub const {word}:{}= {value};{ending}",
        line.get(..indent).unwrap_or_default(),
        ty
    ))
}

/// `source` with each identifier `renamed` names written as it says.
pub(super) fn words(source: &str, renamed: impl Fn(&str) -> Option<String>) -> String {
    let mut text = String::with_capacity(source.len());
    let mut word = String::new();
    let flush = |word: &mut String, text: &mut String| {
        match renamed(word) {
            Some(other) => text.push_str(&other),
            None => text.push_str(word),
        }
        word.clear();
    };
    for character in source.chars() {
        if character.is_ascii_alphanumeric() || character == '_' {
            word.push(character);
        } else {
            flush(&mut word, &mut text);
            text.push(character);
        }
    }
    flush(&mut word, &mut text);
    text
}

#[cfg(test)]
mod tests {
    use rydshift_ir::island::numbering::{LibcName, Numbering};

    use super::{header, libc_constants, words};

    fn linux() -> Vec<(LibcName, i64)> {
        Numbering::of([
            (LibcName::Enoent, 2),
            (LibcName::Eagain, 11),
            (LibcName::Ewouldblock, 11),
            (LibcName::AfInet, 2),
            (LibcName::OCreat, 0x40),
            (LibcName::AtFdcwd, -100),
        ])
        .island()
    }

    #[test]
    fn each_definition_of_a_name_takes_the_island_s_value() {
        let text = "#define ENOENT 44\n#  define EWOULDBLOCK EAGAIN\n#define PF_INET 1\n#define O_CREAT (0x0001 << 12)\n#define AT_FDCWD (-2)\n#define ENOENTS 3\n#ifdef ENOENT\n";
        assert_eq!(
            header(text, &linux()),
            "#define ENOENT 2\n#  define EWOULDBLOCK 11\n#define PF_INET 2\n#define O_CREAT 0x40\n#define AT_FDCWD (-100)\n#define ENOENTS 3\n#ifdef ENOENT\n"
        );
    }

    #[test]
    fn each_constant_of_a_name_takes_the_island_s_value() {
        let text = "pub const ENOENT: c_int = 44;\npub const EWOULDBLOCK: c_int = EAGAIN;\npub const AT_FDCWD: c_int = -2;\npub const OTHER: c_int = 3;\n    pub const O_CREAT: c_int = 0x0001 << 12;\n";
        assert_eq!(
            libc_constants(text, &linux()),
            "pub const ENOENT: c_int = 2;\npub const EWOULDBLOCK: c_int = 11;\npub const AT_FDCWD: c_int = -100;\npub const OTHER: c_int = 3;\n    pub const O_CREAT: c_int = 0x40;\n"
        );
    }

    #[test]
    fn whole_words_alone_are_renamed() {
        let renamed = |word: &str| (word == "O_RDONLY").then(|| "WASI_O_RDONLY".to_owned());
        assert_eq!(
            words("(oflag & O_RDONLY) != O_RDONLY_X", renamed),
            "(oflag & WASI_O_RDONLY) != O_RDONLY_X"
        );
    }
}
