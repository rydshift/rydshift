//! Reference-counted pointers and interior mutability.

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum CellFunction {
    RcNew,
    RcDeref,
    RcStrongCount,
    RcWeakCount,
    RcDowngrade,
    RcPtrEq,
    WeakNew,
    WeakUpgrade,
    CellNew,
    CellGet,
    CellSet,
    RefCellNew,
    RefCellBorrow,
    RefCellBorrowMut,
    RefCellIntoInner,
    RefCellReplace,
    /// `Rc::get_mut` and `Arc::get_mut`.
    RcGetMut,
    /// `Rc::make_mut` and `Arc::make_mut`: clones the value when it is shared.
    RcMakeMut,
    RcIntoInner,
    /// `Cell::take`, leaving the default behind.
    CellTake,
    RefCellReplaceWith,
    /// `RefCell::take`, leaving the default behind.
    RefCellTake,
    RefMutMap,
    /// `Cell::get_mut`.
    CellGetMut,
    /// `Cell::from_mut`: a cell whose value is the place the `&mut` reaches.
    CellFromMut,
    MutexGetMut,
    RwLockGetMut,
    /// The value behind a `Ref`.
    RefDeref,
    /// The value behind a `RefMut`, read.
    RefMutDeref,
}

impl CellFunction {
    pub fn parse(path: &str) -> Option<Self> {
        match path {
            "alloc::rcs::rc::Rc::new" => Some(Self::RcNew),
            "alloc::rcs::rc::Rc::strong_count" => Some(Self::RcStrongCount),
            "alloc::rcs::rc::Rc::weak_count" => Some(Self::RcWeakCount),
            "alloc::rcs::rc::Rc::downgrade" => Some(Self::RcDowngrade),
            "alloc::rcs::rc::Rc::ptr_eq" => Some(Self::RcPtrEq),
            "alloc::rcs::rc::Weak::new" => Some(Self::WeakNew),
            "alloc::rcs::rc::Weak::upgrade" => Some(Self::WeakUpgrade),
            "core::cell::Cell::new" => Some(Self::CellNew),
            "core::cell::Cell::get" => Some(Self::CellGet),
            "core::cell::Cell::set" => Some(Self::CellSet),
            "core::cell::RefCell::new" => Some(Self::RefCellNew),
            "core::cell::RefCell::borrow" => Some(Self::RefCellBorrow),
            "core::cell::RefCell::borrow_mut" => Some(Self::RefCellBorrowMut),
            "core::cell::RefCell::into_inner" => Some(Self::RefCellIntoInner),
            "core::cell::RefCell::replace" => Some(Self::RefCellReplace),
            "alloc::rcs::rc::Rc::get_mut" | "alloc::rcs::arc::Arc::get_mut" => Some(Self::RcGetMut),
            "alloc::rcs::rc::Rc::make_mut" | "alloc::rcs::arc::Arc::make_mut" => {
                Some(Self::RcMakeMut)
            }
            "alloc::rcs::rc::Rc::into_inner" | "alloc::rcs::arc::Arc::into_inner" => {
                Some(Self::RcIntoInner)
            }
            "core::cell::Cell::take" => Some(Self::CellTake),
            "core::cell::Cell::get_mut" => Some(Self::CellGetMut),
            "core::cell::Cell::from_mut" => Some(Self::CellFromMut),
            "core::cell::RefCell::replace_with" => Some(Self::RefCellReplaceWith),
            "core::cell::RefCell::take" => Some(Self::RefCellTake),
            "core::cell::RefMut::map" => Some(Self::RefMutMap),
            "std::sync::poison::mutex::Mutex::get_mut" => Some(Self::MutexGetMut),
            "std::sync::poison::rwlock::RwLock::get_mut" => Some(Self::RwLockGetMut),
            _ => None,
        }
    }
}
