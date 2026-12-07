//! The paths the code written into an island names the crate's items by. rustc prints an item of
//! the crate by where it is defined, which a module private to its parent hides from the root,
//! and so from code written in another module, even where the item is re-exported past it.

/// Each item of the crate whose definition's path the root cannot follow, as rustc prints it,
/// with a path it can, the longest first.
#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct Renamed(Vec<(String, String)>);

impl Renamed {
    pub fn new(mut pairs: Vec<(String, String)>) -> Renamed {
        // The longest first, so that no path is rewritten where a longer one it begins is.
        pairs.sort_by(|(left, _), (right, _)| right.len().cmp(&left.len()).then(left.cmp(right)));
        Renamed(pairs)
    }

    /// `text` with each item of the crate written by a path the root can follow.
    pub fn applied(&self, text: &str) -> String {
        let mut text = text.to_owned();
        for (defined, path) in &self.0 {
            text = replaced(&text, defined, path);
        }
        text
    }
}

/// `text` with each whole occurrence of the path `from` written as `to`: one not followed by
/// more of an identifier, nor preceded by one or by a path it would end.
fn replaced(text: &str, from: &str, to: &str) -> String {
    let identifier = |character: char| character.is_alphanumeric() || character == '_';
    let mut written = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(from) {
        let (before, found) = rest.split_at(at);
        let after = found.get(from.len()..).unwrap_or_default();
        written.push_str(before);
        let whole = !before.ends_with(identifier)
            && !before.ends_with(':')
            && !after.starts_with(identifier);
        written.push_str(if whole { to } else { from });
        rest = after;
    }
    written.push_str(rest);
    written
}

#[cfg(test)]
mod tests {
    use super::Renamed;

    #[test]
    fn a_path_through_a_private_module_is_written_as_its_re_export() {
        let renamed = Renamed::new(vec![(
            "crate::types::all_configs::AllConfigs".to_owned(),
            "crate::types::AllConfigs".to_owned(),
        )]);
        assert_eq!(
            renamed.applied(
                "type Item = (&'a str, crate::types::all_configs::AllConfigs); \
                 crate::types::all_configs::AllConfigs::new()"
            ),
            "type Item = (&'a str, crate::types::AllConfigs); crate::types::AllConfigs::new()"
        );
    }

    #[test]
    fn only_a_whole_path_is_rewritten() {
        let renamed = Renamed::new(vec![(
            "crate::a::b::C".to_owned(),
            "crate::a::C".to_owned(),
        )]);
        assert_eq!(
            renamed.applied("crate::a::b::Cell ::x::crate::a::b::C crate::a::b::C<u8>"),
            "crate::a::b::Cell ::x::crate::a::b::C crate::a::C<u8>"
        );
    }

    #[test]
    fn the_longest_path_is_rewritten_first() {
        let renamed = Renamed::new(vec![
            ("crate::a::b".to_owned(), "crate::b".to_owned()),
            ("crate::a::b::C".to_owned(), "crate::C".to_owned()),
        ]);
        assert_eq!(
            renamed.applied("crate::a::b::C crate::a::b::D"),
            "crate::C crate::b::D"
        );
    }
}
