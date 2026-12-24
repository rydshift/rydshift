//! The layouts generic code is handed. How Rust sorts depends on the layout of what it sorts,
//! which a generic function cannot know: the code that calls it, or that builds the record of an
//! impl, knows the types it is called at and hands each layout the callee needs.

use std::collections::BTreeMap;

use super::symbol::{CrateKey, SymbolId};
use super::types::IntType;

pub mod measure;
pub mod recipe;

use measure::UnsizedMeasure;
use recipe::{LayoutRecipe, MemoryLayout};

/// What Rust's sorts read of the type they sort, which decides how they compare: its size in
/// bytes, whether it is `Copy`, and whether it is `Freeze`; whether it has no drop glue, which
/// `mem::needs_drop` reads; its name, as rustc writes it, which
/// `PhantomData`'s `Debug` writes; its identity, rustc's `TypeId` hash of it, which generic code
/// that names a type it builds is handed; and what composing a type built of it reads
/// (`recipe.rs`).
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct TypeLayout {
    pub memory: MemoryLayout,
    pub copy: bool,
    pub freeze: bool,
    pub drop_free: bool,
    pub name: String,
    pub identity: super::call::TypeIdentity,
    /// How `mem::discriminant` reads this type. A non-enum has the single `u8` value zero.
    pub discriminant: DiscriminantLayout,
    /// How a value of this type, unsized, is measured, where it is one: `memory` is then the
    /// layout of what lies before its unsized part.
    pub measure: Option<UnsizedMeasure>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct DiscriminantLayout {
    pub int: IntType,
    /// Each enum variant's source name and discriminant. Empty for a non-enum.
    pub variants: Vec<DiscriminantVariant>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct DiscriminantVariant {
    pub name: String,
    pub magnitude: u128,
    pub negative: bool,
}

/// A layout a site hands on, as the item the site is in knows it.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub enum ArgumentLayout {
    Known(Box<TypeLayout>),
    /// One of the layouts the item was handed, by its position among what the item needs.
    Need(usize),
    /// One of the layouts a call of a trait's method hands the member of a record that meets it,
    /// by its position among what the method requires (`Layouts::requirements`): one built from
    /// the method's own type parameters, which only the call knows. Or one a use of a bound of an
    /// associated type generic over parameters of its own hands the record's member of the bound,
    /// among what the type requires: one built from its own parameters, which only the use knows.
    Requirement(usize),
    /// A layout composed of what the item knows and is handed (`recipe.rs`).
    Composed(Box<ComposedLayout>),
    /// A layout looked up in the program's table (`IdentityEntry::layout`) by what the identity
    /// of its type is looked up by: that of a type built of parameters that neither one site nor
    /// another knows all of, a method's of an impl's and its own both, which no layout of its
    /// parts composes, as that of a projection.
    Tabled(Box<ComposedIdentity>),
    /// One of the layouts of the own type parameters of `member`, a method of the program's impl
    /// of another crate's trait, by position, which the call the method is reached under hands
    /// while it runs (`body::Framing`): that crate's own calls of the method hand none.
    Framed {
        member: crate::symbol::SymbolId,
        position: usize,
    },
    /// A layout nothing can hand on: only a hash map reads one there, to grow, and it grows as
    /// for entries of four bytes or more.
    Unknown,
    /// The layout of a type that does not exist at the site: what a call of a trait's method
    /// hands for a requirement of an impl it does not select, whose bounds that call does not
    /// meet. Only that impl's members read it, so nothing does.
    Unread,
}

/// The key a frame names `member` by, the same at the call that hands it and in the method.
pub fn frame_key(member: crate::symbol::SymbolId) -> String {
    format!("{:016x}:{}", member.krate.0, member.index)
}

/// A layout composed of what the item knows and is handed, and where generic code may read the
/// identity of the type it is of, what that identity is looked up by.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct ComposedLayout {
    pub recipe: LayoutRecipe,
    pub identity: Option<ComposedIdentity>,
}

/// What the identity of a composed type is looked up by in the program's table
/// (`IdentityEntry`): rustc's hash of the type as the item writes it, of its parameters, and the
/// identities of the atoms its instances differ by, which the item is handed.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct ComposedIdentity {
    pub template: super::call::TypeIdentity,
    pub atoms: Vec<ArgumentLayout>,
}

/// rustc's identity of one instance of a composed type the program's code reads the identity
/// of: the instance's template and its atoms' identities, which key it, and its own, with its
/// layout where generic code is handed that from the table (`ArgumentLayout::Tabled`).
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct IdentityEntry {
    pub template: super::call::TypeIdentity,
    pub atoms: Vec<super::call::TypeIdentity>,
    pub identity: super::call::TypeIdentity,
    pub layout: Option<TypeLayout>,
    /// The instance's codec, where generic code is handed it from the table: a type of both an
    /// impl's parameters and its method's own that a worker's message of the method names.
    #[serde(default)]
    pub codec: Option<CodecArgument>,
}

impl IdentityEntry {
    /// What the entry is looked up by.
    pub fn key(&self) -> (super::call::TypeIdentity, &[super::call::TypeIdentity]) {
        (self.template, &self.atoms)
    }
}

/// Where the layouts a call, a proof or a record's member hands on are kept: in the table of
/// the crate it is written in.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LayoutSite {
    pub krate: CrateKey,
    pub index: usize,
}

