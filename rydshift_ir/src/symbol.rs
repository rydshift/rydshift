//! The identities the IR refers to things by, and the table that names them.

/// A crate of the build: rustc's `StableCrateId` of it, which every session that reads the
/// crate gives it, so an id of one crate's IR means the same in every crate that links it.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug,
)]
pub struct CrateKey(pub u64);

/// A module of a crate.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug,
)]
pub struct ModuleId {
    pub krate: CrateKey,
    pub index: usize,
}

/// An item of a crate: a function, a type, a trait, an impl.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug,
)]
pub struct SymbolId {
    pub krate: CrateKey,
    pub index: usize,
}

/// A local variable or parameter of one body.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug,
)]
pub struct LocalId(pub usize);

/// What a `break` or a `continue` of one body leaves: a loop, or a labelled block.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug,
)]
pub struct TargetId(pub usize);

/// A scope within one body at whose end temporaries are dropped.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug,
)]
pub struct ScopeId(pub usize);

/// A position in the source of a crate, opaque to back ends: they hand it back when reporting
/// an error.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpanId {
    pub krate: CrateKey,
    pub index: usize,
}

/// A file a crate's panic locations name, as `Location::file` gives it: an index into
/// `Crate::source_files`.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct SourceFileId(pub u32);

/// What `core::panic::Location` holds.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct PanicLocation {
    pub file: SourceFileId,
    pub line: u32,
    pub column: u32,
}

/// The location a site that may panic reports.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CallerLocation {
    /// This one.
    At(PanicLocation),
    /// The caller's of the `#[track_caller]` function the site is in.
    Inherited,
    /// The location handed to a tracked callable value when it is eventually called.
    Handed,
    /// The line of the impl of the function traits for a borrow, `&F` where `shared` and
    /// `&mut F` otherwise, that forwards the call the enclosing tracked closure is told it is
    /// called through: a borrow of a closure that tracks its caller, which generic code of
    /// another crate's calls through whichever trait it names.
    Forwarded { shared: bool },
    /// A site of the standard library's own, which reports where Rust's does: a check inside the
    /// library that the IR writes in the program, as `NonZero`'s negation calls the integer's.
    Std(StdPanicSite),
    /// A `#[track_caller]` function reified through a shim whose definition Rust reports. A back
    /// end may refuse the shim while retaining its location for one that can express it.
    Unlocated { definition: PanicLocation },
}

/// A panic raised inside the standard library rather than at a tracked caller.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug,
)]
pub enum StdPanicSite {
    Collections(crate::std_sites::CollectionsSite),
    Slices(crate::std_sites::SlicesSite),
    Iterators(crate::std_sites::IteratorsSite),
    Text(crate::std_sites::TextSite),
    Library(crate::std_sites::LibrarySite),
}

/// A position in a source file, kept for a span of another session's crate.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Location {
    pub file: String,
    /// From 1.
    pub line: usize,
    /// From 1, in characters.
    pub column: usize,
}

impl std::fmt::Display for Location {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}:{}:{}", self.file, self.line, self.column)
    }
}

/// Where each span of a crate is in its source, kept for the sessions of the crates that link
/// it: each file is named once, and each span names its file by its place among them, as a
/// crate's spans are hundreds of thousands in a few files.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug, Default)]
pub struct SpanLocations {
    files: Vec<String>,
    positions: Vec<SpanPosition>,
}

/// A file a crate's spans are in, by its place among them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FileOfSpans(usize);

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
struct SpanPosition {
    file: usize,
    line: usize,
    column: usize,
}

impl SpanLocations {
    /// Names a file the crate's spans are in, which `push` refers to by the place this gives.
    pub fn file(&mut self, name: String) -> FileOfSpans {
        self.files.push(name);
        FileOfSpans(self.files.len().saturating_sub(1))
    }

    /// The next span is in `file`, at `line` and `column`.
    pub fn push(&mut self, file: FileOfSpans, line: usize, column: usize) {
        self.positions.push(SpanPosition {
            file: file.0,
            line,
            column,
        });
    }

