//! What Rust can do that an output language may have no exact form for.

use super::symbol::SpanId;

/// A construct that is more than values, references and calls: memory as bytes, a layout, or
/// code that is not Rust. A back end says which of these it expresses; what it does not is
/// set aside for an island, or rejected.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Need {
    RawPointer,
    Union,
    ForeignItem,
    LayoutQuery,
    Transmute,
    InlineAssembly,
    Simd,
}

/// The standard functions that ask for a type's layout.
const LAYOUT_FUNCTIONS: [&str; 7] = [
    "core::mem::size_of",
    "core::mem::size_of_val",
    "core::mem::align_of",
    "core::mem::align_of_val",
    "core::intrinsics::size_of",
    "core::intrinsics::align_of",
    "core::intrinsics::offset_of",
];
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
        }
    }

    /// The need of calling or naming the standard function at `path`, when it has one.
    pub fn of_std_function(path: &str) -> Option<Need> {
        if path.contains("::transmute") {
            Some(Need::Transmute)
        } else if LAYOUT_FUNCTIONS.contains(&path) || path.starts_with("core::alloc::layout::") {
            Some(Need::LayoutQuery)
        } else if SIMD_MODULES.iter().any(|module| path.starts_with(module)) {
            Some(Need::Simd)
        } else {
            None
        }
    }
}

/// Where an item has a need.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NeedSite {
    pub need: Need,
    pub span: SpanId,
}

#[cfg(test)]
mod tests {
    use super::Need;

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
    }
}
