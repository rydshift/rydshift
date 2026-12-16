//! The trampolines an island calls the program's function pointers through: a function of the
//! island's for each function of the program's of one signature, of which there are as many as
//! the program makes. The analysis of a crate writes where they go; the island's build, which
//! knows every crate of the program, writes them.

use std::collections::BTreeMap;

const OPEN: &str = "/*@rydshift trampolines ";
const COUNT_OPEN: &str = "/*@rydshift trampoline count ";
const CLOSE: &str = "@*/";

/// Where the trampolines of the signature `key` go, among the elements of an array.
pub fn trampolines_marker(key: &str) -> String {
    format!("{OPEN}{key}{CLOSE}")
}

/// Where the number of the trampolines of the signature `key` goes.
pub fn count_marker(key: &str) -> String {
    format!("{COUNT_OPEN}{key}{CLOSE}")
}

/// The name of the trampoline of the signature `key` at `place`.
pub fn trampoline(key: &str, place: u64) -> String {
    format!("trampoline_{key}::<{place}>")
}

/// `source` with each marker written as what it marks, the program making `counts` functions of
/// each signature: none where it makes none.
pub fn expanded(source: &str, counts: &BTreeMap<String, u64>) -> String {
    let counted = |key: &str| counts.get(key).copied().unwrap_or(0);
    let mut written = String::with_capacity(source.len());
    let mut rest = source;
    loop {
        let next = [(OPEN, false), (COUNT_OPEN, true)]
            .into_iter()
            .filter_map(|(open, is_count)| rest.find(open).map(|at| (at, open, is_count)))
            .min_by_key(|(at, _, _)| *at);
        let Some((at, open, is_count)) = next else {
            written.push_str(rest);
            return written;
        };
        let (before, marked) = rest.split_at(at);
        let Some((key, after)) = marked
            .strip_prefix(open)
            .and_then(|inside| inside.split_once(CLOSE))
        else {
            written.push_str(rest);
            return written;
        };
        written.push_str(before);
        if is_count {
            written.push_str(&counted(key).to_string());
        } else {
            let each: Vec<String> = (0..counted(key))
                .map(|place| trampoline(key, place))
                .collect();
            written.push_str(&each.join(", "));
        }
        rest = after;
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{count_marker, expanded, trampolines_marker};

    #[test]
    fn each_marker_is_written_as_the_trampolines_the_program_needs() {
        let source = format!(
            "fn t() -> [fn(); {}] {{ [{}] }}",
            count_marker("ab"),
            trampolines_marker("ab")
        );
        let counts = BTreeMap::from([("ab".to_owned(), 3)]);
        assert_eq!(
            expanded(&source, &counts),
            "fn t() -> [fn(); 3] { [trampoline_ab::<0>, trampoline_ab::<1>, trampoline_ab::<2>] }"
        );
    }

    #[test]
    fn a_signature_the_program_makes_no_function_of_has_no_trampoline() {
        let source = format!(
            "[fn(); {}] = [{}]",
            count_marker("cd"),
            trampolines_marker("cd")
        );
        assert_eq!(expanded(&source, &BTreeMap::new()), "[fn(); 0] = []");
    }
}
