//! The symbols a static library defines, as the linker finds them: the symbol table that is the
//! first member of a BSD archive, which rustc and `ranlib` write on Apple's platforms.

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
    /// `__.SYMDEF`: four bytes.
    Narrow,
    /// `__.SYMDEF_64`: eight bytes.
    Wide,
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
    let width = match name {
        "__.SYMDEF" | "__.SYMDEF SORTED" => Width::Narrow,
        "__.SYMDEF_64" | "__.SYMDEF_64 SORTED" => Width::Wide,
        other => {
            return Err(format!(
                "its first member is `{other}`, not a symbol table: `ranlib` writes one"
            ));
        }
    };
    symbols(content, width)
}

/// The names a symbol table lists: the length of its entries, each the offset of its name and
/// of its member, then the length of its names and the names. Apple's targets are
/// little-endian, and the archive is written in their order.
fn symbols(table: &[u8], width: Width) -> Result<BTreeSet<String>, String> {
    let mut reader = Reader { rest: table };
    let entries_length = reader.word(width)?;
    let mut entries = Reader {
        rest: reader.take(entries_length)?,
    };
    let names_length = reader.word(width)?;
    let names = reader.take(names_length)?;
    let mut defined = BTreeSet::new();
    while !entries.rest.is_empty() {
        let offset = entries.word(width)?;
        // The member that defines it.
        entries.word(width)?;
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
    fn word(&mut self, width: Width) -> Result<usize, String> {
        let too_large = |_| "a symbol table's offset is larger than memory".to_owned();
        match width {
            Width::Narrow => {
                let bytes =
                    <[u8; 4]>::try_from(self.take(4)?).map_err(|_| "it is cut short".to_owned())?;
                usize::try_from(u32::from_le_bytes(bytes)).map_err(too_large)
            }
            Width::Wide => {
                let bytes =
                    <[u8; 8]>::try_from(self.take(8)?).map_err(|_| "it is cut short".to_owned())?;
                usize::try_from(u64::from_le_bytes(bytes)).map_err(too_large)
            }
        }
    }
}

/// A field of a header as text.
fn text(field: &[u8]) -> Result<&str, String> {
    std::str::from_utf8(field).map_err(|_| "a member's header is not text".to_owned())
}

/// A decimal field of a header, padded with spaces.
fn number(field: &[u8]) -> Result<usize, String> {
    let written = text(field)?.trim();
    written
        .parse()
        .map_err(|_| format!("a member's header has `{written}` for a length"))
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
