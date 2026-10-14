//! Reference-counted pointers and interior mutability.

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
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
    MutexGetMut,
    /// The value behind a `Ref`.
    RefDeref,
    /// The value behind a `RefMut`, read.
    RefMutDeref,
}

impl CellFunction {
    pub fn parse(path: &str) -> Option<Self> {
        match path {
            "alloc::rc::Rc::new" => Some(Self::RcNew),
            "alloc::rc::Rc::strong_count" => Some(Self::RcStrongCount),
            "alloc::rc::Rc::weak_count" => Some(Self::RcWeakCount),
            "alloc::rc::Rc::downgrade" => Some(Self::RcDowngrade),
            "alloc::rc::Rc::ptr_eq" => Some(Self::RcPtrEq),
            "alloc::rc::Weak::new" => Some(Self::WeakNew),
            "alloc::rc::Weak::upgrade" => Some(Self::WeakUpgrade),
            "core::cell::Cell::new" => Some(Self::CellNew),
            "core::cell::Cell::get" => Some(Self::CellGet),
            "core::cell::Cell::set" => Some(Self::CellSet),
            "core::cell::RefCell::new" => Some(Self::RefCellNew),
            "core::cell::RefCell::borrow" => Some(Self::RefCellBorrow),
            "core::cell::RefCell::borrow_mut" => Some(Self::RefCellBorrowMut),
            "core::cell::RefCell::into_inner" => Some(Self::RefCellIntoInner),
            "core::cell::RefCell::replace" => Some(Self::RefCellReplace),
            "alloc::rc::Rc::get_mut" | "alloc::sync::Arc::get_mut" => Some(Self::RcGetMut),
            "alloc::rc::Rc::make_mut" | "alloc::sync::Arc::make_mut" => Some(Self::RcMakeMut),
            "alloc::rc::Rc::into_inner" | "alloc::sync::Arc::into_inner" => Some(Self::RcIntoInner),
            "core::cell::Cell::take" => Some(Self::CellTake),
            "core::cell::RefCell::replace_with" => Some(Self::RefCellReplaceWith),
            "core::cell::RefCell::take" => Some(Self::RefCellTake),
            "core::cell::RefMut::map" => Some(Self::RefMutMap),
            "std::sync::poison::mutex::Mutex::get_mut" => Some(Self::MutexGetMut),
            _ => None,
        }
    }
}
