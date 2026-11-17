//! What Rust can do that an output language may have no exact form for.

use super::symbol::SpanId;

/// A construct that is more than values, references and calls: memory as bytes, a layout, or
/// code that is not Rust. A back end says which of these it expresses; what it does not is
/// set aside for an island, or rejected.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug,
)]
pub enum Need {
    RawPointer,
    Union,
    ForeignItem,
    LayoutQuery,
    Transmute,
    InlineAssembly,
    Simd,
    /// Threads of the program, and what blocks one: `std::thread`, the channels of
    /// `std::sync::mpsc`, `Condvar` and `Barrier`.
    Threads,
    /// A call through a bound of a provided method of an iterator trait, which an impl of the
    /// program's the call reaches at an instance of the code it is written in writes its own of:
    /// what the back end hands generic code of the impl must carry that method.
    ProvidedOverride(OverriddenMethod),
}

/// A provided method of `Iterator`, `DoubleEndedIterator` or `ExactSizeIterator`, which an impl
/// may write its own of.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug,
)]
pub enum OverriddenMethod {
    SizeHint,
    Count,
    Last,
    Nth,
    Fold,
    TryFold,
    ForEach,
    Any,
    All,
    Find,
    FindMap,
    Position,
    Rposition,
    Reduce,
    MaxBy,
    MinBy,
    Rfind,
    NthBack,
    Rfold,
    TryRfold,
    Len,
    /// Any other, such as `max`, `sum`, `cmp` or `collect`, which takes the records of bounds of
    /// its own or makes an adapter.
    Other,
}

impl OverriddenMethod {
    /// Every one a back end's record of an impl may carry.
    pub const CARRIABLE: [OverriddenMethod; 21] = [
        OverriddenMethod::SizeHint,
        OverriddenMethod::Count,
        OverriddenMethod::Last,
        OverriddenMethod::Nth,
        OverriddenMethod::Fold,
        OverriddenMethod::TryFold,
        OverriddenMethod::ForEach,
        OverriddenMethod::Any,
        OverriddenMethod::All,
        OverriddenMethod::Find,
        OverriddenMethod::FindMap,
        OverriddenMethod::Position,
        OverriddenMethod::Rposition,
        OverriddenMethod::Reduce,
        OverriddenMethod::MaxBy,
        OverriddenMethod::MinBy,
        OverriddenMethod::Rfind,
        OverriddenMethod::NthBack,
        OverriddenMethod::Rfold,
        OverriddenMethod::TryRfold,
        OverriddenMethod::Len,
    ];

    /// The method's name in Rust.
    pub const fn rust_name(self) -> &'static str {
        match self {
            OverriddenMethod::SizeHint => "size_hint",
            OverriddenMethod::Count => "count",
            OverriddenMethod::Last => "last",
            OverriddenMethod::Nth => "nth",
            OverriddenMethod::Fold => "fold",
            OverriddenMethod::TryFold => "try_fold",
            OverriddenMethod::ForEach => "for_each",
            OverriddenMethod::Any => "any",
            OverriddenMethod::All => "all",
            OverriddenMethod::Find => "find",
            OverriddenMethod::FindMap => "find_map",
            OverriddenMethod::Position => "position",
            OverriddenMethod::Rposition => "rposition",
            OverriddenMethod::Reduce => "reduce",
            OverriddenMethod::MaxBy => "max_by",
            OverriddenMethod::MinBy => "min_by",
            OverriddenMethod::Rfind => "rfind",
            OverriddenMethod::NthBack => "nth_back",
            OverriddenMethod::Rfold => "rfold",
            OverriddenMethod::TryRfold => "try_rfold",
            OverriddenMethod::Len => "len",
            OverriddenMethod::Other => "a provided method",
        }
    }

    /// The provided method of an iterator trait named `name`.
    pub fn named(name: &str) -> OverriddenMethod {
        OverriddenMethod::CARRIABLE
            .into_iter()
            .find(|method| method.rust_name() == name)
            .unwrap_or(OverriddenMethod::Other)
    }
}

/// What a layout query learns of the type it is asked of.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum LayoutAspect {
    Size,
    Alignment,
    SizeAndAlignment,
    /// Where the fields are.
    Fields,
}

