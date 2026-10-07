//! Shared types and utilities for JavaScript and TypeScript code generation.

use std::cell::RefCell;
use std::collections::HashSet;

/// Module specifier of the runtime library generated code imports from.
pub const RUNTIME_MODULE: &str = "@rydshift/mirror";

/// A tuple field index or collection length as a JavaScript number.
/// The conversion is exact below 2^53, far beyond any index source code can name.
pub fn index_number(index: usize) -> f64 {
    index as f64
}

/// Types from the runtime library (`RUNTIME_MODULE`)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShimType {
    // Collections
    Vec,
    Slice,
    VecDeque,
    LinkedList,
    BinaryHeap,
    HashMap,
    HashSet,
    BTreeMap,
    BTreeSet,
    // Core types (planned: emit Option/Result shims)
    Option,
    Result,
    Ordering,
    // Pattern matching utilities
    Match,
    MatchWithGuards,
    MatchRange,
    When,
    Range,
    // Operator traits (planned: arithmetic operator shims)
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Neg,
    Not,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
    // Other traits (planned: trait shims)
    Clone,
    Debug,
    Display,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Hasher,
    // Entry API (planned: HashMap entry API translation)
    Entry,
    OccupiedEntry,
    VacantEntry,
}

impl ShimType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Vec => "Vec",
            Self::Slice => "Slice",
            Self::VecDeque => "VecDeque",
            Self::LinkedList => "LinkedList",
            Self::BinaryHeap => "BinaryHeap",
            Self::HashMap => "HashMap",
            Self::HashSet => "HashSet",
            Self::BTreeMap => "BTreeMap",
            Self::BTreeSet => "BTreeSet",
            Self::Option => "Option",
            Self::Result => "Result",
            Self::Ordering => "Ordering",
            Self::Match => "match",
            Self::MatchWithGuards => "matchWithGuards",
            Self::MatchRange => "matchRange",
            Self::When => "when",
            Self::Range => "range",
            Self::Add => "Add",
            Self::Sub => "Sub",
            Self::Mul => "Mul",
            Self::Div => "Div",
            Self::Rem => "Rem",
            Self::Neg => "Neg",
            Self::Not => "Not",
            Self::BitAnd => "BitAnd",
            Self::BitOr => "BitOr",
            Self::BitXor => "BitXor",
            Self::Shl => "Shl",
            Self::Shr => "Shr",
            Self::Clone => "Clone",
            Self::Debug => "Debug",
            Self::Display => "Display",
            Self::PartialEq => "PartialEq",
            Self::Eq => "Eq",
            Self::PartialOrd => "PartialOrd",
            Self::Ord => "Ord",
            Self::Hash => "Hash",
            Self::Hasher => "Hasher",
            Self::Entry => "Entry",
            Self::OccupiedEntry => "OccupiedEntry",
            Self::VacantEntry => "VacantEntry",
        }
    }

    /// Convert a Rust type name to its corresponding ShimType.
    /// Used for tracking shim imports during type compilation.
    #[allow(dead_code)] // Will be wired into TypeCompiler when shim emission is implemented
    pub fn from_rust_type_name(name: &str) -> Option<Self> {
        match name {
            "Vec" => Some(Self::Vec),
            "VecDeque" => Some(Self::VecDeque),
            "LinkedList" => Some(Self::LinkedList),
            "BinaryHeap" => Some(Self::BinaryHeap),
            "HashMap" => Some(Self::HashMap),
            "HashSet" => Some(Self::HashSet),
            "BTreeMap" => Some(Self::BTreeMap),
            "BTreeSet" => Some(Self::BTreeSet),
            "Option" => Some(Self::Option),
            "Result" => Some(Self::Result),
            "Ordering" => Some(Self::Ordering),
            "match" => Some(Self::Match),
            "matchWithGuards" => Some(Self::MatchWithGuards),
            "matchRange" => Some(Self::MatchRange),
            "when" => Some(Self::When),
            "range" => Some(Self::Range),
            "Add" => Some(Self::Add),
            "Sub" => Some(Self::Sub),
            "Mul" => Some(Self::Mul),
            "Div" => Some(Self::Div),
            "Rem" => Some(Self::Rem),
            "Neg" => Some(Self::Neg),
            "Not" => Some(Self::Not),
            "BitAnd" => Some(Self::BitAnd),
            "BitOr" => Some(Self::BitOr),
            "BitXor" => Some(Self::BitXor),
            "Shl" => Some(Self::Shl),
            "Shr" => Some(Self::Shr),
            "Clone" => Some(Self::Clone),
            "Debug" => Some(Self::Debug),
            "Display" => Some(Self::Display),
            "PartialEq" => Some(Self::PartialEq),
            "Eq" => Some(Self::Eq),
            "PartialOrd" => Some(Self::PartialOrd),
            "Ord" => Some(Self::Ord),
            "Hash" => Some(Self::Hash),
            "Hasher" => Some(Self::Hasher),
            "Entry" => Some(Self::Entry),
            "OccupiedEntry" => Some(Self::OccupiedEntry),
            "VacantEntry" => Some(Self::VacantEntry),
            _ => None,
        }
    }
}

/// Tracks which runtime library types are used during codegen
#[derive(Debug, Default)]
pub struct ShimTracker {
    used_types: RefCell<HashSet<ShimType>>,
}

