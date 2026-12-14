//! The hash tables of an island's standard library, which the island's toolchain changes so a map
//! in an island is laid out and ordered as a translated map is: `group.rs` reads control bytes in
//! the group of the target the program was compiled for, `ordered.rs` keeps the entries of a map of
//! `RandomState` in the order they were inserted, and `carried.rs` lets the codec of what crosses
//! read and make a collection as it is laid out.

use std::hash::{Hash, Hasher};
use std::path::Path;

use super::{unchecked, vendored};

mod carried;
mod group;
mod ordered;

pub(super) use group::{GROUP_CFG, group_cfg, host_group};

/// The configuration an island's crates are compiled with where their standard library is this
/// one, and the feature its methods for them are unstable under.
pub(in crate::driver::island) const TABLES: &str = "rydshift_tables";

/// Hashes what this module changes into `sources`, which the toolchain's sources are kept by.
pub(super) fn patched(sources: &mut impl Hasher) {
    group::PATCHED.hash(sources);
    ordered::patched(sources);
    carried::patched(sources);
}

/// Changes the hash tables of `library`, the standard library's source, and the hashbrown it
/// vendors.
pub(super) fn tabled(library: &Path) -> Result<(), String> {
    let hashbrown = vendored(library, "hashbrown")?;
    group::grouped(&hashbrown)?;
    ordered::ordered(&hashbrown)?;
    carried::carried(library, &hashbrown)?;
    unchecked(&hashbrown)
}
