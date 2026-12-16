//! The lifetimes of a type as written: found and renamed as whole names.

/// Whether `text`, a type as written, names the lifetime `lifetime`.
pub(super) fn names_lifetime(text: &str, lifetime: &str) -> bool {
    with_lifetime(text, lifetime, "") != text
}

/// `text`, a type as written, with each mention of the lifetime `from` written as `to`.
pub(super) fn with_lifetime(text: &str, from: &str, to: &str) -> String {
    let mut written = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(from) {
        let (before, found) = rest.split_at(at);
        let after = found.get(from.len()..).unwrap_or_default();
        let whole = !after
            .chars()
            .next()
            .is_some_and(|next| next.is_alphanumeric() || next == '_');
        written.push_str(before);
        written.push_str(if whole { to } else { from });
        rest = after;
    }
    written.push_str(rest);
    written
}

#[cfg(test)]
mod tests {
    use super::{names_lifetime, with_lifetime};

    #[test]
    fn a_lifetime_is_found_and_written_as_a_whole_name() {
        let text = "core::option::Option<&'__rydshift0 (dyn Error + 'static)>";
        assert!(names_lifetime(text, "'__rydshift0"));
        assert!(!names_lifetime(text, "'__rydshift"));
        assert_eq!(
            with_lifetime(text, "'__rydshift0", "'static"),
            "core::option::Option<&'static (dyn Error + 'static)>"
        );
        assert_eq!(with_lifetime("&'b Ref<'bc>", "'b", "'a"), "&'a Ref<'bc>");
    }
}
