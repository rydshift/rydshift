use std::cell::RefCell;
use std::collections::HashSet;

/// Types from the @mirror/typescript shim library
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
    // Core types
    Option,
    Result,
    Ordering,
    // Operator traits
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
    // Other traits
    Clone,
    Debug,
    Display,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Hasher,
    // Entry API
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

/// Tracks which types from @mirror/typescript shim library are used during TsCodegen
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
