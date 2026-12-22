//! A type as code written into the crate names it: rustc prints a trait object whose region it
//! shows in parentheses, as `Rc<(dyn Shape + 'static)>`, which a generic argument needs none of
//! and rustc's `unused_parens` warns of in the crate; and an atomic as the unstable
//! `Atomic<usize>` its stable name `AtomicUsize` is an alias of.

/// The integers and `bool` each of whose atomics has a stable name of its own.
const ATOMIC_NAMES: [(&str, &str); 13] = [
    ("bool", "AtomicBool"),
    ("i8", "AtomicI8"),
    ("i16", "AtomicI16"),
    ("i32", "AtomicI32"),
    ("i64", "AtomicI64"),
    ("i128", "AtomicI128"),
    ("isize", "AtomicIsize"),
    ("u8", "AtomicU8"),
    ("u16", "AtomicU16"),
    ("u32", "AtomicU32"),
    ("u64", "AtomicU64"),
    ("u128", "AtomicU128"),
    ("usize", "AtomicUsize"),
];

/// `printed` with each `sync::atomic::Atomic<T>` written as its stable alias: `AtomicUsize` of a
/// `usize`, `AtomicPtr<T>` of a `*mut T`.
pub(super) fn aliased_atomics(printed: &str) -> String {
    const GENERIC: &str = "::sync::atomic::Atomic<";
    let mut written = String::with_capacity(printed.len());
    let mut rest = printed;
    while let Some(found) = rest.find(GENERIC) {
        let (before, from) = rest.split_at(found);
        written.push_str(before);
        let opened = from.get(GENERIC.len()..).unwrap_or_default();
        let Some(length) = argument_length(opened) else {
            written.push_str(from);
            return written;
        };
        let argument = opened.get(..length).unwrap_or_default();
        let after = opened.get(length.saturating_add(1)..).unwrap_or_default();
        let named = ATOMIC_NAMES
            .iter()
            .find(|(primitive, _)| *primitive == argument.trim())
            .map(|(_, name)| (*name).to_owned())
            .or_else(|| {
                argument
                    .trim()
                    .strip_prefix("*mut ")
                    .map(|pointee| format!("AtomicPtr<{pointee}>"))
            });
        match named {
            Some(named) => {
                written.push_str("::sync::atomic::");
                written.push_str(&named);
            }
            None => {
                written.push_str(GENERIC);
                written.push_str(argument);
                written.push('>');
            }
        }
        rest = after;
    }
    written.push_str(rest);
    written
}

/// The length of the generic argument `opened` begins with, up to the `>` that closes it.
fn argument_length(opened: &str) -> Option<usize> {
    let mut depth = 0_usize;
    let mut previous = None;
    for (index, character) in opened.char_indices() {
        match character {
            '<' | '(' | '[' => depth = depth.saturating_add(1),
            '>' if previous == Some('-') => {}
            '>' if depth == 0 => return Some(index),
            '>' | ')' | ']' => depth = depth.saturating_sub(1),
            _ => {}
        }
        previous = Some(character);
    }
    None
}

/// `printed` without the parentheses around a trait object that is a whole generic argument.
pub(super) fn unparenthesised(printed: &str) -> String {
    let characters: Vec<char> = printed.chars().collect();
    let mut dropped = vec![false; characters.len()];
    // The kind of each bracket open at a position, innermost last.
    let mut open: Vec<(char, usize)> = Vec::new();
    let mut previous: Option<char> = None;
    for (position, character) in characters.iter().copied().enumerate() {
        match character {
            // The `>` of `->` closes nothing.
            '>' if previous == Some('-') => {}
            '<' | '(' | '[' => open.push((character, position)),
            '>' | ')' | ']' => {
                let Some((kind, start)) = open.pop() else {
                    continue;
                };
                if kind == '(' && wraps_argument(&characters, start, position, &open) {
                    for index in [start, position] {
                        if let Some(drop) = dropped.get_mut(index) {
                            *drop = true;
                        }
                    }
                }
            }
            _ => {}
        }
        if !character.is_whitespace() {
            previous = Some(character);
        }
    }
    characters
        .into_iter()
        .zip(dropped)
        .filter(|(_, dropped)| !dropped)
        .map(|(character, _)| character)
        .collect()
}

/// Whether the parentheses at `start` and `end` hold a trait object that is a whole argument of
/// the generic arguments `open` is innermost in.
fn wraps_argument(characters: &[char], start: usize, end: usize, open: &[(char, usize)]) -> bool {
    let inner: String = characters
        .get(start.saturating_add(1)..end)
        .unwrap_or_default()
        .iter()
        .collect();
    let before = characters
        .get(..start)
        .unwrap_or_default()
        .iter()
        .rev()
        .find(|character| !character.is_whitespace());
    let after = characters
        .get(end.saturating_add(1)..)
        .unwrap_or_default()
        .iter()
        .find(|character| !character.is_whitespace());
    matches!(open.last(), Some(('<', _)))
        && inner.starts_with("dyn ")
        && matches!(before, Some('<' | ','))
        && matches!(after, Some('>' | ','))
}

#[cfg(test)]
mod tests {
    use super::{aliased_atomics, unparenthesised};

    #[test]
    fn an_atomic_is_written_by_its_stable_name() {
        assert_eq!(
            aliased_atomics(
                "&'b std::sync::atomic::Atomic<usize>, core::sync::atomic::Atomic<bool>"
            ),
            "&'b std::sync::atomic::AtomicUsize, core::sync::atomic::AtomicBool"
        );
        assert_eq!(
            aliased_atomics("Arc<std::sync::atomic::Atomic<*mut Vec<u8>>>"),
            "Arc<std::sync::atomic::AtomicPtr<Vec<u8>>>"
        );
        assert_eq!(aliased_atomics("Mutex<Vec<u8>>"), "Mutex<Vec<u8>>");
    }

    #[test]
    fn a_trait_object_that_is_a_generic_argument_loses_its_parentheses() {
        assert_eq!(
            unparenthesised("std::rc::Rc<(dyn crate::Shape + 'static)>"),
            "std::rc::Rc<dyn crate::Shape + 'static>"
        );
        assert_eq!(
            unparenthesised("Map<u32, (dyn Fn(u32) -> u32 + 'static), (dyn Any + Send)>"),
            "Map<u32, dyn Fn(u32) -> u32 + 'static, dyn Any + Send>"
        );
    }

    #[test]
    fn parentheses_a_trait_object_needs_stay() {
        for kept in [
            "&'a (dyn Shape + 'static)",
            "*const (dyn Shape + 'static)",
            "Box<&(dyn Shape + 'static)>",
            "(u32, (dyn Shape + 'static))",
            "Box<dyn Fn((u32, u8)) -> u32>",
            "fn((u32, u8)) -> Rc<u32>",
        ] {
            assert_eq!(unparenthesised(kept), kept);
        }
    }
}
