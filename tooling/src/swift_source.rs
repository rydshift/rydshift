//! What of Swift source a generated runtime is written from: its code without its comments,
//! blank lines or the spaces that end a line, and the hash of it that says whether what was
//! generated from it is current. A comment edit changes nothing generated code does, so it never
//! makes it stale. The generator's side records the hash and the gate checks it, both through
//! this module.

use std::path::Path;

/// The modules and tests of `mirror/swift` the aborting runtime is written from, and the
/// rewriter's own sources, which decide what it writes.
pub const INPUTS: [&str; 4] = [
    "mirror/swift/Sources/RydshiftMirror",
    "mirror/swift/Sources/RydshiftApple",
    "mirror/swift/Tests/RydshiftMirrorTests",
    "tooling/aborting/Sources",
];

/// Where the hash of the inputs the aborting runtime was written from is kept.
pub const RECORD: &str = "mirror/swift-aborting/sources.hash";

/// The hash of every Swift file under each of `INPUTS` below `root`, by its path and its code.
pub fn inputs_hash(root: &Path) -> Result<String, String> {
    let mut hash = Fnv::new();
    for input in INPUTS {
        let directory = root.join(input);
        let mut files = Vec::new();
        swift_files(&directory, &directory, &mut files)?;
        files.sort();
        for file in files {
            let text = std::fs::read_to_string(directory.join(&file))
                .map_err(|error| format!("cannot read {input}/{file}: {error}"))?;
            hash.write(input.as_bytes());
            hash.write(file.as_bytes());
            hash.write(normalized(&text).as_bytes());
        }
    }
    Ok(format!("{:016x}\n", hash.0))
}

/// The Swift files under `directory`, as paths relative to `base`.
fn swift_files(base: &Path, directory: &Path, found: &mut Vec<String>) -> Result<(), String> {
    let listing = std::fs::read_dir(directory)
        .map_err(|error| format!("cannot list {}: {error}", directory.display()))?;
    for entry in listing {
        let path = entry
            .map_err(|error| format!("cannot list {}: {error}", directory.display()))?
            .path();
        if path.is_dir() {
            swift_files(base, &path, found)?;
        } else if path
            .extension()
            .is_some_and(|extension| extension == "swift")
        {
            let relative = path
                .strip_prefix(base)
                .map_err(|error| format!("{} is outside its directory: {error}", path.display()))?;
            found.push(relative.to_string_lossy().into_owned());
        }
    }
    Ok(())
}

/// `source`'s code: its comments taken out, then each line without its ending spaces, and no
/// line that is blank.
pub fn normalized(source: &str) -> String {
    let characters: Vec<char> = source.chars().collect();
    let mut code = String::with_capacity(source.len());
    let mut lexer = Lexer {
        characters: &characters,
        position: 0,
    };
    lexer.code(&mut code, Until::End);
    code.lines()
        .map(str::trim_end)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Where a stretch of code ends: at the end of the source, or at the `)` that closes the
/// interpolation it is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Until {
    End,
    Interpolation,
}

struct Lexer<'source> {
    characters: &'source [char],
    position: usize,
}

impl Lexer<'_> {
    fn at(&self, offset: usize) -> Option<char> {
        self.characters
            .get(self.position.saturating_add(offset))
            .copied()
    }

    fn take(&mut self, code: &mut String) {
        if let Some(character) = self.at(0) {
            code.push(character);
        }
        self.position = self.position.saturating_add(1);
    }

    fn skip(&mut self, count: usize) {
        self.position = self.position.saturating_add(count);
    }

    /// Code to where `until` says, written to `code` without its comments.
    fn code(&mut self, code: &mut String, until: Until) {
        let mut depth = 0_usize;
        while let Some(character) = self.at(0) {
            match (character, self.at(1)) {
                ('/', Some('/')) => {
                    while self.at(0).is_some_and(|character| character != '\n') {
                        self.skip(1);
                    }
                }
                ('/', Some('*')) => self.block_comment(),
                ('"', _) => self.string(code, 0),
                ('#', Some('#' | '"')) if let Some(hashes) = self.raw_hashes() => {
                    self.string(code, hashes);
                }
                ('(', _) => {
                    depth = depth.saturating_add(1);
                    self.take(code);
                }
                (')', _) if until == Until::Interpolation && depth == 0 => {
                    self.take(code);
                    return;
                }
                (')', _) => {
                    depth = depth.saturating_sub(1);
                    self.take(code);
                }
                _ => self.take(code),
            }
        }
    }

    /// How many `#` open a raw string here, where they do.
    fn raw_hashes(&self) -> Option<usize> {
        let mut count = 0_usize;
        while self.at(count) == Some('#') {
            count = count.saturating_add(1);
        }
        (count > 0 && self.at(count) == Some('"')).then_some(count)
    }

    /// A `/* */` comment, which nests.
    fn block_comment(&mut self) {
        self.skip(2);
        let mut depth = 1_usize;
        while depth > 0 {
            match (self.at(0), self.at(1)) {
                (None, _) => return,
                (Some('/'), Some('*')) => {
                    depth = depth.saturating_add(1);
                    self.skip(2);
                }
                (Some('*'), Some('/')) => {
                    depth = depth.saturating_sub(1);
                    self.skip(2);
                }
                _ => self.skip(1),
            }
        }
    }

    /// A string literal opened by `hashes` `#` then one `"` or three, written to `code` whole:
    /// its escapes, and the code of each interpolation, whose comments are taken out.
    fn string(&mut self, code: &mut String, hashes: usize) {
        for _ in 0..hashes {
            self.take(code);
        }
        let quotes = if self.at(1) == Some('"') && self.at(2) == Some('"') {
            3
        } else {
            1
        };
        for _ in 0..quotes {
            self.take(code);
        }
        while let Some(character) = self.at(0) {
            if character == '\\'
                && (0..hashes).all(|index| self.at(index.saturating_add(1)) == Some('#'))
            {
                for _ in 0..=hashes {
                    self.take(code);
                }
                if self.at(0) == Some('(') {
                    self.take(code);
                    self.code(code, Until::Interpolation);
                } else {
                    self.take(code);
                }
                continue;
            }
            let closes = (0..quotes).all(|index| self.at(index) == Some('"'))
                && (0..hashes).all(|index| self.at(quotes.saturating_add(index)) == Some('#'));
            if closes {
                for _ in 0..quotes.saturating_add(hashes) {
                    self.take(code);
                }
                return;
            }
            self.take(code);
        }
    }
}

/// FNV-1a, 64 bits: stable across runs and machines, which is all a staleness check asks of it.
struct Fnv(u64);

impl Fnv {
    const fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 ^= u64::from(*byte);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
        // A separator, so that two inputs cannot run into each other.
        self.0 ^= 0xff;
        self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
    }
}