/// The standard functions that ask for a type's layout, and what each learns of it.
const LAYOUT_FUNCTIONS: [(&str, LayoutAspect); 7] = [
    ("core::mem::size_of", LayoutAspect::Size),
    ("core::mem::size_of_val", LayoutAspect::Size),
    ("core::mem::align_of", LayoutAspect::Alignment),
    ("core::mem::align_of_val", LayoutAspect::Alignment),
    ("core::intrinsics::size_of", LayoutAspect::Size),
    ("core::intrinsics::align_of", LayoutAspect::Alignment),
    ("core::intrinsics::offset_of", LayoutAspect::Fields),
];
/// The standard module of layouts as values, which hold a size and an alignment.
const LAYOUT_MODULE: &str = "core::alloc::layout::";

impl LayoutAspect {
    /// What the standard function at `path` learns of a type's layout, when it asks for one.
    pub fn of_std_function(path: &str) -> Option<LayoutAspect> {
        LAYOUT_FUNCTIONS
            .iter()
            .find(|(function, _)| *function == path)
            .map(|(_, aspect)| *aspect)
            .or_else(|| {
                path.starts_with(LAYOUT_MODULE)
                    .then_some(LayoutAspect::SizeAndAlignment)
            })
    }
}
/// The standard functions that reinterpret the bytes of a value as another type.
const TRANSMUTE_FUNCTIONS: [&str; 5] = [
    "core::intrinsics::transmute",
    "core::intrinsics::transmute_unchecked",
    "core::mem::transmute_copy",
    "core::mem::transmute_prefix",
    "core::mem::transmute_neo",
];

/// The standard module of threads. Its items run code on another thread, wait for one, or
/// tell one from another, except those `THREADLESS` lists.
const THREAD_MODULE: &str = "std::thread::";

/// What `std::thread` has that is as exact on a program's one thread as on many: a thread's
/// own statics, yielding to no other thread, and whether a panic is unwinding, which the
/// translated program knows of its own panics and an island only of the island's.
const THREADLESS: [&str; 4] = [
    "std::thread::local::",
    "std::thread::local_impl::",
    "std::thread::functions::yield_now",
    "std::thread::functions::panicking",
];

/// The standard modules of what threads hand each other values through and wait on: channels,
/// `Condvar` and `Barrier`, each of which only blocks where the program has one thread.
const BETWEEN_THREADS: [&str; 3] = [
    "std::sync::mpsc::",
    "std::sync::poison::condvar::",
    "std::sync::barrier::",
];

/// Whether the standard item at `path` is one of threads: of `std::thread` but what
/// `THREADLESS` lists, and what `BETWEEN_THREADS` lists.
fn is_of_threads(path: &str) -> bool {
    (path.starts_with(THREAD_MODULE) && !THREADLESS.iter().any(|item| path.starts_with(item)))
        || BETWEEN_THREADS
            .iter()
            .any(|module| path.starts_with(module))
}

/// Whether a standard type itself requires threads. Error values report failed access or
/// channel operations but neither start, wait for, nor communicate with a thread by themselves.
fn is_thread_type(path: &str) -> bool {
    const THREADLESS_ERRORS: [&str; 6] = [
        "AccessError",
        "RecvError",
        "RecvTimeoutError",
        "SendError",
        "TryRecvError",
        "TrySendError",
    ];
    is_of_threads(path)
        && !THREADLESS_ERRORS
            .iter()
            .any(|name| path.rsplit("::").next() == Some(*name))
}

/// The standard modules whose functions are SIMD: the architecture intrinsics and the
/// portable vectors over them.
const SIMD_MODULES: [&str; 3] = [
    "core::core_arch::",
    "core::core_simd::",
    "core::intrinsics::simd::",
];