impl ShimTracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Mark a shim type as used
    pub fn mark_used(&self, shim_type: ShimType) {
        self.used_types.borrow_mut().insert(shim_type);
    }

    /// Check if any shim types are used
    pub fn has_any_used(&self) -> bool {
        !self.used_types.borrow().is_empty()
    }

    /// Get all used shim type names for import generation (sorted for deterministic output)
    pub fn get_used_types(&self) -> Vec<&'static str> {
        let mut types: Vec<_> = self
            .used_types
            .borrow()
            .iter()
            .map(|t| t.as_str())
            .collect();
        types.sort();
        types
    }
}

/// JavaScript method names used in generated code
///
/// Note: Some variants (Shift, Unshift, Has, Set, Add) are for planned features:
/// - VecDeque translation (shift/unshift)
/// - Set/Map method translation (has/set/add)
///   See TODO.md for implementation status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)] // Variants are used incrementally as features are implemented
pub enum JsMethod {
    // String methods
    ToLowerCase,
    ToUpperCase,
    Trim,
    TrimStart,
    TrimEnd,
    StartsWith,
    EndsWith,
    Includes,
    Replace,
    Split,
    // Array methods
    Push,
    Pop,
    Map,
    Filter,
    Find,
    ForEach,
    Some,
    Every,
    Reverse,
    Sort,
    Join,
    Concat,
    Flat,
    Slice,
    Reduce,
    Shift,
    Unshift,
    // Collection methods
    Has,
    Get,
    Set,
    Add,
    Delete,
    Clear,
    // Time methods
    GetTime,
    Now,
    // Math methods
    Floor,
}

impl JsMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ToLowerCase => "toLowerCase",
            Self::ToUpperCase => "toUpperCase",
            Self::Trim => "trim",
            Self::TrimStart => "trimStart",
            Self::TrimEnd => "trimEnd",
            Self::StartsWith => "startsWith",
            Self::EndsWith => "endsWith",
            Self::Includes => "includes",
            Self::Replace => "replace",
            Self::Split => "split",
            Self::Push => "push",
            Self::Pop => "pop",
            Self::Map => "map",
            Self::Filter => "filter",
            Self::Find => "find",
            Self::ForEach => "forEach",
            Self::Some => "some",
            Self::Every => "every",
            Self::Reverse => "reverse",
            Self::Sort => "sort",
            Self::Join => "join",
            Self::Concat => "concat",
            Self::Flat => "flat",
            Self::Slice => "slice",
            Self::Reduce => "reduce",
            Self::Shift => "shift",
            Self::Unshift => "unshift",
            Self::Has => "has",
            Self::Get => "get",
            Self::Set => "set",
            Self::Add => "add",
            Self::Delete => "delete",
            Self::Clear => "clear",
            Self::GetTime => "getTime",
            Self::Now => "now",
            Self::Floor => "floor",
        }
    }
}

/// JavaScript property names used in generated code
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsProperty {
    Length,
    Ok,
    Error,
    Value,
    Tag,
}

impl JsProperty {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Length => "length",
            Self::Ok => "ok",
            Self::Error => "error",
            Self::Value => "value",
            Self::Tag => "tag",
        }
    }
}

/// JavaScript global identifiers used in generated code
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsGlobal {
    Date,
    Math,
    Number,
    StructuredClone,
}

impl JsGlobal {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Date => "Date",
            Self::Math => "Math",
            Self::Number => "Number",
            Self::StructuredClone => "structuredClone",
        }
    }
}

/// Internal variable names used in generated code
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InternalVar {
    TempN,
    TempRes,
    TempA,
    TempB,
    TempV,
    TempI,
}

impl InternalVar {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TempN => "__n",
            Self::TempRes => "__res",
            Self::TempA => "__a",
            Self::TempB => "__b",
            Self::TempV => "__v",
            Self::TempI => "__i",
        }
    }
}

/// Error tag strings used in generated code
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorTag {
    ParseIntError,
}

impl ErrorTag {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ParseIntError => "ParseIntError",
        }
    }
}

/// Rust methods that pass through unchanged (no-op in JS)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassthroughMethod {
    Collect,
    Cloned,
    Copied,
    ToString,
    Into,
    From,
    Unwrap,
    AsMillis,
}

impl PassthroughMethod {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "collect" => Some(Self::Collect),
            "cloned" => Some(Self::Cloned),
            "copied" => Some(Self::Copied),
            "to_string" => Some(Self::ToString),
            "into" => Some(Self::Into),
            "from" => Some(Self::From),
            "unwrap" => Some(Self::Unwrap),
            "as_millis" => Some(Self::AsMillis),
            _ => None,
        }
    }
}

/// Methods that map directly from Rust name to a different JS name
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenamedMethod {
    // String methods
    ToLowercase,
    ToUppercase,
    Trim,
    TrimStart,
    TrimEnd,
    StartsWith,
    EndsWith,
    Replace,
    Split,
    // Array methods
    Push,
    Pop,
    Map,
    Filter,
    Find,
    ForEach,
    Any,
    All,
    Reverse,
    Sort,
    Join,
    Concat,
    Flatten,
    Skip,
    // Collection methods
    Get,
    Remove,
    Clear,
}

