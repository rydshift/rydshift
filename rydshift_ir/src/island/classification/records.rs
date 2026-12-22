//! The structs and enums whose values cross field by field.

use std::collections::BTreeSet;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::handles::Instances;
use super::homes::{Place, Relay};
use crate::adt::Pointer;
use crate::symbol::SymbolId;

/// The crate a codec is written into, whose codec's traits it implements: the crate classified,
/// or a linked crate, by its name and the source file of its root module.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Writer {
    Own,
    Linked { crate_name: String, root: PathBuf },
}

/// A struct or an enum as the codec of one crate writes it: a type crosses through the codec of
/// every crate whose codec writes a value that holds it.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[serde(deny_unknown_fields)]
pub struct RecordKey {
    pub symbol: SymbolId,
    pub writer: Writer,
}

/// A struct or an enum of plain data whose values cross as bytes: its own half of the codec
/// is written into the module that declares it, or for a linked type into the root of the crate
/// that writes it, where the codec's traits are that crate's own.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Record {
    /// The type as the module the codec is written in names it, without its parameters:
    /// `super::Row` for a type of the crate that writes it, the path of a linked type from the
    /// root.
    pub name: String,
    /// What a linked type is generic over, in order, each a parameter of its codec's impls.
    pub parameters: Vec<RecordParameter>,
    /// What the linked type's declaration requires of its parameters, each a predicate of a
    /// `where` clause, which its codec's impls require too.
    pub bounds: Vec<String>,
    /// The types its fields hold, at what the type is generic over, whose codecs' impls require
    /// more than its parameters' do: one only its own crate can build, written through that
    /// crate's codec, or an associated type of a parameter. Its own impls require the codec of
    /// each. One that crosses through its crate's codec requires that of itself there.
    pub through: Vec<String>,
    /// The linked crates whose types hold a value of this one, a type of the crate that writes
    /// it: their codecs' traits are implemented for it too, through its own.
    pub relays: BTreeSet<String>,
    /// The fields that borrow text the island keeps for the rest of the run, each by the place of
    /// its variant and its own.
    pub run_lived: BTreeSet<(usize, usize)>,
    /// Whether a field borrows anything else for as long as the program runs: the record is then
    /// lent for that long alone.
    pub lasting: bool,
    /// The end of the module the codec is written into.
    pub place: Place,
    /// How the exports of a payload of the type reach a module that names them.
    pub relay: Relay,
    pub codec: RecordCodec,
    /// The records the codec reaches through the fields of the type, each written with it.
    pub uses: BTreeSet<RecordKey>,
}

impl Record {
    /// How a value of the type crosses.
    pub fn crossing(&self) -> RecordCrossing {
        match self.codec {
            RecordCodec::Fields { crossing, .. } => crossing,
            RecordCodec::Bridged { ways, .. } => RecordCrossing::Bytes { ways },
            RecordCodec::Kept { .. } => RecordCrossing::Bytes { ways: Ways::Both },
        }
    }

    /// How many lifetimes the type is generic over.
    pub fn lifetimes(&self) -> usize {
        match self.codec {
            RecordCodec::Kept { lifetimes, .. }
            | RecordCodec::Fields {
                crossing: RecordCrossing::Borrowing { lifetimes, .. },
                ..
            } => lifetimes,
            RecordCodec::Fields {
                crossing: RecordCrossing::Bytes { .. },
                ..
            }
            | RecordCodec::Bridged { .. } => 0,
        }
    }

    /// The record crossing the ways it does and those `other` does, which is the same type as
    /// the same crate writes it.
    pub fn merge(&mut self, other: &Record) -> Result<(), String> {
        let differs = || {
            format!(
                "rydshift: two crates write the codec of `{}` differently; this is a bug in rydshift",
                other.name
            )
        };
        if self.name != other.name || self.place != other.place {
            return Err(differs());
        }
        match (&mut self.codec, &other.codec) {
            (
                RecordCodec::Fields { shape, crossing },
                RecordCodec::Fields {
                    shape: others_shape,
                    crossing: others,
                },
            ) if shape == others_shape => *crossing = crossing.and(*others).ok_or_else(differs)?,
            (
                RecordCodec::Bridged { host, ways },
                RecordCodec::Bridged {
                    host: others_host,
                    ways: others,
                },
            ) if host == others_host => *ways = ways.and(*others),
            (
                RecordCodec::Kept {
                    lifetimes,
                    value,
                    pointer,
                    instances,
                },
                RecordCodec::Kept {
                    lifetimes: others,
                    value: others_value,
                    pointer: others_pointer,
                    instances: others_instances,
                },
            ) if lifetimes == others
                && value == others_value
                && pointer == others_pointer
                && instances == others_instances => {}
            (
                RecordCodec::Fields { .. } | RecordCodec::Bridged { .. } | RecordCodec::Kept { .. },
                _,
            ) => {
                return Err(differs());
            }
        }
        self.uses.extend(other.uses.iter().cloned());
        self.relays.extend(other.relays.iter().cloned());
        Ok(())
    }
}

