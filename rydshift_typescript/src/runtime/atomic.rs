//! Atomic runtime member names.

use rydshift_ir::constructor::MemoryOrdering;
use rydshift_ir::std_item::atomic::AtomicMethod;

pub enum AtomicOrderingMember {
    Relaxed,
    Release,
    Acquire,
    AcqRel,
    SeqCst,
}

impl AtomicOrderingMember {
    pub const fn of(ordering: MemoryOrdering) -> Self {
        match ordering {
            MemoryOrdering::Relaxed => Self::Relaxed,
            MemoryOrdering::Release => Self::Release,
            MemoryOrdering::Acquire => Self::Acquire,
            MemoryOrdering::AcqRel => Self::AcqRel,
            MemoryOrdering::SeqCst => Self::SeqCst,
        }
    }

    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Relaxed => "Relaxed",
            Self::Release => "Release",
            Self::Acquire => "Acquire",
            Self::AcqRel => "AcqRel",
            Self::SeqCst => "SeqCst",
        }
    }
}

pub enum AtomicMember {
    New,
    NewBool,
    NewPtr,
    Load,
    Store,
    Swap,
    CompareExchange,
    CompareExchangeWeak,
    FetchAdd,
    FetchSub,
    FetchAnd,
    FetchNand,
    FetchOr,
    FetchXor,
    FetchMax,
    FetchMin,
    FetchNot,
    FetchUpdate,
    Update,
    TryUpdate,
    GetMut,
    IntoInner,
    Fence,
    CompilerFence,
}

impl AtomicMember {
    pub const fn of(method: AtomicMethod) -> Self {
        match method {
            AtomicMethod::New => Self::New,
            AtomicMethod::Load => Self::Load,
            AtomicMethod::Store => Self::Store,
            AtomicMethod::Swap => Self::Swap,
            AtomicMethod::CompareExchange => Self::CompareExchange,
            AtomicMethod::CompareExchangeWeak => Self::CompareExchangeWeak,
            AtomicMethod::FetchAdd => Self::FetchAdd,
            AtomicMethod::FetchSub => Self::FetchSub,
            AtomicMethod::FetchAnd => Self::FetchAnd,
            AtomicMethod::FetchNand => Self::FetchNand,
            AtomicMethod::FetchOr => Self::FetchOr,
            AtomicMethod::FetchXor => Self::FetchXor,
            AtomicMethod::FetchMax => Self::FetchMax,
            AtomicMethod::FetchMin => Self::FetchMin,
            AtomicMethod::FetchNot => Self::FetchNot,
            AtomicMethod::FetchUpdate => Self::FetchUpdate,
            AtomicMethod::Update => Self::Update,
            AtomicMethod::TryUpdate => Self::TryUpdate,
            AtomicMethod::GetMut => Self::GetMut,
            AtomicMethod::IntoInner => Self::IntoInner,
        }
    }

    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::New => "new",
            Self::NewBool => "newBool",
            Self::NewPtr => "newPtr",
            Self::Load => "load",
            Self::Store => "store",
            Self::Swap => "swap",
            Self::CompareExchange => "compareExchange",
            Self::CompareExchangeWeak => "compareExchangeWeak",
            Self::FetchAdd => "fetchAdd",
            Self::FetchSub => "fetchSub",
            Self::FetchAnd => "fetchAnd",
            Self::FetchNand => "fetchNand",
            Self::FetchOr => "fetchOr",
            Self::FetchXor => "fetchXor",
            Self::FetchMax => "fetchMax",
            Self::FetchMin => "fetchMin",
            Self::FetchNot => "fetchNot",
            Self::FetchUpdate => "fetchUpdate",
            Self::Update => "update",
            Self::TryUpdate => "tryUpdate",
            Self::GetMut => "getMut",
            Self::IntoInner => "intoInner",
            Self::Fence => "fence",
            Self::CompilerFence => "compilerFence",
        }
    }
}