impl RenamedMethod {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "to_lowercase" => Some(Self::ToLowercase),
            "to_uppercase" => Some(Self::ToUppercase),
            "trim" => Some(Self::Trim),
            "trim_start" => Some(Self::TrimStart),
            "trim_end" => Some(Self::TrimEnd),
            "starts_with" => Some(Self::StartsWith),
            "ends_with" => Some(Self::EndsWith),
            "replace" => Some(Self::Replace),
            "split" => Some(Self::Split),
            "push" => Some(Self::Push),
            "pop" => Some(Self::Pop),
            "map" => Some(Self::Map),
            "filter" => Some(Self::Filter),
            "find" => Some(Self::Find),
            "for_each" => Some(Self::ForEach),
            "any" => Some(Self::Any),
            "all" => Some(Self::All),
            "reverse" => Some(Self::Reverse),
            "sort" => Some(Self::Sort),
            "join" => Some(Self::Join),
            "concat" | "chain" => Some(Self::Concat),
            "flatten" => Some(Self::Flatten),
            "skip" => Some(Self::Skip),
            "get" => Some(Self::Get),
            "remove" => Some(Self::Remove),
            "clear" => Some(Self::Clear),
            _ => None,
        }
    }

    pub fn js_method(&self) -> JsMethod {
        match self {
            Self::ToLowercase => JsMethod::ToLowerCase,
            Self::ToUppercase => JsMethod::ToUpperCase,
            Self::Trim => JsMethod::Trim,
            Self::TrimStart => JsMethod::TrimStart,
            Self::TrimEnd => JsMethod::TrimEnd,
            Self::StartsWith => JsMethod::StartsWith,
            Self::EndsWith => JsMethod::EndsWith,
            Self::Replace => JsMethod::Replace,
            Self::Split => JsMethod::Split,
            Self::Push => JsMethod::Push,
            Self::Pop => JsMethod::Pop,
            Self::Map => JsMethod::Map,
            Self::Filter => JsMethod::Filter,
            Self::Find => JsMethod::Find,
            Self::ForEach => JsMethod::ForEach,
            Self::Any => JsMethod::Some,
            Self::All => JsMethod::Every,
            Self::Reverse => JsMethod::Reverse,
            Self::Sort => JsMethod::Sort,
            Self::Join => JsMethod::Join,
            Self::Concat => JsMethod::Concat,
            Self::Flatten => JsMethod::Flat,
            Self::Skip => JsMethod::Slice,
            Self::Get => JsMethod::Get,
            Self::Remove => JsMethod::Delete,
            Self::Clear => JsMethod::Clear,
        }
    }

    pub fn takes_args(&self) -> bool {
        !matches!(
            self,
            Self::Trim | Self::Pop | Self::Reverse | Self::Flatten | Self::Clear
        )
    }

    /// Returns true if this method returns undefined but should return null for Option<T>
    pub fn needs_null_coalesce(&self) -> bool {
        matches!(self, Self::Find | Self::Get | Self::Pop)
    }
}

/// Math methods that call Math.* static functions
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MathMethod {
    Sqrt,
    Abs,
    Floor,
    Ceil,
    Round,
    Sin,
    Cos,
    Tan,
    Ln,
    Log10,
    Exp,
}

impl MathMethod {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "sqrt" => Some(Self::Sqrt),
            "abs" => Some(Self::Abs),
            "floor" => Some(Self::Floor),
            "ceil" => Some(Self::Ceil),
            "round" => Some(Self::Round),
            "sin" => Some(Self::Sin),
            "cos" => Some(Self::Cos),
            "tan" => Some(Self::Tan),
            "ln" => Some(Self::Ln),
            "log10" => Some(Self::Log10),
            "exp" => Some(Self::Exp),
            _ => None,
        }
    }

    pub fn js_name(&self) -> &'static str {
        match self {
            Self::Sqrt => "sqrt",
            Self::Abs => "abs",
            Self::Floor => "floor",
            Self::Ceil => "ceil",
            Self::Round => "round",
            Self::Sin => "sin",
            Self::Cos => "cos",
            Self::Tan => "tan",
            Self::Ln => "log",
            Self::Log10 => "log10",
            Self::Exp => "exp",
        }
    }
}

/// Time/Duration methods with special handling
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeMethod {
    DurationSince,
    Elapsed,
    AsSecs,
    AsMicros,
    AsNanos,
}

impl TimeMethod {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "duration_since" => Some(Self::DurationSince),
            "elapsed" => Some(Self::Elapsed),
            "as_secs" => Some(Self::AsSecs),
            "as_micros" => Some(Self::AsMicros),
            "as_nanos" => Some(Self::AsNanos),
            _ => None,
        }
    }
}

/// Methods with custom/complex compilation logic
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustomMethod {
    Enumerate,
    Sum,
    Len,
    IsEmpty,
    IsSome,
    IsNone,
    Clone,
    UnwrapOr,
    OkOr,
    Parse,
    MapErr,
    Chars,
    Fold,
    Take,
    Insert,
    Powi,
    // VecDeque methods
    PushFront,
    PushBack,
    PopFront,
    PopBack,
    // Map/Set methods
    ContainsKey,
    Contains,
    // Iterator methods
    Iter,
    IntoIter,
    // Entry API methods
    Entry,
    OrInsert,
    OrInsertWith,
    // Comparison methods
    Cmp,
    PartialCmp,
}

