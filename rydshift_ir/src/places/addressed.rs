//! The types whose shared references a crate keeps as the places they were made of, and what each
//! crate whose functions its code calls keeps of those it takes and gives.

use std::collections::{BTreeMap, HashSet};

use crate::Crate;
use crate::generics::{GenericParamId, Generics};
use crate::item::{Function, Item, Trait};
use crate::symbol::{CrateKey, SymbolId};
use crate::types::{Type, Unmapped};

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
    /// The types whose boxes the crate holds as cells, each a place of its own, where the back end
    /// holds another box as the value in it.
    #[serde(default)]
    cells: Vec<Type>,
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
            .with_cells(other.cells.clone())
    }

    /// Whether a box of `held` is a cell.
    pub fn cells_box(&self, held: &Type) -> bool {
        self.cells.contains(held)
    }

    /// Each type whose box is a cell.
    pub fn cells(&self) -> &[Type] {
        &self.cells
    }

    /// This set with the boxes of `cells` cells too.
    pub fn with_cells(mut self, cells: Vec<Type>) -> Addressed {
        for held in cells {
            if !self.cells.contains(&held) {
                self.cells.push(held);
            }
        }
        self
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

    /// This set with each item its types name named by the id `map` gives it, as another build
    /// numbers it: `Err` with the first part of a type it has no name for.
    pub fn rekeyed(
        &self,
        map: &dyn Fn(SymbolId) -> Option<SymbolId>,
    ) -> Result<Addressed, Unmapped> {
        let each = |types: &[Type]| {
            types
                .iter()
                .map(|ty| ty.rekeyed(map))
                .collect::<Result<Vec<Type>, Unmapped>>()
        };
        Ok(Addressed {
            read: each(&self.read)?,
            kept: each(&self.kept)?,
            cells: each(&self.cells)?,
        })
    }

    /// Whether the set has no type.
    pub fn is_empty(&self) -> bool {
        self.read.is_empty() && self.kept.is_empty() && self.cells.is_empty()
    }
}

/// What a crate keeps of shared references, and what each crate it links does of those its
/// functions take and give: code calls another crate's function as that crate generated it. A
/// published translation's functions keep them as its own code does, which its registry entry
/// says to the programs that import it (`PublishedAddressed`).
#[derive(Clone, Debug)]
pub struct CrateAddresses {
    /// What the crate's own code keeps, which every crate it links keeps of its own.
    own: Addressed,
    key: CrateKey,
    /// What each crate it links keeps.
    linked: BTreeMap<CrateKey, Addressed>,
    /// The type parameters of the crate's own items that may stand for an unsized type.
    may_be_unsized: HashSet<GenericParamId>,
}

/// The generics `item` and what it declares have.
fn declared_generics(item: &Item) -> Vec<&Generics> {
    let own = match item {
        Item::Function(function) => Some(&function.generics),
        Item::Adt(adt) => Some(&adt.generics),
        Item::TypeAlias(alias) => Some(&alias.generics),
        Item::Impl(implementation) => Some(&implementation.generics),
        Item::Trait(trait_item) => Some(&trait_item.generics),
        Item::Constant(_) => None,
    };
    let required = match item {
        Item::Trait(trait_item) => trait_item.methods.as_slice(),
        Item::Function(_)
        | Item::Adt(_)
        | Item::TypeAlias(_)
        | Item::Impl(_)
        | Item::Constant(_) => &[],
    };
    own.into_iter()
        .chain(
            item.functions()
                .into_iter()
                .map(|function| &function.generics),
        )
        .chain(required.iter().map(|method| &method.generics))
        .collect()
}

impl CrateAddresses {
    /// What `krate` keeps before its generation refuses any: what the crates it links keep, and
    /// what a generation of it whole kept where the crates that link it were generated against that.
    pub fn of(krate: &Crate) -> CrateAddresses {
        let linked: BTreeMap<CrateKey, Addressed> = krate
            .linked
            .iter()
            .map(|linked| (linked.key, linked.addressed.clone()))
            .collect();
        let own = linked
            .values()
            .fold(krate.addressed.clone(), |joined, kept| joined.joined(kept));
        CrateAddresses {
            own,
            key: krate.key,
            linked,
            may_be_unsized: krate
                .modules
                .iter()
                .flat_map(|module| &module.items)
                .flat_map(declared_generics)
                .flat_map(|generics| &generics.params)
                .filter(|param| param.may_be_unsized)
                .map(|param| param.id.clone())
                .collect(),
        }
    }

    /// Whether `held` is a type parameter of the crate's that may stand for an unsized type.
    pub fn may_be_unsized(&self, held: &Type) -> bool {
        matches!(held, Type::Parameter(param) if self.may_be_unsized.contains(param))
    }

    /// What the crate's own code keeps.
    pub fn own(&self) -> &Addressed {
        &self.own
    }

    /// These with the boxes of `cells` cells in the crate's own code.
    pub fn with_cells(self, cells: Vec<Type>) -> CrateAddresses {
        CrateAddresses {
            own: self.own.with_cells(cells),
            ..self
        }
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
        self.kept_of(function.symbol.krate)
            .is_some_and(|kept| kept.holds(pointee))
    }

    /// Whether the methods of `trait_item`, which every impl of it meets, take and give a shared
    /// reference to `pointee` as the place it was made of, as the crate that declares it keeps them.
    pub fn trait_holds(&self, trait_item: &Trait, pointee: &Type) -> bool {
        self.kept_of(trait_item.symbol.krate)
            .is_some_and(|kept| kept.holds(pointee))
    }

    /// Whether the crate `krate`, one this one links, writes a shared reference to `pointee` as the
    /// place it was made of inside what its functions take and give.
    pub fn crate_holds(&self, krate: CrateKey, pointee: &Type) -> bool {
        self.kept_of(krate).is_some_and(|kept| kept.holds(pointee))
    }

    /// Whether what the methods of `trait_item` keep is this generation's to add to.
    pub fn trait_grows(&self, trait_item: &Trait) -> bool {
        trait_item.symbol.krate == self.key
    }

    /// What the crate `krate` keeps of what an item of it takes and gives: `None` for a crate this
    /// one does not link.
    fn kept_of(&self, krate: CrateKey) -> Option<&Addressed> {
        if krate == self.key {
            Some(&self.own)
        } else {
            self.linked.get(&krate)
        }
    }
}
