//! The functions that cross by an adapter: one that is `async`, or that takes or gives a trait
//! object, an `impl Trait` or a function pointer. The program is analysed with such a function's
//! body replaced by a call of an island function of what crosses, written beside it, whose half in
//! the island calls the function as the crate has it (`docs/whitepaper/generic-islands.md`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::classification::refusals::CannotCross;

/// Where an edit of a source file is.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Place {
    /// At this byte of the file as it is on disk.
    Byte(u64),
    /// After the last line of the file.
    End,
}

/// Source the program is analysed with in place of some of a file's.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SourceEdit {
    pub file: PathBuf,
    pub place: Place,
    /// How many bytes of the file `text` is written over.
    pub removed: u64,
    pub text: String,
}

/// What became of a function that cannot cross as it is.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Adapter {
    /// It is analysed with these edits.
    Written(Vec<SourceEdit>),
    /// What an adapter of it would take or give cannot cross either.
    Refused(CannotCross),
}

/// The adapters of a crate, each by a number of its function that every analysis of the crate
/// gives it, and the code of island values written into a module of the crate other than its
/// root, which names what only that module can.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Adapters {
    functions: BTreeMap<u64, Adapter>,
    placed: Vec<SourceEdit>,
}

/// An edit of a file that is past the file's end, or within a character of it.
#[derive(PartialEq, Eq, Debug)]
pub struct MisplacedEdit {
    pub at: u64,
}

fn length(text: &str) -> u64 {
    u64::try_from(text.len()).unwrap_or(u64::MAX)
}

impl Adapters {
    pub fn insert(&mut self, function: u64, adapter: Adapter) {
        self.functions.insert(function, adapter);
    }

    pub fn get(&self, function: u64) -> Option<&Adapter> {
        self.functions.get(&function)
    }

    /// Whether no function crosses by an adapter.
    pub fn is_empty(&self) -> bool {
        self.functions.is_empty()
    }

    /// Has the crate analysed with `placed`, the code of island values written into modules
    /// other than its root, in place of what it was.
    pub fn place(&mut self, placed: Vec<SourceEdit>) {
        self.placed = placed;
    }

    /// The functions the crate is analysed with an adapter of.
    pub fn written(&self) -> impl Iterator<Item = u64> {
        self.functions
            .iter()
            .filter_map(|(function, adapter)| match adapter {
                Adapter::Written(_) => Some(*function),
                Adapter::Refused(_) => None,
            })
    }

    /// Every edit, of every file.
    fn all(&self) -> impl Iterator<Item = &SourceEdit> {
        self.functions
            .values()
            .filter_map(|adapter| match adapter {
                Adapter::Written(edits) => Some(edits),
                Adapter::Refused(_) => None,
            })
            .flatten()
            .chain(&self.placed)
    }

    /// What each edit writes.
    pub fn texts(&self) -> impl Iterator<Item = &str> {
        self.all().map(|edit| edit.text.as_str())
    }

