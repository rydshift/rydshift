//! Selection for a crate that hosts the island functions of the dependencies it links.

use super::{analysed, enabled, symbols};
use crate::island::classification::{Classification, Hosting};
use crate::island::select::select;

#[test]
fn a_crate_that_links_a_dependency_with_island_functions_has_an_island_of_its_own() {
    let mut hosting = Classification {
        session: analysed(),
        ..Classification::default()
    };
    let alone = select(&hosting, &enabled(), &symbols());
    assert!(alone.build.is_none());
    hosting.session.hosts = Hosting::Dependencies;
    let selection = select(&hosting, &enabled(), &symbols());
    let Some(build) = selection.build else {
        panic!("a crate that hosts its dependencies' island functions has no island");
    };
    // It exports none of its own, and what every export stands on is written into its root.
    assert!(build.exports.is_empty());
    assert!(
        build
            .injections
            .iter()
            .any(|injection| injection.file == std::path::Path::new("lib.rs"))
    );
}
