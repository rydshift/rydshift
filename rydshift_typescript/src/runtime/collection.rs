//! Collection namespace members.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CollectionMethod {
    New,
    From,
    Index,
    IndexBorrowed,
    IndexMut,
    OrInsert,
    OrInsertValue,
    AndModify,
    AndModifyValue,
    OrDefault,
    OrDefaultValue,
    OrInsertWith,
    OrInsertWithValue,
    OrInsertWithKey,
    OrInsertWithKeyValue,
    EntryKey,
    InsertEntry,
    IsOccupied,
    OccupiedGet,
    OccupiedGetMut,
    OccupiedInsert,
    OccupiedRemove,
    OccupiedRemoveEntry,
    VacantIntoKey,
    Iter,
    /// A hash map or set turned into an iterator, which drops the state that made its hashers.
    IntoIter,
    DropVacant,
    /// A B-tree's entries in the order dropping it drops them: node by node, not by key.
    DropOrder,
}

impl CollectionMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::From => "from",
            Self::Index => "index",
            Self::IndexBorrowed => "indexBorrowed",
            Self::IndexMut => "indexMut",
            Self::OrInsert => "orInsert",
            Self::OrInsertValue => "orInsertValue",
            Self::AndModify => "andModify",
            Self::AndModifyValue => "andModifyValue",
            Self::OrDefault => "orDefault",
            Self::OrDefaultValue => "orDefaultValue",
            Self::OrInsertWith => "orInsertWith",
            Self::OrInsertWithValue => "orInsertWithValue",
            Self::OrInsertWithKey => "orInsertWithKey",
            Self::OrInsertWithKeyValue => "orInsertWithKeyValue",
            Self::EntryKey => "entryKey",
            Self::InsertEntry => "insertEntry",
            Self::IsOccupied => "isOccupied",
            Self::OccupiedGet => "occupiedGet",
            Self::OccupiedGetMut => "occupiedGetMut",
            Self::OccupiedInsert => "occupiedInsert",
            Self::OccupiedRemove => "occupiedRemove",
            Self::OccupiedRemoveEntry => "occupiedRemoveEntry",
            Self::VacantIntoKey => "vacantIntoKey",
            Self::Iter => "iter",
            Self::IntoIter => "intoIter",
            Self::DropVacant => "dropVacant",
            Self::DropOrder => "dropOrder",
        }
    }
}