    /// The edits of `file`, in the order they are made.
    fn edits<'adapters>(&'adapters self, file: &Path) -> Vec<&'adapters SourceEdit> {
        let mut edits: Vec<&SourceEdit> = self.all().filter(|edit| edit.file == file).collect();
        edits.sort_by_key(|edit| edit.place);
        edits
    }

    /// `source`, what `file` holds on disk, as the program is analysed with it.
    pub fn applied(&self, file: &Path, source: String) -> Result<String, MisplacedEdit> {
        let edits = self.edits(file);
        if edits.is_empty() {
            return Ok(source);
        }
        let mut written = String::with_capacity(source.len());
        let mut from = 0_usize;
        let mut after = String::new();
        for edit in edits {
            let Place::Byte(at) = edit.place else {
                after.push('\n');
                after.push_str(&edit.text);
                continue;
            };
            let misplaced = MisplacedEdit { at };
            let start = usize::try_from(at).ok().filter(|start| *start >= from);
            let Some((start, kept)) =
                start.and_then(|start| Some((start, source.get(from..start)?)))
            else {
                return Err(misplaced);
            };
            written.push_str(kept);
            written.push_str(&edit.text);
            let Some(end) = usize::try_from(edit.removed)
                .ok()
                .and_then(|removed| start.checked_add(removed))
                .filter(|end| source.is_char_boundary(*end))
            else {
                return Err(misplaced);
            };
            from = end;
        }
        written.push_str(source.get(from..).unwrap_or_default());
        written.push_str(&after);
        Ok(written)
    }

    /// The byte of `file` as it is on disk that `offset` is of it as the program is analysed with
    /// it. A byte of what an edit writes is the one it is written at.
    pub fn original(&self, file: &Path, offset: u64) -> u64 {
        let mut inserted = 0_u64;
        let mut removed = 0_u64;
        for edit in self.edits(file) {
            let Place::Byte(at) = edit.place else {
                break;
            };
            let start = at.saturating_add(inserted).saturating_sub(removed);
            if offset < start {
                break;
            }
            let text = length(&edit.text);
            if offset < start.saturating_add(text) {
                return at;
            }
            inserted = inserted.saturating_add(text);
            removed = removed.saturating_add(edit.removed);
        }
        offset.saturating_add(removed).saturating_sub(inserted)
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{Adapter, Adapters, MisplacedEdit, Place, SourceEdit};

    fn edit(place: Place, removed: u64, text: &str) -> SourceEdit {
        SourceEdit {
            file: PathBuf::from("a.rs"),
            place,
            removed,
            text: text.to_owned(),
        }
    }

    fn adapters() -> Adapters {
        let mut adapters = Adapters::default();
        adapters.insert(
            2,
            Adapter::Written(vec![
                edit(Place::Byte(9), 0, "<"),
                edit(Place::Byte(2), 3, "PATTERN"),
                edit(Place::End, 0, "mod more {}"),
            ]),
        );
        adapters.insert(1, Adapter::Written(vec![edit(Place::Byte(9), 0, ">>")]));
        adapters
    }

    #[test]
    fn edits_are_made_in_the_order_they_are_in_the_file() {
        assert_eq!(
            adapters().applied(Path::new("a.rs"), "0123456789".to_owned()),
            Ok("01PATTERN5678>><9\nmod more {}".to_owned())
        );
        assert_eq!(
            adapters().applied(Path::new("b.rs"), "0123".to_owned()),
            Ok("0123".to_owned())
        );
    }

    #[test]
    fn an_offset_of_the_edited_file_is_one_of_the_file() {
        let adapters = adapters();
        let original = |offset| adapters.original(Path::new("a.rs"), offset);
        assert_eq!(original(1), 1);
        assert_eq!(original(4), 2);
        assert_eq!(original(9), 5);
        assert_eq!(original(12), 8);
        assert_eq!(original(16), 9);
        assert_eq!(adapters.original(Path::new("b.rs"), 12), 12);
    }

    #[test]
    fn placed_code_is_written_with_the_edits_and_counted_by_their_offsets() {
        let mut adapters = adapters();
        adapters.place(vec![edit(Place::Byte(6), 0, "[]")]);
        assert!(!adapters.is_empty());
        assert_eq!(
            adapters.applied(Path::new("a.rs"), "0123456789".to_owned()),
            Ok("01PATTERN5[]678>><9\nmod more {}".to_owned())
        );
        assert_eq!(adapters.original(Path::new("a.rs"), 11), 6);
        assert_eq!(adapters.original(Path::new("a.rs"), 12), 6);
        assert_eq!(adapters.original(Path::new("a.rs"), 13), 7);
        let mut only_placed = Adapters::default();
        only_placed.place(vec![edit(Place::End, 0, "mod placed {}")]);
        assert!(only_placed.is_empty());
        assert_eq!(
            only_placed.texts().collect::<Vec<_>>(),
            vec!["mod placed {}"]
        );
    }

    #[test]
    fn an_edit_past_the_end_or_over_another_is_misplaced() {
        let mut past = Adapters::default();
        past.insert(1, Adapter::Written(vec![edit(Place::Byte(20), 0, "x")]));
        assert_eq!(
            past.applied(Path::new("a.rs"), "0123".to_owned()),
            Err(MisplacedEdit { at: 20 })
        );
        let mut over = Adapters::default();
        over.insert(
            1,
            Adapter::Written(vec![
                edit(Place::Byte(1), 3, "x"),
                edit(Place::Byte(2), 0, "y"),
            ]),
        );
        assert_eq!(
            over.applied(Path::new("a.rs"), "0123".to_owned()),
            Err(MisplacedEdit { at: 2 })
        );
    }
}
