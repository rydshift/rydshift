//! What an island's standard library gains so a collection crosses as it is laid out: a hash
//! table bucket by bucket, a B-tree node by node, a deque with where it begins in its buffer, a
//! `RandomState` by its keys and an inclusive range with whether it ran out. The copy made on the other side from those grows, iterates and
//! compares as the one it is of does, and no key is hashed or compared to make it.

use std::hash::{Hash, Hasher};
use std::path::Path;

use super::super::host_errors::{read, under, write};

/// What hashbrown's table gains, a module of the one that keeps tables in insertion order.
const TABLE: &str = include_str!("carried/hashbrown.rs.txt");

/// What each of the standard library's files gains at its end, past every line Rust reports a
/// panic at, by its path under the library.
const APPENDS: [(&[&str], &str); 7] = [
    (
        &["std", "src", "hash", "random.rs"],
        include_str!("carried/random_state.rs.txt"),
    ),
    (
        &["std", "src", "collections", "hash", "map.rs"],
        include_str!("carried/hash_map.rs.txt"),
    ),
    (
        &["std", "src", "collections", "hash", "set.rs"],
        include_str!("carried/hash_set.rs.txt"),
    ),
    (
        &["alloc", "src", "collections", "btree", "map.rs"],
        include_str!("carried/btree_map.rs.txt"),
    ),
    (
        &["alloc", "src", "collections", "btree", "set.rs"],
        include_str!("carried/btree_set.rs.txt"),
    ),
    (
        &["alloc", "src", "collections", "vec_deque", "mod.rs"],
        include_str!("carried/vec_deque.rs.txt"),
    ),
    (
        &["core", "src", "ops", "range.rs"],
        include_str!("carried/range.rs.txt"),
    ),
];

/// Hashes what this module changes into `sources`, which the toolchain's sources are kept by.
pub(super) fn patched(sources: &mut impl Hasher) {
    TABLE.hash(sources);
    APPENDS.hash(sources);
}

/// Gives the hashbrown at `hashbrown`, whose tables may be in insertion order, and the standard
/// library at `library` what its collections cross by.
pub(super) fn carried(library: &Path, hashbrown: &Path) -> Result<(), String> {
    let ordered = under(hashbrown, &["src", "raw", "ordered"]);
    std::fs::create_dir_all(&ordered)
        .map_err(|error| format!("cannot create {}: {error}", ordered.display()))?;
    write(&ordered.join("carried.rs"), TABLE)?;
    for (parts, appended) in APPENDS {
        let path = under(library, parts);
        write(&path, &(read(&path)? + appended))?;
    }
    Ok(())
}
