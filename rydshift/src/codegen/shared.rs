//! Shared types and utilities for JavaScript and TypeScript code generation.

use std::cell::RefCell;
use std::collections::HashSet;

/// Types from the @mirror/typescript shim library
///
/// Note: Many variants are planned features for full shim library support.
/// See TODO.md for implementation status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(dead_code)] // Variants are used incrementally as features are implemented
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

/// Tracks which types from @mirror/typescript shim library are used during codegen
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