impl Need {
    /// The need as a plural noun phrase, for a diagnostic.
    pub fn plural(self) -> &'static str {
        match self {
            Need::RawPointer => "raw pointers",
            Need::Union => "unions",
            Need::ForeignItem => "foreign items",
            Need::LayoutQuery => "memory layout queries",
            Need::Transmute => "`transmute` calls",
            Need::InlineAssembly => "inline assembly",
            Need::Simd => "SIMD vectors and intrinsics",
            Need::Threads => "threads",
            Need::ProvidedOverride(_) => {
                "calls through a bound of an iterator's own provided method"
            }
        }
    }

    /// The need of calling or naming the standard function at `path`, when it has one.
    pub fn of_std_function(path: &str) -> Option<Need> {
        if TRANSMUTE_FUNCTIONS.contains(&path) {
            Some(Need::Transmute)
        } else if LayoutAspect::of_std_function(path).is_some() {
            Some(Need::LayoutQuery)
        } else if SIMD_MODULES.iter().any(|module| path.starts_with(module)) {
            Some(Need::Simd)
        } else if is_of_threads(path) {
            Some(Need::Threads)
        } else {
            None
        }
    }

    /// The need of having a value of the standard type at `path`, when it has one.
    pub fn of_std_type(path: &str) -> Option<Need> {
        is_thread_type(path).then_some(Need::Threads)
    }
}

/// Where an item has a need.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct NeedSite {
    pub need: Need,
    pub span: SpanId,
}

#[cfg(test)]
mod tests {
    use super::{LayoutAspect, Need};

    #[test]
    fn standard_functions_have_the_need_of_what_they_do() {
        assert_eq!(
            Need::of_std_function("core::intrinsics::transmute"),
            Some(Need::Transmute)
        );
        assert_eq!(
            Need::of_std_function("core::mem::transmute_copy"),
            Some(Need::Transmute)
        );
        assert_eq!(
            Need::of_std_function("core::mem::size_of"),
            Some(Need::LayoutQuery)
        );
        assert_eq!(
            Need::of_std_function("core::alloc::layout::Layout::new"),
            Some(Need::LayoutQuery)
        );
        assert_eq!(
            Need::of_std_function("core::core_arch::x86::sse2::_mm_add_epi32"),
            Some(Need::Simd)
        );
        assert_eq!(Need::of_std_function("core::mem::swap"), None);
        // A function of another crate is not the standard one its name starts like.
        assert_eq!(Need::of_std_function("codec::transmute_bytes"), None);
    }

    #[test]
    fn a_provided_method_is_named_as_rust_names_it() {
        use super::OverriddenMethod;
        for method in OverriddenMethod::CARRIABLE {
            assert_eq!(OverriddenMethod::named(method.rust_name()), method);
        }
        assert_eq!(OverriddenMethod::named("max"), OverriddenMethod::Other);
        assert_eq!(OverriddenMethod::named("next"), OverriddenMethod::Other);
    }

    #[test]
    fn threads_are_a_need_and_what_one_thread_has_alike_is_not() {
        assert_eq!(
            Need::of_std_function("std::thread::functions::spawn"),
            Some(Need::Threads)
        );
        assert_eq!(
            Need::of_std_function("std::thread::join_handle::JoinHandle::<T>::join"),
            Some(Need::Threads)
        );
        assert_eq!(
            Need::of_std_type("std::thread::scoped::Scope"),
            Some(Need::Threads)
        );
        assert_eq!(
            Need::of_std_function("std::thread::functions::yield_now"),
            None
        );
        assert_eq!(
            Need::of_std_function("std::thread::functions::panicking"),
            None
        );
        assert_eq!(
            Need::of_std_function("std::thread::local::LocalKey::<T>::with"),
            None
        );
        assert_eq!(Need::of_std_type("std::thread::local::AccessError"), None);
    }

    #[test]
    fn a_layout_function_learns_one_thing_of_a_type() {
        let aspect = LayoutAspect::of_std_function;
        assert_eq!(aspect("core::mem::size_of_val"), Some(LayoutAspect::Size));
        assert_eq!(aspect("core::mem::align_of"), Some(LayoutAspect::Alignment));
        assert_eq!(
            aspect("core::intrinsics::offset_of"),
            Some(LayoutAspect::Fields)
        );
        assert_eq!(
            aspect("core::alloc::layout::Layout::array"),
            Some(LayoutAspect::SizeAndAlignment)
        );
        assert_eq!(aspect("core::mem::transmute"), None);
    }
}