impl CustomMethod {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "enumerate" => Some(Self::Enumerate),
            "sum" => Some(Self::Sum),
            "len" => Some(Self::Len),
            "is_empty" => Some(Self::IsEmpty),
            "is_some" => Some(Self::IsSome),
            "is_none" => Some(Self::IsNone),
            "clone" => Some(Self::Clone),
            "unwrap_or" => Some(Self::UnwrapOr),
            "ok_or" => Some(Self::OkOr),
            "parse" => Some(Self::Parse),
            "map_err" => Some(Self::MapErr),
            "chars" => Some(Self::Chars),
            "fold" => Some(Self::Fold),
            "take" => Some(Self::Take),
            "insert" => Some(Self::Insert),
            "powi" | "powf" | "pow" => Some(Self::Powi),
            "push_front" => Some(Self::PushFront),
            "push_back" => Some(Self::PushBack),
            "pop_front" => Some(Self::PopFront),
            "pop_back" => Some(Self::PopBack),
            "contains_key" => Some(Self::ContainsKey),
            "contains" => Some(Self::Contains),
            "iter" | "iter_mut" => Some(Self::Iter),
            "into_iter" => Some(Self::IntoIter),
            "entry" => Some(Self::Entry),
            "or_insert" => Some(Self::OrInsert),
            "or_insert_with" => Some(Self::OrInsertWith),
            "cmp" => Some(Self::Cmp),
            "partial_cmp" => Some(Self::PartialCmp),
            _ => None,
        }
    }
}

