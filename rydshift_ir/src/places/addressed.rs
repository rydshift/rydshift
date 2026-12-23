//! The types whose shared references a crate keeps as the places they were made of, and what each
//! crate whose functions its code calls keeps of those it takes and gives.

use std::collections::BTreeMap;

use crate::item::{Function, Trait};
use crate::symbol::CrateKey;
use crate::types::Type;
use crate::{Crate, Origin};

/// The types a crate holds a shared reference to as the place it was made of, with that place's
/// address, where TypeScript or Swift hold a value of the type by value: those whose addresses the
/// crate reads through a pointer made of such a reference. A crate is generated again with the
/// types a generation refused added, until none is.
#[derive(serde::Serialize, serde::Deserialize, Default, Clone, PartialEq, Eq, Debug)]
pub struct Addressed {
    read: Vec<Type>,
    /// Those the crate reads no address of, but hands to code that may: a pointer to one is made of
    /// its place where that has a name, and is none a generation refuses.
    kept: Vec<Type>,
}

impl Addressed {
    /// Whether a shared reference to `pointee` is addressed.
    pub fn holds(&self, pointee: &Type) -> bool {
        self.read.contains(pointee) || self.kept.contains(pointee)
    }

    /// This set with every type of `other`.
    pub fn joined(&self, other: &Addressed) -> Addressed {
        self.grown(other.read.clone(), other.kept.clone())
            .unwrap_or_else(|| self.clone())
    }

    /// Each type of the set the crate reads the address of a pointer to.
    pub fn types(&self) -> &[Type] {
        &self.read
    }

    /// Each type of the set: those whose addresses are read, then those only kept.
    pub fn every(&self) -> impl Iterator<Item = &Type> {
        self.read.iter().chain(&self.kept)
    }

    /// This set with the types of `refused` and of `kept`, where they add any.
    pub fn grown(&self, refused: Vec<Type>, kept: Vec<Type>) -> Option<Addressed> {
        let mut grown = self.clone();
        for ty in refused {
            if !grown.read.contains(&ty) {
                grown.read.push(ty);
            }
        }
        for ty in kept {
            if !grown.holds(&ty) {
                grown.kept.push(ty);
            }
        }
        (grown.read.len() > self.read.len() || grown.kept.len() > self.kept.len()).then_some(grown)
    }
}

/// What a crate keeps of shared references, and what each crate it links does of those its
/// functions take and give: code calls another crate's function as that crate generated it.
#[derive(Clone, Debug)]
pub struct CrateAddresses {
    /// What the crate's own code keeps, which every crate it links keeps of its own.
    own: Addressed,
    key: CrateKey,
    /// Whether code another crate generated apart from it calls its functions, as a published
    /// translation's: those take and give values.
    published: bool,
    /// What each crate it links keeps; none for a published one.
    linked: BTreeMap<CrateKey, Option<Addressed>>,
}

impl CrateAddresses {
    /// What `krate` keeps before its generation refuses any: what the crates it links keep.
    pub fn of(krate: &Crate) -> CrateAddresses {
        let linked: BTreeMap<CrateKey, Option<Addressed>> = krate
            .linked
            .iter()
            .map(|linked| {
                let kept = (!published(&linked.origin)).then(|| linked.addressed.clone());
                (linked.key, kept)
            })
            .collect();
        let own = linked
            .values()
            .flatten()
            .fold(Addressed::default(), |joined, kept| joined.joined(kept));
        CrateAddresses {
            own,
            key: krate.key,
            published: published(&krate.origin),
            linked,
        }
    }

    /// What the crate's own code keeps.
    pub fn own(&self) -> &Addressed {
        &self.own
    }

    /// These with the crate's own grown by `refused` and `kept`, where they add any.
    pub fn grown(&self, refused: Vec<Type>, kept: Vec<Type>) -> Option<CrateAddresses> {
        let own = self.own.grown(refused, kept)?;
        Some(CrateAddresses {
            own,
            ..self.clone()
        })
    }

    /// Whether `function` takes and gives a shared reference to `pointee` as the place it was
    /// made of, as the crate that generated it keeps them.
    pub fn signature_holds(&self, function: &Function, pointee: &Type) -> bool {
        self.kept_of(function.symbol.krate, function.reachable)
            .is_some_and(|kept| kept.holds(pointee))
    }

    /// Whether the methods of `trait_item`, which every impl of it meets, take and give a shared
    /// reference to `pointee` as the place it was made of, as the crate that declares it keeps them.
    pub fn trait_holds(&self, trait_item: &Trait, pointee: &Type) -> bool {
        self.kept_of(trait_item.symbol.krate, trait_item.reachable)
            .is_some_and(|kept| kept.holds(pointee))
    }

    /// Whether the crate `krate`, one this one links, writes a shared reference to `pointee` as the
    /// place it was made of inside what its functions take and give.
    pub fn crate_holds(&self, krate: CrateKey, pointee: &Type) -> bool {
        self.kept_of(krate, false)
            .is_some_and(|kept| kept.holds(pointee))
    }

    /// Whether what the methods of `trait_item` keep is this generation's to add to.
    pub fn trait_grows(&self, trait_item: &Trait) -> bool {
        trait_item.symbol.krate == self.key && !(self.published && trait_item.reachable)
    }

    /// What the crate `krate` keeps of what an item of it takes and gives, `reachable` from
    /// outside it or not. `None` where the item takes and gives values.
    fn kept_of(&self, krate: CrateKey, reachable: bool) -> Option<&Addressed> {
        if krate == self.key {
            (!(self.published && reachable)).then_some(&self.own)
        } else {
            self.linked.get(&krate).and_then(Option::as_ref)
        }
    }
}

/// Whether code generated apart from a crate of `origin` calls its functions.
fn published(origin: &Origin) -> bool {
    match origin {
        Origin::Published(_) | Origin::Package { published: Some(_) } => true,
        Origin::Package { published: None } | Origin::Dependency { .. } => false,
    }
}
