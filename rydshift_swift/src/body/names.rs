//! The names a function's Swift declares, each declared once: a name wanted again is numbered,
//! from the first number its last holder left free.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(crate) struct Names {
    taken: BTreeSet<String>,
    /// For each name declared more than once, the suffix its next holder tries first: every one
    /// below it is taken, as no name is freed.
    next_suffix: BTreeMap<String, u32>,
}

impl Names {
    /// A name for `wanted` that nothing in the function declares yet.
    pub(crate) fn fresh(&mut self, wanted: &str) -> String {
        // Swift reserves `self`, which a method's receiver is named in Rust.
        let wanted = if wanted == "self" { "this" } else { wanted };
        if self.taken.insert(wanted.to_owned()) {
            return wanted.to_owned();
        }
        let mut suffix = self.next_suffix.get(wanted).copied().unwrap_or(1);
        loop {
            let name = format!("{wanted}_{suffix}");
            let following = suffix.saturating_add(1);
            if self.taken.insert(name.clone()) {
                self.next_suffix.insert(wanted.to_owned(), following);
                return name;
            }
            suffix = following;
        }
    }

    /// Keeps `name` from being declared by anything else.
    pub(crate) fn reserve(&mut self, name: &str) {
        self.taken.insert(name.to_owned());
    }
}

#[cfg(test)]
mod tests {
    use super::Names;

    #[test]
    fn a_name_wanted_again_is_numbered_in_order() {
        let mut names = Names::default();
        assert_eq!(names.fresh("value"), "value");
        assert_eq!(names.fresh("value"), "value_1");
        assert_eq!(names.fresh("value"), "value_2");
        assert_eq!(names.fresh("other"), "other");
    }

    #[test]
    fn a_receiver_takes_no_name_swift_reserves() {
        let mut names = Names::default();
        assert_eq!(names.fresh("self"), "this");
        assert_eq!(names.fresh("self"), "this_1");
    }

    #[test]
    fn a_numbered_name_taken_meanwhile_is_passed_over() {
        let mut names = Names::default();
        assert_eq!(names.fresh("value"), "value");
        assert_eq!(names.fresh("value"), "value_1");
        names.reserve("value_2");
        assert_eq!(names.fresh("value_4"), "value_4");
        assert_eq!(names.fresh("value"), "value_3");
        assert_eq!(names.fresh("value"), "value_5");
    }

    #[test]
    fn a_reserved_name_is_not_handed_out() {
        let mut names = Names::default();
        names.reserve("caller");
        assert_eq!(names.fresh("caller"), "caller_1");
    }
}
