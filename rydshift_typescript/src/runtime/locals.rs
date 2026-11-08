//! Members of the runtime's `LocalKey`, a `thread_local!`.

/// A function of the `LocalKey` namespace. A key of a `Cell` and one of a `RefCell` have a
/// `set`, a `take` and a `replace` each, as Rust's do.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LocalKeyMember {
    New,
    /// The key of a `const { .. }` value with glue.
    NewConstant,
    With,
    TryWith,
    SetCell,
    Get,
    TakeCell,
    ReplaceCell,
    Update,
    SetRefCell,
    TakeRefCell,
    ReplaceRefCell,
    WithBorrow,
    /// `with_borrow_mut` of a value written through a reference object: the closure is handed
    /// the guard, which is that place.
    WithBorrowMut,
    /// `with_borrow_mut` of an object, which is its own mutable borrow.
    WithBorrowMutObject,
}

impl LocalKeyMember {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::NewConstant => "newConstant",
            Self::With => "with",
            Self::TryWith => "tryWith",
            Self::SetCell => "setCell",
            Self::Get => "get",
            Self::TakeCell => "takeCell",
            Self::ReplaceCell => "replaceCell",
            Self::Update => "update",
            Self::SetRefCell => "setRefCell",
            Self::TakeRefCell => "takeRefCell",
            Self::ReplaceRefCell => "replaceRefCell",
            Self::WithBorrow => "withBorrow",
            Self::WithBorrowMut => "withBorrowMut",
            Self::WithBorrowMutObject => "withBorrowMutObject",
        }
    }
}
