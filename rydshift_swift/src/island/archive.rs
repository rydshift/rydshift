//! The symbols a static library defines, as the linker finds them: the symbol table that is the
//! first member of the archive, a BSD one's as rustc and `ranlib` write it on Apple's platforms,
//! or a GNU one's as they write it on Linux.

use std::collections::BTreeSet;

/// What an archive starts with.
const MAGIC: &[u8] = b"!<arch>\n";
/// A member's header: its name, its time, owner, group and mode, its size, and the terminator.
const NAME_LENGTH: usize = 16;
const BEFORE_SIZE: usize = 32;
const SIZE_LENGTH: usize = 10;
const TERMINATOR: &[u8] = b"`\n";
/// A name too long for its field, or with a space, follows the header, its length here.
const LONG_NAME: &str = "#1/";

/// How wide the offsets and lengths of a symbol table are.
#[derive(Clone, Copy)]
enum Width {
    /// `__.SYMDEF` or `/`: four bytes.
    Narrow,
    /// `__.SYMDEF_64` or `/SYM64/`: eight bytes.
    Wide,
}

/// The order of a word's bytes: a BSD table's is the target's, little-endian on every machine
/// an island is compiled for, and a GNU table's always big-endian.
#[derive(Clone, Copy)]
enum Order {
    Little,
    Big,
}

/// The names of the symbols the archive `bytes` defines, as its symbol table lists them.
pub(crate) fn defined_symbols(bytes: &[u8]) -> Result<BTreeSet<String>, String> {
    let members = bytes
        .strip_prefix(MAGIC)
        .ok_or_else(|| "it is no archive: it does not start with `!<arch>`".to_owned())?;
    let mut reader = Reader { rest: members };
    let name_field = reader.take(NAME_LENGTH)?;
    reader.take(BEFORE_SIZE)?;
    let size_field = reader.take(SIZE_LENGTH)?;
    if reader.take(TERMINATOR.len())? != TERMINATOR {
        return Err("its first member's header does not end as an archive's does".to_owned());
    }
    let size = number(size_field)?;
    let data = reader.take(size)?;
    let written = text(name_field)?.trim_end();
    let (name, content) = match written.strip_prefix(LONG_NAME) {
        Some(length) => {
            let (name, content) = data
                .split_at_checked(number(length.as_bytes())?)
                .ok_or_else(|| "its first member's name is cut short".to_owned())?;
            (text(name)?.trim_end_matches('\0'), content)
        }
        None => (written, data),
    };
    match name {
        "__.SYMDEF" | "__.SYMDEF SORTED" => bsd_symbols(content, Width::Narrow),
        "__.SYMDEF_64" | "__.SYMDEF_64 SORTED" => bsd_symbols(content, Width::Wide),
        "/" => gnu_symbols(content, Width::Narrow),
        "/SYM64/" => gnu_symbols(content, Width::Wide),
        other => Err(format!(
            "its first member is `{other}`, not a symbol table: `ranlib` writes one"
        )),
    }
}

/// The names a GNU symbol table lists: how many there are, the offset of the member that
/// defines each, then their names, each ended by a zero.
fn gnu_symbols(table: &[u8], width: Width) -> Result<BTreeSet<String>, String> {
    let mut reader = Reader { rest: table };
    let count = reader.word(width, Order::Big)?;
    for _ in 0..count {
        reader.word(width, Order::Big)?;
    }
    let mut names = reader.rest.split(|byte| *byte == 0);
    let mut defined = BTreeSet::new();
    for _ in 0..count {
        let name = names
            .next()
            .ok_or_else(|| "a symbol's name is past the end of the symbol table".to_owned())?;
        defined.insert(String::from_utf8_lossy(name).into_owned());
    }
    Ok(defined)
}

/// The names a BSD symbol table lists: the length of its entries, each the offset of its name
/// and of its member, then the length of its names and the names.
fn bsd_symbols(table: &[u8], width: Width) -> Result<BTreeSet<String>, String> {
    let mut reader = Reader { rest: table };
    let entries_length = reader.word(width, Order::Little)?;
    let mut entries = Reader {
        rest: reader.take(entries_length)?,
    };
    let names_length = reader.word(width, Order::Little)?;
    let names = reader.take(names_length)?;
    let mut defined = BTreeSet::new();
    while !entries.rest.is_empty() {
        let offset = entries.word(width, Order::Little)?;
        // The member that defines it.
        entries.word(width, Order::Little)?;
        let name = names
            .get(offset..)
            .ok_or_else(|| "a symbol's name is past the end of the symbol table".to_owned())?;
        let name = name.split(|byte| *byte == 0).next().unwrap_or_default();
        defined.insert(String::from_utf8_lossy(name).into_owned());
    }
    Ok(defined)
}

