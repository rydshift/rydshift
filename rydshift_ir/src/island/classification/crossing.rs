//! How the values of a function cross to an island and back.

use crate::island::home::{Convention, DirectParam, Scalar};

/// How the values of a function cross to an island and back.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Crossing {
    /// Each is one value of the machine, or, where the island shares the program's memory, a
    /// slice of them or text it borrows: the export takes and gives them as they are.
    Direct {
        params: Vec<DirectParam>,
        output: Option<Scalar>,
    },
    /// The arguments are bytes the export reads, and so is its answer. Each parameter is
    /// read into a value the export holds, and handed to the function or lent to it.
    Bytes { params: Vec<Lend>, output: Given },
}

impl Crossing {
    pub fn convention(&self) -> Convention {
        match self {
            Crossing::Direct { .. } => Convention::Direct,
            Crossing::Bytes { .. } => Convention::Bytes,
        }
    }
}

/// How an export hands a function a value it read.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lend {
    /// The value itself, which the function takes.
    Owned,
    /// What the parameter borrows is held by the export and lent for the call: the
    /// parameter is a shared reference, or is made of them.
    Lent,
    /// The parameter is a mutable reference: what it borrows is held by the export, lent to
    /// be changed, and written back when the call ends, however it ends.
    Changed,
    /// The parameter is a value the island keeps, or a reference to one: the export reads
    /// the handle the host holds it by.
    Handle(Access),
    /// The parameter borrows a slice of values the island keeps: the export reads where the
    /// elements are and how many, and lends the slice there.
    Elements(Borrowed),
    /// The parameter is a formatter: the export reads how it formats, lends a formatter of
    /// the same options, and writes back what was written to it when the call ends, however
    /// it ends.
    Formatter,
}

/// How a function is handed a value the island keeps.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Access {
    /// The value itself, which the host gives back.
    Moved,
    /// A copy of a value whose type is `Copy`, read where the host keeps holding it.
    Copied,
    Shared,
    Mutable,
}

/// How a slice of values the island keeps is lent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Borrowed {
    Shared,
    Mutable,
}

/// How what a function gives back is written for the host.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Given {
    /// As bytes, through its codec, by value: what holds an `io::Error` keeps the error's
    /// payload in the island, and what holds a `FromUtf8Error` gives up its bytes.
    Encoded,
    /// A reference to an error trait object, kept as where it is for the host to format and ask
    /// for its source.
    ShownError,
    /// A value the island keeps, written as the handle the host holds it by from then on.
    Handle,
    /// A reference to a value the island keeps, written as where the value is.
    Shown,
    /// A slice of values the island keeps, written as where its elements are and how many.
    ShownElements,
    /// An option of what is given.
    Option(Box<Given>),
    /// A result of what is given on each side.
    Result(Box<Given>, Box<Given>),
    /// A tuple of what is given in each field, one of them at least no bytes alone.
    Tuple(Vec<Given>),
    /// A vector, each element given as this, then its capacity as its codec writes it.
    Vec(Box<Given>),
    /// A box of what is given.
    Box(Box<Given>),
    /// An array, each element given as this.
    Array(Box<Given>),
}

impl Given {
    /// Whether what is given is bytes and nothing else.
    pub fn is_encoded(&self) -> bool {
        *self == Given::Encoded
    }
}
