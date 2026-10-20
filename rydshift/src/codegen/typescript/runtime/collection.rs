//! Collection namespace members.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CollectionMethod {
    New,
    From,
    Index,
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
    Iter,
    DropVacant,
}

impl CollectionMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::From => "from",
            Self::Index => "index",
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
            Self::Iter => "iter",
            Self::DropVacant => "dropVacant",
        }
    }
}