/// The bytes of an archive not read yet.
struct Reader<'bytes> {
    rest: &'bytes [u8],
}

impl<'bytes> Reader<'bytes> {
    /// The next `count` bytes.
    fn take(&mut self, count: usize) -> Result<&'bytes [u8], String> {
        let (taken, rest) = self
            .rest
            .split_at_checked(count)
            .ok_or_else(|| "it is cut short".to_owned())?;
        self.rest = rest;
        Ok(taken)
    }

    /// The next offset or length of a symbol table.
    fn word(&mut self, width: Width, order: Order) -> Result<usize, String> {
        let too_large = |_| "a symbol table's offset is larger than memory".to_owned();
        match width {
            Width::Narrow => {
                let bytes = <[u8; 4]>::try_from(self.take(4)?)
                    .map_err(|error| format!("it is cut short: {error}"))?;
                let word = match order {
                    Order::Little => u32::from_le_bytes(bytes),
                    Order::Big => u32::from_be_bytes(bytes),
                };
                usize::try_from(word).map_err(too_large)
            }
            Width::Wide => {
                let bytes = <[u8; 8]>::try_from(self.take(8)?)
                    .map_err(|error| format!("it is cut short: {error}"))?;
                let word = match order {
                    Order::Little => u64::from_le_bytes(bytes),
                    Order::Big => u64::from_be_bytes(bytes),
                };
                usize::try_from(word).map_err(too_large)
            }
        }
    }
}

/// A field of a header as text.
fn text(field: &[u8]) -> Result<&str, String> {
    std::str::from_utf8(field).map_err(|error| format!("a member's header is not text: {error}"))
}

/// A decimal field of a header, padded with spaces.
fn number(field: &[u8]) -> Result<usize, String> {
    let written = text(field)?.trim();
    written
        .parse()
        .map_err(|error| format!("a member's header has `{written}` for a length: {error}"))
}

#[cfg(test)]
mod tests {
    use super::defined_symbols;

    /// A member's header, of the name and size written as an archive writes them.
    fn header(name: &str, size: usize) -> Vec<u8> {
        let header = format!("{name:<16}{:<12}{:<6}{:<6}{:<8}{size:<10}`\n", 0, 0, 0, 644);
        assert_eq!(header.len(), 60);
        header.into_bytes()
    }

    /// A narrow symbol table of `names`, each defined by the member at offset 8.
    fn table(names: &[&str]) -> Vec<u8> {
        let mut strings = Vec::new();
        let mut entries = Vec::new();
        for name in names {
            entries.extend(u32::try_from(strings.len()).unwrap().to_le_bytes());
            entries.extend(8_u32.to_le_bytes());
            strings.extend(name.as_bytes());
            strings.push(0);
        }
        let mut table = Vec::new();
        table.extend(u32::try_from(entries.len()).unwrap().to_le_bytes());
        table.extend(entries);
        table.extend(u32::try_from(strings.len()).unwrap().to_le_bytes());
        table.extend(strings);
        table
    }

    /// An archive whose first member is `content`, named `name` in its header.
    fn archive(name: &str, content: &[u8]) -> Vec<u8> {
        let mut bytes = b"!<arch>\n".to_vec();
        bytes.extend(header(name, content.len()));
        bytes.extend(content);
        bytes
    }

    /// An archive whose first member is `content`, its name `name` after the header, which
    /// names its length, as rustc writes it.
    fn long_named(name: &str, content: &[u8]) -> Vec<u8> {
        let padded = format!("{name}\0\0\0");
        let size = padded.len().checked_add(content.len()).unwrap();
        let mut bytes = b"!<arch>\n".to_vec();
        bytes.extend(header(&format!("#1/{}", padded.len()), size));
        bytes.extend(padded.as_bytes());
        bytes.extend(content);
        bytes
    }