    /// Where the span at `index` is.
    pub fn get(&self, index: usize) -> Option<Location> {
        let position = self.positions.get(index)?;
        Some(Location {
            file: self.files.get(position.file)?.clone(),
            line: position.line,
            column: position.column,
        })
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Symbol {
    /// The item's Rust name, as written.
    pub name: String,
    pub module: ModuleId,
    pub span: SpanId,
}

/// Every item of a crate and of the crates it links, by `SymbolId`.
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct SymbolTable {
    /// The crate whose items `add` names.
    own: CrateKey,
    crates: std::collections::BTreeMap<CrateKey, Vec<Symbol>>,
}

impl SymbolTable {
    /// A table of the items of `own`, which has none yet.
    pub fn new(own: CrateKey) -> Self {
        SymbolTable {
            own,
            crates: std::collections::BTreeMap::new(),
        }
    }

    /// Names an item of the table's own crate.
    pub fn add(&mut self, symbol: Symbol) -> SymbolId {
        let symbols = self.crates.entry(self.own).or_default();
        symbols.push(symbol);
        SymbolId {
            krate: self.own,
            index: symbols.len().saturating_sub(1),
        }
    }

    /// Takes in the items of a crate the table's crate links, as that crate named them.
    pub fn link(&mut self, krate: CrateKey, symbols: Vec<Symbol>) {
        self.crates.insert(krate, symbols);
    }

    pub fn get(&self, id: SymbolId) -> Option<&Symbol> {
        self.crates.get(&id.krate)?.get(id.index)
    }

    /// Drops the items of every crate the table's crate links.
    pub fn retain_own(&mut self) {
        let own = self.own;
        self.crates.retain(|krate, _| *krate == own);
    }

    /// Whether `id` is an item of the table's own crate.
    pub fn is_own(&self, id: SymbolId) -> bool {
        id.krate == self.own
    }

    /// The items of the table's own crate, in the order they were named.
    pub fn own(&self) -> &[Symbol] {
        self.crates.get(&self.own).map_or(&[], Vec::as_slice)
    }
}

#[cfg(test)]
mod tests {
    use super::{CallerLocation, Location, PanicLocation, SourceFileId, SpanLocations};
    use crate::item::{CallerKind, RequirementCaller};

    #[test]
    fn spans_name_their_file_once_and_read_back_where_they_are() -> Result<(), String> {
        let mut locations = SpanLocations::default();
        let first = locations.file("src/lib.rs".to_owned());
        let second = locations.file("src/other.rs".to_owned());
        locations.push(first, 3, 1);
        locations.push(second, 7, 9);
        locations.push(first, 4, 2);
        let bytes = crate::wire::to_vec(&locations).map_err(|error| error.to_string())?;
        let read: SpanLocations =
            crate::wire::from_slice(&bytes).map_err(|error| error.to_string())?;
        assert_eq!(read, locations);
        assert_eq!(read.files.len(), 2);
        assert_eq!(
            read.get(2),
            Some(Location {
                file: "src/lib.rs".to_owned(),
                line: 4,
                column: 2,
            })
        );
        assert_eq!(
            read.get(1).map(|location| location.to_string()),
            Some("src/other.rs:7:9".to_owned())
        );
        assert_eq!(read.get(3), None);
        Ok(())
    }

    #[test]
    fn panic_locations_round_trip_through_json() -> Result<(), serde_json::Error> {
        let locations = (
            [
                CallerLocation::At(PanicLocation {
                    file: SourceFileId(3),
                    line: 27,
                    column: 9,
                }),
                CallerLocation::Inherited,
            ],
            [
                CallerKind::Own,
                CallerKind::Tracked {
                    definition: PanicLocation {
                        file: SourceFileId(1),
                        line: 4,
                        column: 1,
                    },
                },
            ],
            [RequirementCaller::Own, RequirementCaller::ImplTracked],
        );
        let encoded = serde_json::to_vec(&locations)?;
        let decoded: ([CallerLocation; 2], [CallerKind; 2], [RequirementCaller; 2]) =
            serde_json::from_slice(&encoded)?;
        assert_eq!(decoded, locations);
        Ok(())
    }
}
