//! The structs and enums whose values cross field by field.

use super::homes::Place;

/// A struct or an enum of plain data whose values cross as bytes: its own half of the codec
/// is written into the module that declares it, or for a linked type into the crate's root,
/// where the codec's traits are the crate's own.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Record {
    /// The type as the module of the exports beside it names it, without its parameters:
    /// `super::Row` for a type of the crate, the path of a linked type from the root.
    pub name: String,
    /// What a linked type is generic over, in order, each a parameter of its codec's impls.
    pub parameters: Vec<RecordParameter>,
    /// What the linked type's declaration requires of its parameters, each a predicate of a
    /// `where` clause, which its codec's impls require too.
    pub bounds: Vec<String>,
    /// The end of the module the codec is written into.
    pub place: Place,
    pub shape: RecordShape,
    pub crossing: RecordCrossing,
}

/// How a value of a record's type crosses.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RecordCrossing {
    /// Field by field, the ways functions take and give it: only what crosses a way has that
    /// half of its codec written.
    Bytes { ways: Ways },
    /// A type generic over `lifetimes` lifetimes and nothing else, whose fields borrow: lent to
    /// a function as what each field borrows, which the export holds for the call, or given
    /// back field by field, each as what it borrows, or both.
    Borrowing { lifetimes: usize, ways: Ways },
}

/// Which ways a value crosses: lent to the island, which takes it or borrows it for a call,
/// given back, or both.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ways {
    Lent,
    Given,
    Both,
}

impl Ways {
    /// Both these ways and `other`'s.
    pub fn and(self, other: Ways) -> Ways {
        if self == other { self } else { Ways::Both }
    }

    pub fn lends(self) -> bool {
        matches!(self, Ways::Lent | Ways::Both)
    }

    pub fn gives(self) -> bool {
        matches!(self, Ways::Given | Ways::Both)
    }
}

/// A parameter of a linked type a record's codec is generic over, by the name its declaration
/// gives it, which its bounds name it by.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum RecordParameter {
    /// A type, which crosses by the codec's traits; `sized` where the declaration does not
    /// relax that.
    Type { name: String, sized: bool },
    /// A constant, of the type named.
    Const { name: String, ty: String },
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum RecordShape {
    Struct(Fields),
    /// The variants in the order they are declared, each by its name.
    Enum(Vec<(String, Fields)>),
}

/// The fields of a struct or of a variant, as a pattern names them.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Fields {
    Unit,
    /// How many, by position.
    Tuple(usize),
    Named(Vec<String>),
}