    #[test]
    fn the_symbols_of_a_long_named_table_are_read() {
        let bytes = long_named(
            "__.SYMDEF",
            &table(&["_rydshift:lib:codec:island:4", "_rust_begin_unwind"]),
        );
        let defined = defined_symbols(&bytes).unwrap();
        assert!(defined.contains("_rydshift:lib:codec:island:4"));
        assert!(defined.contains("_rust_begin_unwind"));
        assert_eq!(defined.len(), 2);
    }

    #[test]
    fn a_sorted_table_named_in_its_header_is_read() {
        let bytes = archive("__.SYMDEF SORTED", &table(&["_a_symbol"]));
        assert!(defined_symbols(&bytes).unwrap().contains("_a_symbol"));
    }

    #[test]
    fn a_wide_table_is_read() {
        let name = b"_wide\0";
        let mut content = Vec::new();
        content.extend(16_u64.to_le_bytes());
        content.extend(0_u64.to_le_bytes());
        content.extend(8_u64.to_le_bytes());
        content.extend(u64::try_from(name.len()).unwrap().to_le_bytes());
        content.extend(name);
        let bytes = long_named("__.SYMDEF_64", &content);
        assert!(defined_symbols(&bytes).unwrap().contains("_wide"));
    }

    /// A GNU symbol table of `names`, each defined by the member at offset 8, its words `width`
    /// bytes wide.
    fn gnu_table(names: &[&str], width: usize) -> Vec<u8> {
        let word = |value: usize| {
            let bytes = u64::try_from(value).unwrap().to_be_bytes();
            bytes
                .get(bytes.len().checked_sub(width).unwrap()..)
                .unwrap()
                .to_vec()
        };
        let mut table = word(names.len());
        for _ in names {
            table.extend(word(8));
        }
        for name in names {
            table.extend(name.as_bytes());
            table.push(0);
        }
        table
    }

    #[test]
    fn a_gnu_table_is_read() {
        let bytes = archive(
            "/",
            &gnu_table(&["rydshift:lib:codec:island:4", "rust_begin_unwind"], 4),
        );
        let defined = defined_symbols(&bytes).unwrap();
        assert!(defined.contains("rydshift:lib:codec:island:4"));
        assert!(defined.contains("rust_begin_unwind"));
        assert_eq!(defined.len(), 2);
    }

    #[test]
    fn a_wide_gnu_table_is_read() {
        let bytes = archive("/SYM64/", &gnu_table(&["wide"], 8));
        assert!(defined_symbols(&bytes).unwrap().contains("wide"));
    }

    #[test]
    fn a_gnu_table_short_of_its_names_is_refused() {
        let mut content = gnu_table(&["only"], 4);
        let count = content.get_mut(..4).unwrap();
        count.copy_from_slice(&2_u32.to_be_bytes());
        content.splice(4..4, 8_u32.to_be_bytes());
        content.truncate(content.len().checked_sub(1).unwrap());
        assert!(defined_symbols(&archive("/", &content)).is_err());
    }

    #[test]
    fn what_is_no_archive_is_refused() {
        assert!(defined_symbols(b"\0asm\x01\0\0\0").is_err());
    }

    #[test]
    fn an_archive_cut_short_is_refused() {
        let bytes = long_named("__.SYMDEF", &table(&["_cut"]));
        let cut = bytes.get(..bytes.len().checked_sub(3).unwrap()).unwrap();
        assert!(defined_symbols(cut).is_err());
        assert!(defined_symbols(bytes.get(..20).unwrap()).is_err());
    }

    #[test]
    fn an_archive_without_a_symbol_table_is_refused() {
        let bytes = archive("codec.o", b"\xcf\xfa\xed\xfe");
        assert!(
            defined_symbols(&bytes).is_err_and(|message| message.contains("not a symbol table"))
        );
    }

    #[test]
    fn a_name_past_the_table_is_refused() {
        let mut content = Vec::new();
        content.extend(8_u32.to_le_bytes());
        content.extend(40_u32.to_le_bytes());
        content.extend(8_u32.to_le_bytes());
        content.extend(2_u32.to_le_bytes());
        content.extend(b"_\0");
        let bytes = long_named("__.SYMDEF", &content);
        assert!(defined_symbols(&bytes).is_err());
    }
}