/// The layouts a crate's items need and hand on.
#[derive(serde::Serialize, serde::Deserialize, Clone, Default, Debug)]
pub struct Layouts {
    /// The layouts each function and each impl's record is handed, when it is any: whether
    /// each must be, or may be missing where nothing can hand it.
    #[serde(with = "pairs")]
    pub needs: BTreeMap<SymbolId, Vec<bool>>,
    /// What each site hands on, by its index.
    pub sites: Vec<Vec<ArgumentLayout>>,
    /// The site of what the record of an impl hands each function a member of it calls: one of
    /// the impl's methods, or a method its trait provides.
    #[serde(with = "pairs")]
    pub members: BTreeMap<(SymbolId, SymbolId), usize>,
    /// The layouts each call of a trait's method hands it, by the method: those of the types
    /// built from the method's own type parameters that its default or a local impl's method
    /// needs, whether each must be handed. Also, by an associated type generic over parameters of
    /// its own, those each use of a bound of it hands the record's member of the bound: of the
    /// types built from its own parameters that the impls' proofs of its bounds need.
    #[serde(with = "pairs")]
    pub requirements: BTreeMap<SymbolId, Vec<bool>>,
    /// The types each function is handed the codec of: each a type parameter, or a projection
    /// of them, that the messages of a worker it spawns, or of what it calls, name. By an
    /// associated type generic over parameters of its own, those each use of a bound of it hands
    /// the record's member of the bound, of its own parameters.
    #[serde(with = "pairs")]
    pub codecs: BTreeMap<SymbolId, Vec<super::types::Type>>,
    /// What each call of a function that is handed codecs hands it, by the call's site.
    #[serde(with = "pairs")]
    pub codec_sites: BTreeMap<usize, Vec<HandedCodec>>,
    /// The types each method of an impl looks the codec of up in the program's table, by the
    /// identity they compose: each built of the impl's parameters and the method's own, which
    /// neither the impl's record nor a call of the trait's method hands whole.
    #[serde(with = "pairs", default)]
    pub tabled_codecs: BTreeMap<SymbolId, Vec<(super::types::Type, ComposedIdentity)>>,
    /// The methods that read layouts from the frame of the call they run under
    /// (`ArgumentLayout::Framed`): a call frames what it hands only these.
    #[serde(default)]
    pub framed: Vec<SymbolId>,
}

/// The codec a call hands its callee for one of its type parameters: of the type the call puts
/// there, with the proofs of what a decoded value of it keeps and of what that type implements
/// of `Hash`, `PartialEq`, `Ord`, `PartialOrd` and `BuildHasher`, which a collection keyed by it
/// keeps.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct CodecArgument {
    pub ty: super::types::Type,
    pub proofs: Vec<super::call::Proof>,
}

/// What a call hands for one of its callee's codecs.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum HandedCodec {
    Of(CodecArgument),
    /// The codec of a type that does not exist at the call, as `ArgumentLayout::Unread`: a
    /// requirement of an impl the call does not select, which nothing reads.
    Unread,
}

impl Layouts {
    /// The types `symbol` is handed the codecs of.
    pub fn codecs(&self, symbol: SymbolId) -> &[super::types::Type] {
        self.codecs.get(&symbol).map_or(&[], Vec::as_slice)
    }

    /// The types `symbol` looks the codec of up in the program's table, by what keys each.
    pub fn tabled_codecs(&self, symbol: SymbolId) -> &[(super::types::Type, ComposedIdentity)] {
        self.tabled_codecs.get(&symbol).map_or(&[], Vec::as_slice)
    }

    /// What the call of the site `index` hands for its callee's codecs.
    pub fn codec_site(&self, index: usize) -> &[HandedCodec] {
        self.codec_sites.get(&index).map_or(&[], Vec::as_slice)
    }

    /// The layouts `symbol` is handed: whether each must be.
    pub fn needs(&self, symbol: SymbolId) -> &[bool] {
        self.needs.get(&symbol).map_or(&[], Vec::as_slice)
    }

    pub fn site(&self, index: usize) -> Option<&[ArgumentLayout]> {
        self.sites.get(index).map(Vec::as_slice)
    }

    /// The layouts each call of the trait method `method` hands it: whether each must be.
    pub fn requirement(&self, method: SymbolId) -> &[bool] {
        self.requirements.get(&method).map_or(&[], Vec::as_slice)
    }

    /// The site of what the record of `implementation` hands `function`.
    pub fn member(&self, implementation: SymbolId, function: SymbolId) -> Option<usize> {
        self.members.get(&(implementation, function)).copied()
    }
}

/// A map written as the sequence of its entries, whose keys a format of string keys cannot
/// write.
mod pairs {
    use std::collections::BTreeMap;

    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<K: Serialize, V: Serialize, S: Serializer>(
        map: &BTreeMap<K, V>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(map.iter())
    }

    pub fn deserialize<'de, K, V, D>(deserializer: D) -> Result<BTreeMap<K, V>, D::Error>
    where
        K: Deserialize<'de> + Ord,
        V: Deserialize<'de>,
        D: Deserializer<'de>,
    {
        Vec::<(K, V)>::deserialize(deserializer).map(|entries| entries.into_iter().collect())
    }
}
