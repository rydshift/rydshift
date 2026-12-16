//! Members of the runtime's shared pointers and cells, and of the guards a `RefCell` hands out.

/// A function of a shared pointer, a cell, a lock or a guard. The namespaces share names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CellMember {
    New,
    Get,
    Set,
    Take,
    IntoInner,
    IntoInnerBoxed,
    StrongCount,
    WeakCount,
    Downgrade,
    PtrEq,
    GetMut,
    GetMutRef,
    MakeMut,
    MakeMutRef,
    Upgrade,
    Borrow,
    BorrowMut,
    Replace,
    ReplaceWith,
    ReplaceWithRef,
    MapObject,
    MapRef,
    MapObjectToRef,
    MapRefToObject,
    DerefMut,
    FromMut,
}

impl CellMember {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Get => "get",
            Self::Set => "set",
            Self::Take => "take",
            Self::IntoInner => "intoInner",
            Self::IntoInnerBoxed => "intoInnerBoxed",
            Self::StrongCount => "strongCount",
            Self::WeakCount => "weakCount",
            Self::Downgrade => "downgrade",
            Self::PtrEq => "ptrEq",
            Self::GetMut => "getMut",
            Self::GetMutRef => "getMutRef",
            Self::MakeMut => "makeMut",
            Self::MakeMutRef => "makeMutRef",
            Self::Upgrade => "upgrade",
            Self::Borrow => "borrow",
            Self::BorrowMut => "borrowMut",
            Self::Replace => "replace",
            Self::ReplaceWith => "replaceWith",
            Self::ReplaceWithRef => "replaceWithRef",
            Self::MapObject => "mapObject",
            Self::MapRef => "mapRef",
            Self::MapObjectToRef => "mapObjectToRef",
            Self::MapRefToObject => "mapRefToObject",
            Self::DerefMut => "derefMut",
            Self::FromMut => "fromMut",
        }
    }
}

/// Members of the runtime's `PeekMut` a call reaches.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PeekMutMember {
    /// `DerefMut`: the guard as the place of the greatest, the rest of the heap set aside.
    Place,
    Pop,
    Refresh,
}

impl PeekMutMember {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Place => "place",
            Self::Pop => "pop",
            Self::Refresh => "refresh",
        }
    }
}

/// Members of a value that gives something back when it is dropped: a borrow guard, and the
/// `drop` of a shared or weak pointer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GuardMember {
    Value,
    Drop,
}

impl GuardMember {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Value => "v",
            Self::Drop => "drop",
        }
    }
}

/// Members of a `Mutex` or an `RwLock`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LockMember {
    ReadValue,
}

impl LockMember {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ReadValue => "readValue",
        }
    }
}

/// A variant of a `TryLockError` the runtime tags with its name.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TryLockVariant {
    /// The variant that holds a `PoisonError`.
    Poisoned,
}

impl TryLockVariant {
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Poisoned => "Poisoned",
        }
    }
}
