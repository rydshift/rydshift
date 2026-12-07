//! Maps of `RandomState` in an island's standard library keep their entries in the order they were
//! inserted, as translated maps of that hasher do, so a map that crosses is the same map on each
//! side: hashbrown's tables gain that order where the map's hasher asks for it, and a
//! `RandomState` the keys an island copies its hasher across by. Every
//! edit keeps the lines it is on, so no panic of either crate moves from where Rust reports it.

use std::hash::{Hash, Hasher};
use std::path::Path;

use super::super::host_errors::{read, replaced, under, write};

/// An edit's file, under hashbrown's source, the text it replaces, which the file holds once,
/// and what it becomes.
type Edit = (&'static str, &'static str, &'static str);

/// The tables in insertion order, which hashbrown's `raw` module holds as a module of its own.
const ORDERED_TABLES: &str = include_str!("ordered.rs.txt");

/// Where each of hashbrown's paths that lays out, clears, copies or places in a table reaches a
/// table in insertion order, and where a map of a hasher that asks for that order is made one.
const EDITS: [Edit; 28] = [
    (
        "raw.rs",
        "use core::ptr::NonNull;\n",
        "use core::ptr::NonNull; use self::ordered::ORDERED;\n",
    ),
    (
        "raw.rs",
        "let option = table_layout.calculate_layout_for(self.num_buckets());",
        "let option = self.layout_of(table_layout);",
    ),
    (
        "raw.rs",
        "let option = Self::TABLE_LAYOUT.calculate_layout_for(self.table.num_buckets());",
        "let option = self.table.layout_of(Self::TABLE_LAYOUT);",
    ),
    (
        "raw.rs",
        "        self.growth_left = bucket_mask_to_capacity(self.bucket_mask);\n",
        "        self.growth_left = bucket_mask_to_capacity(self.bucket_mask) | (self.growth_left & ORDERED); if self.is_ordered() { self.ordered_cleared(); }\n",
    ),
    (
        "raw.rs",
        "self.table.items + self.table.growth_left",
        "self.table.items + (self.table.growth_left & !ORDERED)",
    ),
    (
        "raw.rs",
        "            Self::new_in(self.alloc.clone())\n",
        "            Self { table: RawTableInner { growth_left: self.table.growth_left & ORDERED, ..RawTableInner::NEW }, alloc: self.alloc.clone(), marker: PhantomData }\n",
    ),
    (
        "raw.rs",
        "                Self::new_uninitialized(\n                    self.alloc.clone(),",
        "                Self::new_uninitialized_like(&self.table,\n                    self.alloc.clone(),",
    ),
    (
        "raw.rs",
        "unsafe { new_table.clone_from_spec(self) };",
        "unsafe { new_table.clone_from_spec(self); new_table.table.ordered_copied(&self.table) };",
    ),
    (
        "raw.rs",
        "self_.clone_from_spec(source);",
        "self_.clone_from_spec(source); self_.table.ordered_copied(&source.table);",
    ),
    (
        "raw.rs",
        "        if source.table.is_empty_singleton() {\n            let mut old_inner = mem::replace(&mut self.table, RawTableInner::NEW);",
        "        if source.table.is_empty_singleton() {\n            let mut old_inner = mem::replace(&mut self.table, RawTableInner { growth_left: source.table.growth_left & ORDERED, ..RawTableInner::NEW });",
    ),
    (
        "raw.rs",
        "                        let result = RawTableInner::new_uninitialized(\n                            &self_.alloc,",
        "                        let result = RawTableInner::new_like(&source.table,\n                            &self_.alloc,",
    ),
    (
        "raw.rs",
        "            table: mem::replace(&mut self.table, RawTableInner::NEW),",
        "            table: { let flag = self.table.growth_left & ORDERED; mem::replace(&mut self.table, RawTableInner { growth_left: flag, ..RawTableInner::NEW }) },",
    ),
    (
        "raw.rs",
        "    pub(crate) fn reserve(&mut self, additional: usize, hasher: impl Fn(&T) -> u64) {",
        "    pub(crate) fn reserve(&mut self, additional: usize, hasher: impl Fn(&T) -> u64) { if self.table.is_ordered() { return unsafe { self.ordered_reserve(additional, hasher, Fallibility::Infallible).unwrap_unchecked() }; }",
    ),
    (
        "raw.rs",
        "        if additional > self.table.growth_left {",
        "        if self.table.is_ordered() { return unsafe { self.ordered_reserve(additional, hasher, Fallibility::Fallible) }; } if additional > self.table.growth_left {",
    ),
    (
        "raw.rs",
        "    pub(crate) fn shrink_to(&mut self, min_size: usize, hasher: impl Fn(&T) -> u64) {",
        "    pub(crate) fn shrink_to(&mut self, min_size: usize, hasher: impl Fn(&T) -> u64) { if self.table.is_ordered() { return self.ordered_shrink_to(min_size, hasher); }",
    ),
    (
        "raw.rs",
        "    pub(crate) fn insert(&mut self, hash: u64, value: T, hasher: impl Fn(&T) -> u64) -> Bucket<T> {",
        "    pub(crate) fn insert(&mut self, hash: u64, value: T, hasher: impl Fn(&T) -> u64) -> Bucket<T> { if self.table.is_ordered() { return self.ordered_insert(hash, value, hasher); }",
    ),
    (
        "raw.rs",
        "    pub(crate) unsafe fn insert_no_grow(&mut self, hash: u64, value: T) -> Bucket<T> {",
        "    pub(crate) unsafe fn insert_no_grow(&mut self, hash: u64, value: T) -> Bucket<T> { if self.table.is_ordered() { return unsafe { self.ordered_place(hash, value) }; }",
    ),
    (
        "raw.rs",
        ") -> Result<Bucket<T>, usize> {\n        self.reserve(1, hasher);",
        ") -> Result<Bucket<T>, usize> {\n        self.reserve(1, hasher); if self.table.is_ordered() { return self.ordered_find(hash, eq).ok_or(0); }",
    ),
    (
        "raw.rs",
        "        unsafe { self.insert_tagged_at_index(Tag::full(hash), index, value) }",
        "        if self.table.is_ordered() { return unsafe { self.ordered_place(hash, value) }; } unsafe { self.insert_tagged_at_index(Tag::full(hash), index, value) }",
    ),
    (
        "raw.rs",
        "    pub(crate) fn find(&self, hash: u64, mut eq: impl FnMut(&T) -> bool) -> Option<Bucket<T>> {",
        "    pub(crate) fn find(&self, hash: u64, mut eq: impl FnMut(&T) -> bool) -> Option<Bucket<T>> { if self.table.is_ordered() { return self.ordered_find(hash, eq); }",
    ),
    (
        "raw.rs",
        "            let index = self.bucket_index(item);\n            self.table.erase(index);",
        "            let index = self.bucket_index(item);\n            if self.table.is_ordered() { self.ordered_erase(index); } else { self.table.erase(index); }",
    ),
    (
        "raw.rs",
        "            let old_ctrl = *self.table.ctrl(index);\n            debug_assert!(self.is_bucket_full(index));\n            let old_growth_left = self.table.growth_left;",
        "            if self.table.is_ordered() { return self.ordered_replace_bucket_with(bucket, f); } let old_ctrl = *self.table.ctrl(index);\n            debug_assert!(self.is_bucket_full(index));\n            let old_growth_left = self.table.growth_left;",
    ),
    (
        "map.rs",
        "            table: RawTable::new(),",
        "            table: if <S as crate::InsertionOrdered>::ORDERED { RawTable::ordered_in(Global) } else { RawTable::new() },",
    ),
    (
        "map.rs",
        "            table: RawTable::with_capacity(capacity),",
        "            table: if <S as crate::InsertionOrdered>::ORDERED { RawTable::ordered_with_capacity_in(capacity, Global) } else { RawTable::with_capacity(capacity) },",
    ),
    (
        "map.rs",
        "            table: RawTable::new_in(alloc),",
        "            table: if <S as crate::InsertionOrdered>::ORDERED { RawTable::ordered_in(alloc) } else { RawTable::new_in(alloc) },",
    ),
    (
        "map.rs",
        "            table: RawTable::with_capacity_in(capacity, alloc),",
        "            table: if <S as crate::InsertionOrdered>::ORDERED { RawTable::ordered_with_capacity_in(capacity, alloc) } else { RawTable::with_capacity_in(capacity, alloc) },",
    ),
    (
        "lib.rs",
        "        min_specialization,\n",
        "        specialization,\n",
    ),
    (
        "lib.rs",
        "#![cfg_attr(feature = \"nightly\", expect(internal_features))]",
        "#![cfg_attr(feature = \"nightly\", expect(internal_features, incomplete_features))]",
    ),
];

/// What each of hashbrown's files gains at its end, past every line Rust reports a panic at.
const HASHBROWN_APPENDS: [(&str, &str); 2] = [
    ("raw.rs", "\nmod ordered;\n"),
    (
        "lib.rs",
        "
/// Whether a map built with a hasher keeps its entries in the order they were inserted, which one
/// built with the standard library's `RandomState` does in a rydshift island.
#[doc(hidden)]
pub trait InsertionOrdered {
    const ORDERED: bool;
}

impl<S> InsertionOrdered for S {
    default const ORDERED: bool = false;
}
",
    ),
];

/// What each of the standard library's files gains at its end, by its path under the library.
const STD_APPENDS: [(&[&str], &str); 1] = [(
    &["std", "src", "hash", "random.rs"],
    "
impl RandomState {
    /// The keys the state hashes with, as rydshift's islands copy a map's hasher across.
    #[doc(hidden)]
    #[unstable(feature = \"rydshift_tables\", issue = \"none\")]
    pub fn rydshift_keys(&self) -> (u64, u64) {
        (self.k0, self.k1)
    }

    /// The state that hashes with the keys `k0` and `k1`.
    #[doc(hidden)]
    #[unstable(feature = \"rydshift_tables\", issue = \"none\")]
    pub fn rydshift_from_keys(k0: u64, k1: u64) -> RandomState {
        RandomState { k0, k1 }
    }
}

#[unstable(feature = \"rydshift_tables\", issue = \"none\")]
impl hashbrown::InsertionOrdered for RandomState {
    const ORDERED: bool = true;
}
",
)];

/// Hashes what this module changes into `sources`, which the toolchain's sources are kept by.
pub(super) fn patched(sources: &mut impl Hasher) {
    ORDERED_TABLES.hash(sources);
    EDITS.hash(sources);
    HASHBROWN_APPENDS.hash(sources);
    STD_APPENDS.hash(sources);
}

/// Gives the hashbrown at `hashbrown` and the standard library at `library` tables in insertion
/// order for maps of `RandomState`.
pub(super) fn ordered(library: &Path, hashbrown: &Path) -> Result<(), String> {
    let source = hashbrown.join("src");
    for (file, from, to) in EDITS {
        let path = source.join(file);
        write(&path, &replaced(&read(&path)?, (from, to))?)?;
    }
    for (file, appended) in HASHBROWN_APPENDS {
        let path = source.join(file);
        write(&path, &(read(&path)? + appended))?;
    }
    let raw = source.join("raw");
    std::fs::create_dir_all(&raw)
        .map_err(|error| format!("cannot create {}: {error}", raw.display()))?;
    write(&raw.join("ordered.rs"), ORDERED_TABLES)?;
    for (parts, appended) in STD_APPENDS {
        let path = under(library, parts);
        write(&path, &(read(&path)? + appended))?;
    }
    Ok(())
}