// =============================================================================
// Unit Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // =========================================================================
    // ShimType tests
    // =========================================================================

    #[test]
    fn test_shim_type_as_str_collections() {
        assert_eq!(ShimType::Vec.as_str(), "Vec");
        assert_eq!(ShimType::Slice.as_str(), "Slice");
        assert_eq!(ShimType::VecDeque.as_str(), "VecDeque");
        assert_eq!(ShimType::LinkedList.as_str(), "LinkedList");
        assert_eq!(ShimType::BinaryHeap.as_str(), "BinaryHeap");
        assert_eq!(ShimType::HashMap.as_str(), "HashMap");
        assert_eq!(ShimType::HashSet.as_str(), "HashSet");
        assert_eq!(ShimType::BTreeMap.as_str(), "BTreeMap");
        assert_eq!(ShimType::BTreeSet.as_str(), "BTreeSet");
    }

    #[test]
    fn test_shim_type_as_str_core_types() {
        assert_eq!(ShimType::Option.as_str(), "Option");
        assert_eq!(ShimType::Result.as_str(), "Result");
        assert_eq!(ShimType::Ordering.as_str(), "Ordering");
    }

    #[test]
    fn test_shim_type_as_str_operator_traits() {
        assert_eq!(ShimType::Add.as_str(), "Add");
        assert_eq!(ShimType::Sub.as_str(), "Sub");
        assert_eq!(ShimType::Mul.as_str(), "Mul");
        assert_eq!(ShimType::Div.as_str(), "Div");
        assert_eq!(ShimType::Rem.as_str(), "Rem");
        assert_eq!(ShimType::Neg.as_str(), "Neg");
        assert_eq!(ShimType::Not.as_str(), "Not");
        assert_eq!(ShimType::BitAnd.as_str(), "BitAnd");
        assert_eq!(ShimType::BitOr.as_str(), "BitOr");
        assert_eq!(ShimType::BitXor.as_str(), "BitXor");
        assert_eq!(ShimType::Shl.as_str(), "Shl");
        assert_eq!(ShimType::Shr.as_str(), "Shr");
    }

    #[test]
    fn test_shim_type_as_str_other_traits() {
        assert_eq!(ShimType::Clone.as_str(), "Clone");
        assert_eq!(ShimType::Debug.as_str(), "Debug");
        assert_eq!(ShimType::Display.as_str(), "Display");
        assert_eq!(ShimType::PartialEq.as_str(), "PartialEq");
        assert_eq!(ShimType::Eq.as_str(), "Eq");
        assert_eq!(ShimType::PartialOrd.as_str(), "PartialOrd");
        assert_eq!(ShimType::Ord.as_str(), "Ord");
        assert_eq!(ShimType::Hash.as_str(), "Hash");
        assert_eq!(ShimType::Hasher.as_str(), "Hasher");
    }

    #[test]
    fn test_shim_type_as_str_entry_api() {
        assert_eq!(ShimType::Entry.as_str(), "Entry");
        assert_eq!(ShimType::OccupiedEntry.as_str(), "OccupiedEntry");
        assert_eq!(ShimType::VacantEntry.as_str(), "VacantEntry");
    }

    #[test]
    fn test_shim_type_from_rust_type_name_collections() {
        assert_eq!(ShimType::from_rust_type_name("Vec"), Some(ShimType::Vec));
        assert_eq!(
            ShimType::from_rust_type_name("VecDeque"),
            Some(ShimType::VecDeque)
        );
        assert_eq!(
            ShimType::from_rust_type_name("LinkedList"),
            Some(ShimType::LinkedList)
        );
        assert_eq!(
            ShimType::from_rust_type_name("BinaryHeap"),
            Some(ShimType::BinaryHeap)
        );
        assert_eq!(
            ShimType::from_rust_type_name("HashMap"),
            Some(ShimType::HashMap)
        );
        assert_eq!(
            ShimType::from_rust_type_name("HashSet"),
            Some(ShimType::HashSet)
        );
        assert_eq!(
            ShimType::from_rust_type_name("BTreeMap"),
            Some(ShimType::BTreeMap)
        );
        assert_eq!(
            ShimType::from_rust_type_name("BTreeSet"),
            Some(ShimType::BTreeSet)
        );
    }

    #[test]
    fn test_shim_type_from_rust_type_name_core_types() {
        assert_eq!(
            ShimType::from_rust_type_name("Option"),
            Some(ShimType::Option)
        );
        assert_eq!(
            ShimType::from_rust_type_name("Result"),
            Some(ShimType::Result)
        );
        assert_eq!(
            ShimType::from_rust_type_name("Ordering"),
            Some(ShimType::Ordering)
        );
    }

    #[test]
    fn test_shim_type_from_rust_type_name_unknown() {
        assert_eq!(ShimType::from_rust_type_name("FooBar"), None);
        assert_eq!(ShimType::from_rust_type_name("String"), None);
        assert_eq!(ShimType::from_rust_type_name(""), None);
        assert_eq!(ShimType::from_rust_type_name("vec"), None); // case-sensitive
    }

    #[test]
    fn test_shim_type_equality() {
        assert_eq!(ShimType::Vec, ShimType::Vec);
        assert_ne!(ShimType::Vec, ShimType::HashMap);
    }

    #[test]
    fn test_shim_type_hash() {
        use std::collections::HashSet;
        let mut set = HashSet::new();
        set.insert(ShimType::Vec);
        set.insert(ShimType::Vec); // duplicate
        set.insert(ShimType::HashMap);
        assert_eq!(set.len(), 2);
    }

    // =========================================================================
    // ShimTracker tests
    // =========================================================================

    #[test]
    fn test_shim_tracker_new_is_empty() {
        let tracker = ShimTracker::new();
        assert!(!tracker.has_any_used());
        assert!(tracker.get_used_types().is_empty());
    }

    #[test]
    fn test_shim_tracker_mark_used() {
        let tracker = ShimTracker::new();
        tracker.mark_used(ShimType::Vec);
        assert!(tracker.has_any_used());
        assert_eq!(tracker.get_used_types(), vec!["Vec"]);
    }

    #[test]
    fn test_shim_tracker_multiple_types() {
        let tracker = ShimTracker::new();
        tracker.mark_used(ShimType::Vec);
        tracker.mark_used(ShimType::HashMap);
        tracker.mark_used(ShimType::Option);
        assert!(tracker.has_any_used());
        // get_used_types returns sorted
        assert_eq!(tracker.get_used_types(), vec!["HashMap", "Option", "Vec"]);
    }

    #[test]
    fn test_shim_tracker_no_duplicates() {
        let tracker = ShimTracker::new();
        tracker.mark_used(ShimType::Vec);
        tracker.mark_used(ShimType::Vec);
        tracker.mark_used(ShimType::Vec);
        assert_eq!(tracker.get_used_types(), vec!["Vec"]);
    }

    #[test]
    fn test_shim_tracker_sorted_output() {
        let tracker = ShimTracker::new();
        // Add in non-alphabetical order
        tracker.mark_used(ShimType::VecDeque);
        tracker.mark_used(ShimType::Add);
        tracker.mark_used(ShimType::Clone);
        tracker.mark_used(ShimType::BTreeMap);
        // Should be sorted alphabetically
        assert_eq!(
            tracker.get_used_types(),
            vec!["Add", "BTreeMap", "Clone", "VecDeque"]
        );
    }

    // =========================================================================
    // JsMethod tests
    // =========================================================================

    #[test]
    fn test_js_method_string_methods() {
        assert_eq!(JsMethod::ToLowerCase.as_str(), "toLowerCase");
        assert_eq!(JsMethod::ToUpperCase.as_str(), "toUpperCase");
        assert_eq!(JsMethod::Trim.as_str(), "trim");
        assert_eq!(JsMethod::TrimStart.as_str(), "trimStart");
        assert_eq!(JsMethod::TrimEnd.as_str(), "trimEnd");
        assert_eq!(JsMethod::StartsWith.as_str(), "startsWith");
        assert_eq!(JsMethod::EndsWith.as_str(), "endsWith");
        assert_eq!(JsMethod::Includes.as_str(), "includes");
        assert_eq!(JsMethod::Replace.as_str(), "replace");
        assert_eq!(JsMethod::Split.as_str(), "split");
    }

    #[test]
    fn test_js_method_array_methods() {
        assert_eq!(JsMethod::Push.as_str(), "push");
        assert_eq!(JsMethod::Pop.as_str(), "pop");
        assert_eq!(JsMethod::Map.as_str(), "map");
        assert_eq!(JsMethod::Filter.as_str(), "filter");
        assert_eq!(JsMethod::Find.as_str(), "find");
        assert_eq!(JsMethod::ForEach.as_str(), "forEach");
        assert_eq!(JsMethod::Some.as_str(), "some");
        assert_eq!(JsMethod::Every.as_str(), "every");
        assert_eq!(JsMethod::Reverse.as_str(), "reverse");
        assert_eq!(JsMethod::Sort.as_str(), "sort");
        assert_eq!(JsMethod::Join.as_str(), "join");
        assert_eq!(JsMethod::Concat.as_str(), "concat");
        assert_eq!(JsMethod::Flat.as_str(), "flat");
        assert_eq!(JsMethod::Slice.as_str(), "slice");
        assert_eq!(JsMethod::Reduce.as_str(), "reduce");
    }

    #[test]
    fn test_js_method_collection_methods() {
        assert_eq!(JsMethod::Has.as_str(), "has");
        assert_eq!(JsMethod::Get.as_str(), "get");
        assert_eq!(JsMethod::Set.as_str(), "set");
        assert_eq!(JsMethod::Add.as_str(), "add");
        assert_eq!(JsMethod::Delete.as_str(), "delete");
        assert_eq!(JsMethod::Clear.as_str(), "clear");
    }

    // =========================================================================
    // JsProperty tests
    // =========================================================================

    #[test]
    fn test_js_property_as_str() {
        assert_eq!(JsProperty::Length.as_str(), "length");
        assert_eq!(JsProperty::Ok.as_str(), "ok");
        assert_eq!(JsProperty::Error.as_str(), "error");
        assert_eq!(JsProperty::Value.as_str(), "value");
        assert_eq!(JsProperty::Tag.as_str(), "tag");
    }

    // =========================================================================
    // JsGlobal tests
    // =========================================================================

    #[test]
    fn test_js_global_as_str() {
        assert_eq!(JsGlobal::Date.as_str(), "Date");
        assert_eq!(JsGlobal::Math.as_str(), "Math");
        assert_eq!(JsGlobal::Number.as_str(), "Number");
        assert_eq!(JsGlobal::StructuredClone.as_str(), "structuredClone");
    }

    // =========================================================================
    // InternalVar tests
    // =========================================================================

    #[test]
    fn test_internal_var_as_str() {
        assert_eq!(InternalVar::TempN.as_str(), "__n");
        assert_eq!(InternalVar::TempRes.as_str(), "__res");
        assert_eq!(InternalVar::TempA.as_str(), "__a");
        assert_eq!(InternalVar::TempB.as_str(), "__b");
        assert_eq!(InternalVar::TempV.as_str(), "__v");
        assert_eq!(InternalVar::TempI.as_str(), "__i");
    }

    // =========================================================================
    // ErrorTag tests
    // =========================================================================

    #[test]
    fn test_error_tag_as_str() {
        assert_eq!(ErrorTag::ParseIntError.as_str(), "ParseIntError");
    }

    // =========================================================================
    // PassthroughMethod tests
    // =========================================================================

    #[test]
    fn test_passthrough_method_from_str() {
        assert_eq!(
            PassthroughMethod::from_str("collect"),
            Some(PassthroughMethod::Collect)
        );
        assert_eq!(
            PassthroughMethod::from_str("cloned"),
            Some(PassthroughMethod::Cloned)
        );
        assert_eq!(
            PassthroughMethod::from_str("copied"),
            Some(PassthroughMethod::Copied)
        );
        assert_eq!(
            PassthroughMethod::from_str("to_string"),
            Some(PassthroughMethod::ToString)
        );
        assert_eq!(
            PassthroughMethod::from_str("into"),
            Some(PassthroughMethod::Into)
        );
        assert_eq!(
            PassthroughMethod::from_str("from"),
            Some(PassthroughMethod::From)
        );
        assert_eq!(
            PassthroughMethod::from_str("unwrap"),
            Some(PassthroughMethod::Unwrap)
        );
        assert_eq!(
            PassthroughMethod::from_str("as_millis"),
            Some(PassthroughMethod::AsMillis)
        );
    }

    #[test]
    fn test_passthrough_method_from_str_unknown() {
        assert_eq!(PassthroughMethod::from_str("unknown"), None);
        assert_eq!(PassthroughMethod::from_str(""), None);
        assert_eq!(PassthroughMethod::from_str("Collect"), None); // case-sensitive
    }

    // =========================================================================
    // RenamedMethod tests
    // =========================================================================

    #[test]
    fn test_renamed_method_from_str_string_methods() {
        assert_eq!(
            RenamedMethod::from_str("to_lowercase"),
            Some(RenamedMethod::ToLowercase)
        );
        assert_eq!(
            RenamedMethod::from_str("to_uppercase"),
            Some(RenamedMethod::ToUppercase)
        );
        assert_eq!(RenamedMethod::from_str("trim"), Some(RenamedMethod::Trim));
        assert_eq!(
            RenamedMethod::from_str("trim_start"),
            Some(RenamedMethod::TrimStart)
        );
        assert_eq!(
            RenamedMethod::from_str("trim_end"),
            Some(RenamedMethod::TrimEnd)
        );
        assert_eq!(
            RenamedMethod::from_str("starts_with"),
            Some(RenamedMethod::StartsWith)
        );
        assert_eq!(
            RenamedMethod::from_str("ends_with"),
            Some(RenamedMethod::EndsWith)
        );
        assert_eq!(
            RenamedMethod::from_str("replace"),
            Some(RenamedMethod::Replace)
        );
        assert_eq!(RenamedMethod::from_str("split"), Some(RenamedMethod::Split));
    }

    #[test]
    fn test_renamed_method_from_str_array_methods() {
        assert_eq!(RenamedMethod::from_str("push"), Some(RenamedMethod::Push));
        assert_eq!(RenamedMethod::from_str("pop"), Some(RenamedMethod::Pop));
        assert_eq!(RenamedMethod::from_str("map"), Some(RenamedMethod::Map));
        assert_eq!(
            RenamedMethod::from_str("filter"),
            Some(RenamedMethod::Filter)
        );
        assert_eq!(RenamedMethod::from_str("find"), Some(RenamedMethod::Find));
        assert_eq!(
            RenamedMethod::from_str("for_each"),
            Some(RenamedMethod::ForEach)
        );
        assert_eq!(RenamedMethod::from_str("any"), Some(RenamedMethod::Any));
        assert_eq!(RenamedMethod::from_str("all"), Some(RenamedMethod::All));
        assert_eq!(
            RenamedMethod::from_str("reverse"),
            Some(RenamedMethod::Reverse)
        );
        assert_eq!(RenamedMethod::from_str("sort"), Some(RenamedMethod::Sort));
        assert_eq!(RenamedMethod::from_str("join"), Some(RenamedMethod::Join));
        assert_eq!(
            RenamedMethod::from_str("flatten"),
            Some(RenamedMethod::Flatten)
        );
        assert_eq!(RenamedMethod::from_str("skip"), Some(RenamedMethod::Skip));
    }

    #[test]
    fn test_renamed_method_from_str_concat_chain_alias() {
        // Both "concat" and "chain" map to Concat
        assert_eq!(
            RenamedMethod::from_str("concat"),
            Some(RenamedMethod::Concat)
        );
        assert_eq!(
            RenamedMethod::from_str("chain"),
            Some(RenamedMethod::Concat)
        );
    }

    #[test]
    fn test_renamed_method_js_method_mapping() {
        assert_eq!(
            RenamedMethod::ToLowercase.js_method(),
            JsMethod::ToLowerCase
        );
        assert_eq!(
            RenamedMethod::ToUppercase.js_method(),
            JsMethod::ToUpperCase
        );
        assert_eq!(RenamedMethod::Any.js_method(), JsMethod::Some);
        assert_eq!(RenamedMethod::All.js_method(), JsMethod::Every);
        assert_eq!(RenamedMethod::Flatten.js_method(), JsMethod::Flat);
        assert_eq!(RenamedMethod::Skip.js_method(), JsMethod::Slice);
        assert_eq!(RenamedMethod::Remove.js_method(), JsMethod::Delete);
    }

    #[test]
    fn test_renamed_method_takes_args() {
        // Methods that don't take args
        assert!(!RenamedMethod::Trim.takes_args());
        assert!(!RenamedMethod::Pop.takes_args());
        assert!(!RenamedMethod::Reverse.takes_args());
        assert!(!RenamedMethod::Flatten.takes_args());
        assert!(!RenamedMethod::Clear.takes_args());

        // Methods that take args
        assert!(RenamedMethod::Push.takes_args());
        assert!(RenamedMethod::Map.takes_args());
        assert!(RenamedMethod::Filter.takes_args());
        assert!(RenamedMethod::StartsWith.takes_args());
    }

    #[test]
    fn test_renamed_method_needs_null_coalesce() {
        // Methods that need null coalesce
        assert!(RenamedMethod::Find.needs_null_coalesce());
        assert!(RenamedMethod::Get.needs_null_coalesce());
        assert!(RenamedMethod::Pop.needs_null_coalesce());

        // Methods that don't need null coalesce
        assert!(!RenamedMethod::Push.needs_null_coalesce());
        assert!(!RenamedMethod::Map.needs_null_coalesce());
        assert!(!RenamedMethod::Filter.needs_null_coalesce());
    }

    // =========================================================================
    // MathMethod tests
    // =========================================================================

    #[test]
    fn test_math_method_from_str() {
        assert_eq!(MathMethod::from_str("sqrt"), Some(MathMethod::Sqrt));
        assert_eq!(MathMethod::from_str("abs"), Some(MathMethod::Abs));
        assert_eq!(MathMethod::from_str("floor"), Some(MathMethod::Floor));
        assert_eq!(MathMethod::from_str("ceil"), Some(MathMethod::Ceil));
        assert_eq!(MathMethod::from_str("round"), Some(MathMethod::Round));
        assert_eq!(MathMethod::from_str("sin"), Some(MathMethod::Sin));
        assert_eq!(MathMethod::from_str("cos"), Some(MathMethod::Cos));
        assert_eq!(MathMethod::from_str("tan"), Some(MathMethod::Tan));
        assert_eq!(MathMethod::from_str("ln"), Some(MathMethod::Ln));
        assert_eq!(MathMethod::from_str("log10"), Some(MathMethod::Log10));
        assert_eq!(MathMethod::from_str("exp"), Some(MathMethod::Exp));
    }

    #[test]
    fn test_math_method_from_str_unknown() {
        assert_eq!(MathMethod::from_str("unknown"), None);
        assert_eq!(MathMethod::from_str(""), None);
    }

    #[test]
    fn test_math_method_js_name() {
        assert_eq!(MathMethod::Sqrt.js_name(), "sqrt");
        assert_eq!(MathMethod::Abs.js_name(), "abs");
        assert_eq!(MathMethod::Floor.js_name(), "floor");
        assert_eq!(MathMethod::Ceil.js_name(), "ceil");
        assert_eq!(MathMethod::Round.js_name(), "round");
        assert_eq!(MathMethod::Sin.js_name(), "sin");
        assert_eq!(MathMethod::Cos.js_name(), "cos");
        assert_eq!(MathMethod::Tan.js_name(), "tan");
        assert_eq!(MathMethod::Ln.js_name(), "log"); // Rust ln -> JS log
        assert_eq!(MathMethod::Log10.js_name(), "log10");
        assert_eq!(MathMethod::Exp.js_name(), "exp");
    }

    // =========================================================================
    // TimeMethod tests
    // =========================================================================

    #[test]
    fn test_time_method_from_str() {
        assert_eq!(
            TimeMethod::from_str("duration_since"),
            Some(TimeMethod::DurationSince)
        );
        assert_eq!(TimeMethod::from_str("elapsed"), Some(TimeMethod::Elapsed));
        assert_eq!(TimeMethod::from_str("as_secs"), Some(TimeMethod::AsSecs));
        assert_eq!(
            TimeMethod::from_str("as_micros"),
            Some(TimeMethod::AsMicros)
        );
        assert_eq!(TimeMethod::from_str("as_nanos"), Some(TimeMethod::AsNanos));
    }

    #[test]
    fn test_time_method_from_str_unknown() {
        assert_eq!(TimeMethod::from_str("unknown"), None);
        assert_eq!(TimeMethod::from_str(""), None);
    }

    // =========================================================================
    // CustomMethod tests
    // =========================================================================

    #[test]
    fn test_custom_method_from_str_common() {
        assert_eq!(
            CustomMethod::from_str("enumerate"),
            Some(CustomMethod::Enumerate)
        );
        assert_eq!(CustomMethod::from_str("sum"), Some(CustomMethod::Sum));
        assert_eq!(CustomMethod::from_str("len"), Some(CustomMethod::Len));
        assert_eq!(
            CustomMethod::from_str("is_empty"),
            Some(CustomMethod::IsEmpty)
        );
        assert_eq!(
            CustomMethod::from_str("is_some"),
            Some(CustomMethod::IsSome)
        );
        assert_eq!(
            CustomMethod::from_str("is_none"),
            Some(CustomMethod::IsNone)
        );
        assert_eq!(CustomMethod::from_str("clone"), Some(CustomMethod::Clone));
        assert_eq!(
            CustomMethod::from_str("unwrap_or"),
            Some(CustomMethod::UnwrapOr)
        );
        assert_eq!(CustomMethod::from_str("ok_or"), Some(CustomMethod::OkOr));
        assert_eq!(CustomMethod::from_str("parse"), Some(CustomMethod::Parse));
    }

    #[test]
    fn test_custom_method_from_str_pow_variants() {
        // All pow variants map to Powi
        assert_eq!(CustomMethod::from_str("powi"), Some(CustomMethod::Powi));
        assert_eq!(CustomMethod::from_str("powf"), Some(CustomMethod::Powi));
        assert_eq!(CustomMethod::from_str("pow"), Some(CustomMethod::Powi));
    }

    #[test]
    fn test_custom_method_from_str_iter_variants() {
        // Both iter and iter_mut map to Iter
        assert_eq!(CustomMethod::from_str("iter"), Some(CustomMethod::Iter));
        assert_eq!(CustomMethod::from_str("iter_mut"), Some(CustomMethod::Iter));
        assert_eq!(
            CustomMethod::from_str("into_iter"),
            Some(CustomMethod::IntoIter)
        );
    }

    #[test]
    fn test_custom_method_from_str_vecdeque_methods() {
        assert_eq!(
            CustomMethod::from_str("push_front"),
            Some(CustomMethod::PushFront)
        );
        assert_eq!(
            CustomMethod::from_str("push_back"),
            Some(CustomMethod::PushBack)
        );
        assert_eq!(
            CustomMethod::from_str("pop_front"),
            Some(CustomMethod::PopFront)
        );
        assert_eq!(
            CustomMethod::from_str("pop_back"),
            Some(CustomMethod::PopBack)
        );
    }

    #[test]
    fn test_custom_method_from_str_map_set_methods() {
        assert_eq!(
            CustomMethod::from_str("contains_key"),
            Some(CustomMethod::ContainsKey)
        );
        assert_eq!(
            CustomMethod::from_str("contains"),
            Some(CustomMethod::Contains)
        );
    }

    #[test]
    fn test_custom_method_from_str_entry_api() {
        assert_eq!(CustomMethod::from_str("entry"), Some(CustomMethod::Entry));
        assert_eq!(
            CustomMethod::from_str("or_insert"),
            Some(CustomMethod::OrInsert)
        );
        assert_eq!(
            CustomMethod::from_str("or_insert_with"),
            Some(CustomMethod::OrInsertWith)
        );
    }

    #[test]
    fn test_custom_method_from_str_unknown() {
        assert_eq!(CustomMethod::from_str("unknown"), None);
        assert_eq!(CustomMethod::from_str(""), None);
    }
}