/// How a record's codec reads and writes a value.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum RecordCodec {
    /// Field by field, crossing as `crossing` says.
    Fields {
        shape: RecordShape,
        crossing: RecordCrossing,
    },
    /// As plain data crossing `ways`, through the codec of the linked crate `host`, which
    /// declares the type and alone can name its fields.
    Bridged { host: String, ways: Ways },
    /// A value the island keeps, generic over `lifetimes` lifetimes, inside a value of another
    /// type, written as its handle. Lent behind a shared reference, or of a type that is `Copy`,
    /// it is read as a copy of the value where it is kept; taken with what holds it, it is moved
    /// out of there. One only a `pointer` with metadata reaches is in no other value but behind a
    /// reference or a box.
    Kept {
        lifetimes: usize,
        value: KeptValue,
        pointer: Pointer,
        /// Whether each value given records the instance of the type it is.
        instances: Instances,
    },
}

/// What a copy of the bits of a value the island keeps is to it.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeptValue {
    /// A value of its own.
    Copy,
    /// The same value, which nothing changes through a shared reference.
    Frozen,
    /// Another, once something changes either through a shared reference.
    Changing,
}

/// How a value of a record's type crosses.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum RecordCrossing {
    /// Field by field, the ways functions take and give it: only what crosses a way has that
    /// half of its codec written.
    Bytes { ways: Ways },
    /// A type generic over `lifetimes` lifetimes and nothing else, whose fields borrow: lent to
    /// a function as what each field borrows, which the export holds for the call, or given
    /// back field by field, each as what it borrows, or both; and read and written whole where
    /// `cells` says a cell holds it.
    Borrowing {
        lifetimes: usize,
        ways: Ways,
        cells: Celled,
    },
}

/// Whether a cell that crosses holds values of a record that borrows, which it reads and writes
/// whole, each field as a cell holds it.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Celled {
    Never,
    Held,
}

impl Celled {
    /// Held where either is.
    pub fn and(self, other: Celled) -> Celled {
        match (self, other) {
            (Celled::Never, Celled::Never) => Celled::Never,
            (Celled::Held, _) | (_, Celled::Held) => Celled::Held,
        }
    }
}

impl RecordCrossing {
    /// The ways a value of the type crosses.
    pub fn ways(self) -> Ways {
        match self {
            RecordCrossing::Bytes { ways } | RecordCrossing::Borrowing { ways, .. } => ways,
        }
    }

    /// Crossing the ways this does and those `other` does, when the two are values of one kind.
    pub fn and(self, other: RecordCrossing) -> Option<RecordCrossing> {
        match (self, other) {
            (RecordCrossing::Bytes { ways }, RecordCrossing::Bytes { ways: others }) => {
                Some(RecordCrossing::Bytes {
                    ways: ways.and(others),
                })
            }
            (
                RecordCrossing::Borrowing {
                    lifetimes,
                    ways,
                    cells,
                },
                RecordCrossing::Borrowing {
                    lifetimes: others_lifetimes,
                    ways: others,
                    cells: other_cells,
                },
            ) if lifetimes == others_lifetimes => Some(RecordCrossing::Borrowing {
                lifetimes,
                ways: ways.and(others),
                cells: cells.and(other_cells),
            }),
            (RecordCrossing::Bytes { .. } | RecordCrossing::Borrowing { .. }, _) => None,
        }
    }
}

/// Which ways a value crosses: lent to the island, which takes it or borrows it for a call,
/// given back, or both.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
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
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum RecordParameter {
    /// A type, which crosses by the codec's traits where a field holds it other than through a
    /// marker or a type of `Record::through` (`read`), and `sized` where the declaration does not
    /// relax that.
    Type {
        name: String,
        sized: bool,
        read: bool,
    },
    /// A constant, of the type named.
    Const { name: String, ty: String },
    /// A lifetime, which a type that borrows declares beside its types.
    Lifetime { name: String },
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum RecordShape {
    Struct(Fields),
    /// The variants in the order they are declared, each by its name.
    Enum(Vec<(String, Fields)>),
}

/// The fields of a struct or of a variant, as a pattern names them.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum Fields {
    Unit,
    /// How many, by position.
    Tuple(usize),
    Named(Vec<String>),
}
