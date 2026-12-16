//! The methods of the standard library's traits a call names.

use crate::std_item::StdTrait;
use crate::std_item::descriptors::DescriptorTrait;
use crate::std_item::fmt::{FmtTrait, Written};
use crate::std_item::hasher::HasherMethod;
use crate::std_item::io::{BufReadMethod, IoReadMethod, IoWriteMethod, SeekMethod};
use crate::std_item::traits::ViewTrait;

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StdTraitMethod {
    pub trait_id: StdTrait,
    pub method: StdTraitMethodName,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum StdTraitMethodName {
    From,
    Into,
    Deref,
    DerefMut,
    IndexMut,
    TryFrom,
    TryInto,
    IntoIterator,
    FromIterator,
    Index,
    Hash,
    /// `FromStr::from_str`, which parses as `str::parse` does.
    FromStr,
    Format(FmtTrait),
    /// `as_ref`, `borrow` and their mutable kin.
    View(ViewTrait),
    ToString,
    ToOwned,
    /// `ToOwned::clone_into` of what generic code knows only is `ToOwned`.
    CloneInto,
    /// `Iterator::sum` and `product` into a type, and `Extend::extend` of one, where a bound
    /// or an impl of the crate's makes them: the resolver makes these calls itself.
    Sum,
    Product,
    Extend,
    /// `Extend::extend_one` and `extend_reserve`, of any impl: the impl's own, or Rust's default
    /// over its `extend` and one that reserves nothing.
    ExtendOne,
    ExtendReserve,
    /// `Any::type_id`.
    TypeId,
    /// `Error::source`.
    Source,
    /// `Error::description`, deprecated, whose default is a text that says so.
    Description,
    /// `Error::cause`, deprecated, whose default is `source`.
    Cause,
    /// A method of `Hasher`.
    Hasher(HasherMethod),
    /// A method of `fmt::Write`.
    Write(Written),
    /// A method of `io::Write`.
    IoWrite(IoWriteMethod),
    /// A method of `io::Read`, `io::BufRead` or `io::Seek`.
    IoRead(IoReadMethod),
    BufRead(BufReadMethod),
    Seek(SeekMethod),
    /// `RangeBounds::start_bound`, `end_bound` or `contains`.
    RangeBounds(RangeBoundsMethod),
    /// `Termination::report`.
    Report,
    /// `Wake::wake` or `wake_by_ref`.
    Wake(WakeMethod),
    /// The one method of a trait of descriptors.
    Descriptor(DescriptorTrait),
    /// `BuildHasher::build_hasher`: a hasher made by the impl.
    BuildHasher,
    /// `BuildHasher::hash_one`: the impl's own, or the hash of the value by a hasher it makes.
    HashOne,
}

/// A method of `Wake`, each of the `Arc` a waker is made of.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WakeMethod {
    /// `wake`, which takes the `Arc`.
    Wake,
    /// `wake_by_ref`, which the trait gives as waking a clone.
    WakeByRef,
}

/// A method of `RangeBounds`.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RangeBoundsMethod {
    StartBound,
    EndBound,
    /// `contains`, which the trait gives as comparing the item with each end.
    Contains,
}

impl RangeBoundsMethod {
    /// The method of `RangeBounds` named `name`.
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "start_bound" => Some(Self::StartBound),
            "end_bound" => Some(Self::EndBound),
            "contains" => Some(Self::Contains),
            _ => None,
        }
    }
}
