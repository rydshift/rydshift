//! Maps, sets, deques, and heaps.

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CollectionKind {
    HashMap,
    HashSet,
    BTreeMap,
    BTreeSet,
    VecDeque,
    BinaryHeap,
}

/// The functions of maps, sets, deques and heaps that are not one of their own methods: a
/// method of an entry, or a standard trait a collection implements.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CollectionFunction {
    /// `From<[T; N]>`.
    From(CollectionKind),
    /// `IntoIterator` of the collection itself.
    IntoIter(CollectionKind),
    OrInsert(CollectionKind),
    AndModify(CollectionKind),
    OrDefault(CollectionKind),
    OrInsertWith(CollectionKind),
    OrInsertWithKey(CollectionKind),
    /// `Entry::key`.
    EntryKey(CollectionKind),
    InsertEntry(CollectionKind),
    CollectHashMap,
    CollectHashSet,
    CollectBTreeMap,
    CollectBTreeSet,
    ReverseNew,
}

impl CollectionFunction {
    pub fn parse(path: &str) -> Option<Self> {
        use CollectionKind::{BTreeMap, HashMap};
        Some(match path {
            "std::collections::hash::map::Entry::or_insert" => Self::OrInsert(HashMap),
            "std::collections::hash::map::Entry::and_modify" => Self::AndModify(HashMap),
            "std::collections::hash::map::Entry::or_default" => Self::OrDefault(HashMap),
            "std::collections::hash::map::Entry::or_insert_with" => Self::OrInsertWith(HashMap),
            "std::collections::hash::map::Entry::or_insert_with_key" => {
                Self::OrInsertWithKey(HashMap)
            }
            "std::collections::hash::map::Entry::key" => Self::EntryKey(HashMap),
            "std::collections::hash::map::Entry::insert_entry" => Self::InsertEntry(HashMap),
            "alloc::collections::btree::map::entry::Entry::or_insert_with_key" => {
                Self::OrInsertWithKey(BTreeMap)
            }
            "alloc::collections::btree::map::entry::Entry::key" => Self::EntryKey(BTreeMap),
            "alloc::collections::btree::map::entry::Entry::insert_entry" => {
                Self::InsertEntry(BTreeMap)
            }
            "alloc::collections::btree::map::entry::Entry::or_insert" => Self::OrInsert(BTreeMap),
            "alloc::collections::btree::map::entry::Entry::and_modify" => Self::AndModify(BTreeMap),
            "alloc::collections::btree::map::entry::Entry::or_default" => Self::OrDefault(BTreeMap),
            "alloc::collections::btree::map::entry::Entry::or_insert_with" => {
                Self::OrInsertWith(BTreeMap)
            }
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{CollectionFunction, CollectionKind};

    #[test]
    fn parses_collection_functions() {
        assert_eq!(
            CollectionFunction::parse("std::collections::hash::map::Entry::or_insert"),
            Some(CollectionFunction::OrInsert(CollectionKind::HashMap))
        );
        assert_eq!(
            CollectionFunction::parse("std::collections::HashMap::unknown"),
            None
        );
    }
}
