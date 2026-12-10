//! What a WebAssembly module declares, read from its bytes: what it takes from its host, the
//! functions it exports, and whether it throws. Nothing here trusts a length the bytes give.

use std::fmt;

/// Something an island takes from whatever hosts it, as the island names it.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct HostImport {
    pub module: String,
    pub name: String,
}

/// What a module declares.
#[derive(Default, PartialEq, Eq, Debug)]
pub struct Declarations {
    pub imports: Vec<HostImport>,
    /// The functions the module exports, by name.
    pub exports: Vec<String>,
    /// Whether the module declares an exception tag, which it does when a panic in it
    /// unwinds.
    pub tags: bool,
}

/// Why bytes are not a module this can read.
#[derive(PartialEq, Eq, Debug)]
pub enum Malformed {
    NotAModule,
    /// The bytes end inside what they started.
    Truncated,
    /// A number takes more bytes than any number of the format does.
    Number,
    /// A name is not UTF-8.
    Name,
    /// An import of a kind that is not a function, a table, a memory, a global or a tag.
    ImportKind(u8),
}

impl fmt::Display for Malformed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Malformed::NotAModule => formatter.write_str("it is not a WebAssembly module"),
            Malformed::Truncated => formatter.write_str("it ends in the middle of a section"),
            Malformed::Number => formatter.write_str("a number in it is too long"),
            Malformed::Name => formatter.write_str("a name in it is not UTF-8"),
            Malformed::ImportKind(kind) => write!(formatter, "it imports something of kind {kind}"),
        }
    }
}

const HEADER: &[u8] = b"\0asm\x01\0\0\0";

const IMPORT_SECTION: u8 = 2;
const EXPORT_SECTION: u8 = 7;
const TAG_SECTION: u8 = 13;

const FUNCTION: u8 = 0;
const TABLE: u8 = 1;
const MEMORY: u8 = 2;
const GLOBAL: u8 = 3;
const TAG: u8 = 4;

/// The bytes that open a reference type which names what it refers to after them.
const REFERENCE_PREFIXES: [u8; 2] = [0x63, 0x64];
/// The bit of a limit's flags that says a maximum follows the minimum.
const HAS_MAXIMUM: u64 = 1;
/// A number of the format is at most 64 bits, which is ten bytes of seven bits each.
const LONGEST_NUMBER: u32 = 10;

struct Reader<'bytes> {
    bytes: &'bytes [u8],
}

impl<'bytes> Reader<'bytes> {
    fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    fn byte(&mut self) -> Result<u8, Malformed> {
        let (first, rest) = self.bytes.split_first().ok_or(Malformed::Truncated)?;
        self.bytes = rest;
        Ok(*first)
    }

    fn take(&mut self, length: u64) -> Result<&'bytes [u8], Malformed> {
        let length = usize::try_from(length).ok().ok_or(Malformed::Truncated)?;
        let (taken, rest) = self
            .bytes
            .split_at_checked(length)
            .ok_or(Malformed::Truncated)?;
        self.bytes = rest;
        Ok(taken)
    }

    /// A number in LEB128. A signed one is read the same way when only its length matters.
    fn number(&mut self) -> Result<u64, Malformed> {
        let mut value: u64 = 0;
        for index in 0..LONGEST_NUMBER {
            let byte = self.byte()?;
            let shift = index.checked_mul(7).ok_or(Malformed::Number)?;
            value |= u64::from(byte & 0x7F)
                .checked_shl(shift)
                .ok_or(Malformed::Number)?;
            if byte & 0x80 == 0 {
                return Ok(value);
            }
        }
        Err(Malformed::Number)
    }

    fn name(&mut self) -> Result<String, Malformed> {
        let length = self.number()?;
        let bytes = self.take(length)?;
        std::str::from_utf8(bytes)
            .map(str::to_owned)
            .ok()
            .ok_or(Malformed::Name)
    }

    /// A value type or a reference type, which is one byte unless it names what it refers to.
    fn value_type(&mut self) -> Result<(), Malformed> {
        if REFERENCE_PREFIXES.contains(&self.byte()?) {
            self.number()?;
        }
        Ok(())
    }

    fn limits(&mut self) -> Result<(), Malformed> {
        let flags = self.number()?;
        self.number()?;
        if flags & HAS_MAXIMUM != 0 {
            self.number()?;
        }
        Ok(())
    }

    /// What an import is, which is read only to find where the next import starts.
    fn import_description(&mut self) -> Result<(), Malformed> {
        match self.byte()? {
            FUNCTION => self.number().map(|_| ()),
            TABLE => {
                self.value_type()?;
                self.limits()
            }
            MEMORY => self.limits(),
            GLOBAL => {
                self.value_type()?;
                self.byte().map(|_| ())
            }
            TAG => {
                self.byte()?;
                self.number().map(|_| ())
            }
            other => Err(Malformed::ImportKind(other)),
        }
    }
}

/// What the module in `bytes` declares.
pub fn declarations(bytes: &[u8]) -> Result<Declarations, Malformed> {
    let mut module = Reader {
        bytes: bytes.strip_prefix(HEADER).ok_or(Malformed::NotAModule)?,
    };
    let mut declared = Declarations::default();
    while !module.is_empty() {
        let id = module.byte()?;
        let size = module.number()?;
        let mut section = Reader {
            bytes: module.take(size)?,
        };
        match id {
            IMPORT_SECTION => {
                for _ in 0..section.number()? {
                    let module = section.name()?;
                    let name = section.name()?;
                    section.import_description()?;
                    declared.imports.push(HostImport { module, name });
                }
            }
            EXPORT_SECTION => {
                for _ in 0..section.number()? {
                    let name = section.name()?;
                    let kind = section.byte()?;
                    section.number()?;
                    if kind == FUNCTION {
                        declared.exports.push(name);
                    }
                }
            }
            TAG_SECTION => declared.tags = true,
            _ => {}
        }
    }
    Ok(declared)
}

