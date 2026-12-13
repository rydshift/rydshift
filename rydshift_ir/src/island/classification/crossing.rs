//! How the values of a function cross to an island and back.

use super::shape::{Part, Shape};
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
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Lend {
    /// The value itself, which the function takes.
    Owned,
    /// The value itself, which holds values the island keeps: the export moves each out of
    /// where it is kept as it reads the value around it.
    Taken(Taken),
    /// What the parameter borrows is held by the export and lent for the call: the
    /// parameter is a shared reference, or is made of them.
    Lent,
    /// The parameter is a shared reference to a value that borrows: the export lends that value
    /// as it lends `Lent`'s, holds it for the call, and hands the function a reference to it.
    Referenced,
    /// The parameter is a shared slice whose elements borrow: the export lends each element as
    /// it lends `Lent`'s, holds them for the call, and hands the function the slice of them.
    LentElements,
    /// As `Lent`, but what the export holds is kept for the rest of the run: a value the island
    /// keeps that the function gives back may borrow it, for as long as the program holds it.
    Kept,
    /// The parameter is a mutable reference: what it borrows is held by the export, lent to
    /// be changed, and written back when the call ends, however it ends.
    Changed,
    /// As `Changed`, of what holds values the island keeps: each is the function's for the call,
    /// and those it leaves are written back as new handles.
    ChangedParts(Taken),
    /// The parameter is a reference to a value the island keeps that may store what another
    /// parameter borrows: what the call keeps, the value keeps from then on too.
    Storing(Borrowed),
    /// The parameter is a value the island keeps, or a reference to one: the export reads
    /// the handle the host holds it by.
    Handle(Access),
    /// The parameter is a shared reference, through this many more shared references, to a
    /// value the island keeps: the export borrows it where it is kept and lends a reference to
    /// that borrow through as many.
    HandleReferenced(u32),
    /// The parameter borrows a slice of values the island keeps: the export reads where the
    /// elements are and how many, and lends the slice there.
    Elements(Borrowed),
    /// The parameter is a formatter: the export reads how it formats, lends a formatter of
    /// the same options, and writes back what was written to it when the call ends, however
    /// it ends.
    Formatter,
    /// The parameter is a value of the program's, of the function's slot at this place, or a
    /// reference to one: the export reads the entry the program holds it by in the call, and
    /// hands the function a proxy of it.
    Proxy { slot: usize, access: Access },
}

/// How a function is handed a value the island keeps.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Access {
    /// The value itself, which the host gives back.
    Moved,
    /// A copy of a value whose type is `Copy`, read where the host keeps holding it.
    Copied,
    Shared,
    Mutable,
}

/// How a borrow is made: to read, or to change, as a slice of values the island keeps is lent.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Borrowed {
    Shared,
    Mutable,
}

/// How a part of what a function gives back is written for the host.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum GivenPart {
    /// As bytes, through its codec, by value: what holds an `io::Error` keeps the error's
    /// payload in the island, and what holds a `FromUtf8Error` gives up its bytes.
    Encoded,
    /// A reference to an error trait object, kept as where it is for the host to format and ask
    /// for its source.
    ShownError,
    /// A value the island keeps, written as the handle the host holds it by from then on.
    Handle,
    /// As bytes, through its codec, by value, with each value the island keeps in it written as
    /// the handle the host holds it by from then on.
    Held,
    /// A reference to a value the island keeps, written as where the value is.
    Shown,
    /// A slice of values the island keeps, written as where its elements are and how many.
    ShownElements,
    /// A value of the program's, of the function's slot at this place, held by a proxy: the
    /// program takes back the value its entry holds.
    Proxy { slot: usize },
}

impl Part for GivenPart {
    const ENCODED: Self = GivenPart::Encoded;
}

/// How what a function gives back is written for the host.
pub type Given = Shape<GivenPart>;

impl Given {
    pub const HANDLE: Given = Shape::Part(GivenPart::Handle);
}

/// How an export reads a part of a value the function is handed, or is lent to change.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum TakenPart {
    /// From its bytes, through its codec.
    Encoded,
    /// From its bytes, through its codec, with each value the island keeps in it by the handle
    /// the host gives up.
    Held,
    /// A value the island keeps, by the handle the host gives up.
    Moved,
    /// A value the island keeps of a type that is `Copy`, copied out of where the host keeps
    /// holding it.
    Copied,
}

impl Part for TakenPart {
    const ENCODED: Self = TakenPart::Encoded;
}

/// How an export reads a value the function is handed, or is lent to change.
pub type Taken = Shape<TakenPart>;

impl Taken {
    /// How what the function leaves of the value is written back.
    pub fn given_back(&self) -> Given {
        self.map(&|part| match part {
            TakenPart::Encoded => GivenPart::Encoded,
            TakenPart::Held => GivenPart::Held,
            TakenPart::Moved | TakenPart::Copied => GivenPart::Handle,
        })
    }
}
