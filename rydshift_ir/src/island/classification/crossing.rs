//! How the values of a function cross to an island and back.

use super::handles::InstanceRecord;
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

    /// The positions of the parameters lent to change whose changes go home once the last value
    /// the call gives that borrows them is dropped, in place of when the call ends.
    pub fn goes_home(&self) -> Vec<u32> {
        let Crossing::Bytes { params, .. } = self else {
            return Vec::new();
        };
        params
            .iter()
            .zip(0_u32..)
            .filter(|(lend, _)| {
                matches!(
                    lend,
                    Lend::Lent {
                        changed: true,
                        held: HeldFor::Values
                    }
                )
            })
            .map(|(_, position)| position)
            .collect()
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
    /// The parameter borrows: each value a reference in it refers to is read into a place the
    /// export holds, and what holds the references is made around them. Where it is `changed`
    /// through any of them, what the call leaves is written back when it ends, however it ends.
    Lent { changed: bool, held: HeldFor },
    /// The parameter is a mutable reference to what holds values the island keeps: each is the
    /// function's for the call,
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
    /// hands the function a proxy of it, held for as long as `held` says: one lent by shared
    /// reference that what the call gives may borrow is kept, and its entry with it, until the
    /// last such value is dropped.
    Proxy {
        slot: usize,
        access: Access,
        held: HeldFor,
    },
}

/// For how long an export holds what it lends.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HeldFor {
    Call,
    /// For the call, whose answer may refer to the values the island keeps in what is lent.
    Answer,
    /// As long as any value the island keeps that the call gives, which may borrow it.
    Values,
    /// For the rest of the run, as the parameter borrows for that long.
    Run,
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

/// How an export gives back a shared reference to a sized value it was lent behind one: as the
/// value, or, where the crate reads addresses, also after its answer as where in its arguments
/// that value was read, so the program gives its own reference (`rydshift_island`'s
/// `wire/lent_values.rs`).
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LentValues {
    #[default]
    Copied,
    Placed,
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
    /// A value the island keeps, written as the handle the host holds it by from then on,
    /// having recorded its instance where its type's are recorded.
    Handle(InstanceRecord),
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
    /// A mutable reference into what the function was lent to change, written as where it refers
    /// there, which the program finds in its own value.
    Place,
}

impl Part for GivenPart {
    const ENCODED: Self = GivenPart::Encoded;
}

/// How what a function gives back is written for the host.
pub type Given = Shape<GivenPart>;

impl Given {
    pub const HANDLE: Given = Shape::Part(GivenPart::Handle(InstanceRecord::Unrecorded));
}

/// How an export reads a part of a value the function is handed, or is lent to change.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum TakenPart {
    /// From its bytes, through its codec.
    Encoded,
    /// From its bytes, through its codec, with each value the island keeps in it by the handle
    /// the host gives up.
    Held,
    /// A value the island keeps, by the handle the host gives up. What is left of it is given
    /// back recording its instance as the record says.
    Moved(InstanceRecord),
    /// A value the island keeps of a type that is `Copy`, copied out of where the host keeps
    /// holding it.
    Copied(InstanceRecord),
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
            TakenPart::Moved(record) | TakenPart::Copied(record) => {
                GivenPart::Handle(record.clone())
            }
        })
    }
}