#[cfg(test)]
mod tests {
    use super::{Declarations, HEADER, HostImport, Malformed, declarations};

    fn named(name: &str) -> Vec<u8> {
        let mut bytes = vec![u8::try_from(name.len()).unwrap_or(u8::MAX)];
        bytes.extend_from_slice(name.as_bytes());
        bytes
    }

    fn section(id: u8, content: &[u8]) -> Vec<u8> {
        let mut bytes = vec![id, u8::try_from(content.len()).unwrap_or(u8::MAX)];
        bytes.extend_from_slice(content);
        bytes
    }

    fn module(sections: &[Vec<u8>]) -> Vec<u8> {
        let mut bytes = HEADER.to_vec();
        for section in sections {
            bytes.extend_from_slice(section);
        }
        bytes
    }

    fn import(module: &str, name: &str, description: &[u8]) -> Vec<u8> {
        let mut bytes = named(module);
        bytes.extend(named(name));
        bytes.extend_from_slice(description);
        bytes
    }

    fn export(name: &str, kind: u8, index: u8) -> Vec<u8> {
        let mut bytes = named(name);
        bytes.extend([kind, index]);
        bytes
    }

    fn host(module: &str, name: &str) -> HostImport {
        HostImport {
            module: module.to_owned(),
            name: name.to_owned(),
        }
    }

    #[test]
    fn an_empty_module_declares_nothing() {
        assert_eq!(declarations(HEADER), Ok(Declarations::default()));
    }

    #[test]
    fn imports_of_every_kind_are_named_and_stepped_over() {
        let mut imports = vec![5];
        imports.extend(import("wasi", "fd_write", &[0, 3]));
        imports.extend(import("env", "table", &[1, 0x70, 1, 2, 9]));
        imports.extend(import("env", "typed", &[1, 0x63, 0x70, 0, 2]));
        imports.extend(import("env", "memory", &[2, 0, 17]));
        imports.extend(import("env", "global", &[3, 0x7F, 1]));
        let declared = declarations(&module(&[section(2, &imports)]));
        assert_eq!(
            declared.map(|declared| declared.imports),
            Ok(vec![
                host("wasi", "fd_write"),
                host("env", "table"),
                host("env", "typed"),
                host("env", "memory"),
                host("env", "global"),
            ])
        );
    }

    #[test]
    fn only_exported_functions_are_exports() {
        let mut exports = vec![3];
        exports.extend(export("memory", 2, 0));
        exports.extend(export("__rydshift_island_4", 0, 12));
        exports.extend(export("_initialize", 0, 1));
        let declared = declarations(&module(&[
            section(1, &[0]),
            section(7, &exports),
            section(0, &named("a custom section")),
        ]));
        assert_eq!(
            declared,
            Ok(Declarations {
                imports: Vec::new(),
                exports: vec!["__rydshift_island_4".to_owned(), "_initialize".to_owned()],
                tags: false,
            })
        );
    }

    #[test]
    fn a_tag_section_is_a_module_that_throws() {
        let declared = declarations(&module(&[section(13, &[1, 0, 0])]));
        assert_eq!(declared.map(|declared| declared.tags), Ok(true));
    }

    #[test]
    fn a_number_of_several_bytes_is_read_whole() {
        // An index of 300 is two bytes.
        let mut exports = vec![1];
        exports.extend(named("far"));
        exports.extend([0, 0xAC, 0x02]);
        let declared = declarations(&module(&[section(7, &exports)]));
        assert_eq!(
            declared.map(|declared| declared.exports),
            Ok(vec!["far".to_owned()])
        );
    }

    #[test]
    fn what_is_not_a_module_is_refused() {
        assert_eq!(declarations(b""), Err(Malformed::NotAModule));
        assert_eq!(declarations(b"\0asm\x02\0\0\0"), Err(Malformed::NotAModule));
        assert_eq!(
            declarations(b"not a module at all"),
            Err(Malformed::NotAModule)
        );
    }

    #[test]
    fn a_length_the_bytes_do_not_have_is_refused() {
        // A section that says it is 200 bytes and has two.
        let mut bytes = HEADER.to_vec();
        bytes.extend([7, 200, 1, 1, 0]);
        assert_eq!(declarations(&bytes), Err(Malformed::Truncated));
        // An export count of a million with nothing behind it.
        let count = [0xC0, 0x84, 0x3D];
        assert_eq!(
            declarations(&module(&[section(7, &count)])),
            Err(Malformed::Truncated)
        );
        // A name longer than its section.
        let mut exports = vec![1, 90];
        exports.extend_from_slice(b"short");
        assert_eq!(
            declarations(&module(&[section(7, &exports)])),
            Err(Malformed::Truncated)
        );
    }

    #[test]
    fn a_number_that_never_ends_and_a_name_that_is_not_text_are_refused() {
        let endless = [0xFF; 11];
        assert_eq!(
            declarations(&module(&[section(7, &endless)])),
            Err(Malformed::Number)
        );
        let mut exports = vec![1, 2, 0xFF, 0xFE];
        exports.extend([0, 0]);
        assert_eq!(
            declarations(&module(&[section(7, &exports)])),
            Err(Malformed::Name)
        );
    }

    #[test]
    fn an_import_of_no_known_kind_is_refused() {
        let mut imports = vec![1];
        imports.extend(import("env", "odd", &[9]));
        assert_eq!(
            declarations(&module(&[section(2, &imports)])),
            Err(Malformed::ImportKind(9))
        );
    }
}
