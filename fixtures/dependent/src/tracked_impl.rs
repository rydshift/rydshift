//! A tracked implementation of a dependency trait whose requirement takes no caller location.

use fixtures_dependency_base::{UntrackedName, untracked_name_of};

struct Tracked;

impl UntrackedName for Tracked {
    #[track_caller]
    fn untracked_name(&self) -> u8 {
        panic!("tracked dependency impl")
    }
}

pub fn main() {
    println!("tracked dependency impl shims");
}

pub fn panic_case_direct() {
    let _name = Tracked.untracked_name();
}

pub fn panic_case_through_dependency_bound() {
    let _name = untracked_name_of(&Tracked);
}
