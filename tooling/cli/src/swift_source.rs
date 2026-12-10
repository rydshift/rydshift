//! What the aborting runtime is written from, and whether it is current: the code of Swift source
//! without its comments, blank lines or the spaces that end a line, and the hash of it. A comment
//! edit changes nothing generated code does, so it never makes it stale. The generator's side
//! records the hash and the gate checks it, both through this module.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// What the generator writes on its own, as the tests are no part of what a program links.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    /// The modules a program links.
    Runtime,
    /// The runtime's tests, as the aborting runtime runs them.
    Tests,
}

impl Part {
    /// Every part, in the order they are written: the tests are settled against the runtime.
    pub const ALL: [Part; 2] = [Part::Runtime, Part::Tests];

    /// The name the rewriter takes it by.
    pub const fn name(self) -> &'static str {
        match self {
            Part::Runtime => "runtime",
            Part::Tests => "tests",
        }
    }

    /// The directories it is written from, the rewriter's own sources among them.
    const fn sources(self) -> &'static [&'static str] {
        match self {
            Part::Runtime => &[
                "tooling/aborting/Sources",
                "mirror/swift/Sources/RydshiftMirror",
                "mirror/swift/Sources/RydshiftApple",
            ],
            Part::Tests => &[
                "tooling/aborting/Sources",
                "mirror/swift-aborting/Sources/RydshiftMirror",
                "mirror/swift/Tests/RydshiftMirrorTests",
            ],
        }
    }

    /// The directories it is written to: what a run stopped partway left, or a hand changed, is
    /// not current.
    const fn outputs(self) -> &'static [&'static str] {
        match self {
            Part::Runtime => &[
                "mirror/swift-aborting/Sources/RydshiftMirror",
                "mirror/swift-aborting/Sources/RydshiftApple",
            ],
            Part::Tests => &["mirror/swift-aborting/Tests/RydshiftMirrorTests"],
        }
    }

    /// Where the hash of it, as it was last written, is kept.
    pub fn record(self, root: &Path) -> PathBuf {
        root.join(format!("mirror/swift-aborting/{}.hash", self.name()))
    }

    /// Whether it is as it was last written, from what it was written from.
    pub fn is_current(self, root: &Path) -> Result<bool, String> {
        let record = self.record(root);
        match std::fs::read_to_string(&record) {
            Ok(recorded) => Ok(recorded == self.hash(root)?),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
            Err(error) => Err(format!("cannot read {}: {error}", record.display())),
        }
    }

    /// The hash of every Swift file of its directories below `root`, by its path and its code.
    pub fn hash(self, root: &Path) -> Result<String, String> {
        self.written_hash(root, self.sources_hash(root)?)
    }

    /// The hash of what it is written from, taken before the rewriter reads it: an edit made
    /// while the rewriter runs then leaves it stale.
    pub fn sources_hash(self, root: &Path) -> Result<SourcesHash, String> {
        let mut hash = Fnv::new();
        hash_directories(&mut hash, root, self.sources())?;
        Ok(SourcesHash(hash))
    }

    /// The hash recorded for it: `sources`, then what it was written to as it now is.
    pub fn written_hash(self, root: &Path, sources: SourcesHash) -> Result<String, String> {
        let SourcesHash(mut hash) = sources;
        hash_directories(&mut hash, root, self.outputs())?;
        Ok(format!("{:016x}\n", hash.0))
    }

    /// Hash of the rewriter's own sources (`tooling/aborting/Sources`).
    pub fn rewriter_hash(root: &Path) -> Result<String, String> {
        let mut hash = Fnv::new();
        hash_directories(&mut hash, root, &["tooling/aborting/Sources"])?;
        Ok(format!("{:016x}", hash.0))
    }

    /// Per-file normalized hashes of the Swift files in `self`'s source input directories, keyed
    /// by `<module>/<relative>` for `Runtime` and `<relative>` for `Tests`.
    pub fn input_file_hashes(self, root: &Path) -> Result<BTreeMap<String, String>, String> {
        hashed(self.input_paths(root)?)
    }

    /// Per-file normalized hashes of the Swift files in `self`'s output directories, keyed
    /// identically to `input_file_hashes`.
    pub fn output_file_hashes(self, root: &Path) -> Result<BTreeMap<String, String>, String> {
        hashed(self.output_paths(root)?)
    }

    /// The Swift files `self` is written from, keyed as `input_file_hashes` keys them.
    pub fn input_paths(self, root: &Path) -> Result<BTreeMap<String, PathBuf>, String> {
        file_paths(root, self.directories(Side::Input))
    }

    /// The Swift files `self` writes, keyed as `output_file_hashes` keys them.
    pub fn output_paths(self, root: &Path) -> Result<BTreeMap<String, PathBuf>, String> {
        file_paths(root, self.directories(Side::Output))
    }

    fn directories(self, side: Side) -> &'static [(&'static str, &'static str)] {
        match (self, side) {
            (Part::Runtime, Side::Input) => &[
                ("RydshiftMirror", "mirror/swift/Sources/RydshiftMirror"),
                ("RydshiftApple", "mirror/swift/Sources/RydshiftApple"),
            ],
            (Part::Runtime, Side::Output) => &[
                (
                    "RydshiftMirror",
                    "mirror/swift-aborting/Sources/RydshiftMirror",
                ),
                (
                    "RydshiftApple",
                    "mirror/swift-aborting/Sources/RydshiftApple",
                ),
            ],
            (Part::Tests, Side::Input) => &[("", "mirror/swift/Tests/RydshiftMirrorTests")],
            (Part::Tests, Side::Output) => {
                &[("", "mirror/swift-aborting/Tests/RydshiftMirrorTests")]
            }
        }
    }
}

/// Which tree of a part: what it is written from, or what it writes.
enum Side {
    Input,
    Output,
}

fn hashed(paths: BTreeMap<String, PathBuf>) -> Result<BTreeMap<String, String>, String> {
    let mut hashes = BTreeMap::new();
    for (key, path) in paths {
        let text = std::fs::read_to_string(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        let mut hash = Fnv::new();
        hash.write(normalized(&text).as_bytes());
        hashes.insert(key, format!("{:016x}", hash.0));
    }
    Ok(hashes)
}

fn file_paths(
    root: &Path,
    directories: &[(&str, &str)],
) -> Result<BTreeMap<String, PathBuf>, String> {
    let mut paths = BTreeMap::new();
    for (prefix, directory_name) in directories {
        let directory = root.join(directory_name);
        if !directory.exists() {
            continue;
        }
        let mut files = Vec::new();
        swift_files(&directory, &directory, &mut files)?;
        files.sort();
        for file in files {
            let path = directory.join(&file);
            let key = if prefix.is_empty() {
                file
            } else {
                format!("{prefix}/{file}")
            };
            paths.insert(key, path);
        }
    }
    Ok(paths)
}

/// The hash of what a part is written from.
pub struct SourcesHash(Fnv);

/// Adds every Swift file of `directories` below `root` to `hash`, by its path and its code.
fn hash_directories(hash: &mut Fnv, root: &Path, directories: &[&str]) -> Result<(), String> {
    for name in directories {
        let directory = root.join(name);
        let mut files = Vec::new();
        if directory.exists() {
            swift_files(&directory, &directory, &mut files)?;
        }
        files.sort();
        for file in files {
            let text = std::fs::read_to_string(directory.join(&file))
                .map_err(|error| format!("cannot read {name}/{file}: {error}"))?;
            hash.write(name.as_bytes());
            hash.write(file.as_bytes());
            hash.write(normalized(&text).as_bytes());
        }
    }
    Ok(())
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
