//! The types whose shared references a crate keeps as the places they were made of, and what each
//! crate whose functions its code calls keeps of those it takes and gives.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use crate::generics::{GenericParamId, Generics, ParamOwner};
use crate::item::{Function, Item, Trait};
use crate::symbol::{CrateKey, SymbolId};
use crate::types::{Type, Unmapped};
use crate::{Crate, Origin};

use super::asked::{AddressedKind, Asked, Asking};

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

    /// This set without the types that name a type parameter of a crate `known` does not know: one
    /// no code of a crate that links none of its declaring crate has a value of.
    fn known_to(&self, known: &BTreeSet<CrateKey>) -> Addressed {
        let each = |types: &[Type]| {
            types
                .iter()
                .filter(|ty| names_known(ty, known))
                .cloned()
                .collect()
        };
        Addressed {
            read: each(&self.read),
            kept: each(&self.kept),
            cells: each(&self.cells),
        }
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

/// Whether every type parameter `ty` names is one an item of the crates `known` declares, or no item
/// of a crate's.
pub(super) fn names_known(ty: &Type, known: &BTreeSet<CrateKey>) -> bool {
    let mut named = Vec::new();
    ty.collect_parameters(&mut named);
    named.iter().all(|param| match param.owner {
        ParamOwner::Item(owner) => known.contains(&owner.krate),
        ParamOwner::Library(_) | ParamOwner::Placeholder(_) => true,
    })
}

/// What a crate's own code keeps, and what generating it asks of that.
#[derive(Clone, Debug)]
pub struct OwnAddressed {
    set: Addressed,
    asking: Asking,
}

impl OwnAddressed {
    /// Whether a shared reference to `pointee` is addressed.
    pub fn holds(&self, pointee: &Type) -> bool {
        let held = self.set.holds(pointee);
        if !held {
            self.asking.held(pointee);
        }
        held
    }

    /// Whether a box of `held` is a cell.
    pub fn cells_box(&self, held: &Type) -> bool {
        let cell = self.set.cells_box(held);
        if !cell {
            self.asking.cell(held);
        }
        cell
    }

    /// Whether it keeps the places of references to any type of `kind`.
    pub fn holds_any(&self, kind: AddressedKind) -> bool {
        let held = self.set.every().any(|ty| kind.has(ty));
        if !held {
            self.asking.kind(kind);
        }
        held
    }

    /// What it keeps.
    pub fn set(&self) -> &Addressed {
        &self.set
    }

    /// What was asked of it that it does not keep.
    pub fn asked(&self) -> Asked {
        self.asking.asked()
    }

    /// The same, keeping `set`, a set grown from its own.
    fn keeping(&self, set: Addressed) -> OwnAddressed {
        OwnAddressed {
            set,
            asking: self.asking.clone(),
        }
    }
}

/// What a crate keeps of shared references, and what each crate it links does of those its
/// functions take and give. The crates a build generates keep them alike: what one keeps, each
/// does, and the build generates them until they agree. A published translation was generated
/// before, and code calls its functions as it generated them. A published translation's functions keep them as its own code does, which its registry entry
/// says to the programs that import it (`PublishedAddressed`).
#[derive(Clone, Debug)]
pub struct CrateAddresses {
    /// What the crate's own code keeps, and that of each crate generated with it, what each crate
    /// it links keeps among it.
    own: OwnAddressed,
    key: CrateKey,
    /// The crate, and those it links that the build generates.
    alike: BTreeSet<CrateKey>,
    /// What each published translation it links keeps.
    published: BTreeMap<CrateKey, Addressed>,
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
        let mut alike = BTreeSet::from([krate.key]);
        let mut published = BTreeMap::new();
        for linked in &krate.linked {
            match &linked.origin {
                Origin::Published(_) => {
                    published.insert(linked.key, linked.addressed.clone());
                }
                Origin::Package { .. } | Origin::Dependency { .. } => {
                    alike.insert(linked.key);
                }
            }
        }
        // What the program keeps may name what only a crate that links this one declares.
        let known: BTreeSet<CrateKey> = alike.iter().chain(published.keys()).copied().collect();
        let own = krate
            .linked
            .iter()
            .fold(krate.addressed.known_to(&known), |joined, linked| {
                joined.joined(&linked.addressed)
            });
        CrateAddresses {
            own: OwnAddressed {
                set: own,
                asking: Asking::of(known),
            },
            key: krate.key,
            alike,
            published,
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

    /// The types whose addresses the crate's code may read before its generation finds any: what the
    /// other crates of the program and those it links keep, as a reference it hands them may reach
    /// that reading. What it reads of its own type parameters its generation finds.
    pub fn read_elsewhere(&self) -> Vec<Type> {
        let own = |ty: &&Type| {
            let mut named = Vec::new();
            ty.collect_parameters(&mut named);
            named.iter().any(
                |param| matches!(param.owner, ParamOwner::Item(owner) if owner.krate == self.key),
            )
        };
        let types = self.own.set.types().iter();
        types.filter(|ty| !own(ty)).cloned().collect()
    }

    /// What the crate's own code keeps.
    pub fn own(&self) -> &OwnAddressed {
        &self.own
    }

    /// These with the boxes of `cells` cells in the crate's own code.
    pub fn with_cells(self, cells: Vec<Type>) -> CrateAddresses {
        CrateAddresses {
            own: self.own.keeping(self.own.set.clone().with_cells(cells)),
            ..self
        }
    }

    /// These with the crate's own grown by `refused` and `kept`, where they add any.
    pub fn grown(&self, refused: Vec<Type>, kept: Vec<Type>) -> Option<CrateAddresses> {
        let own = self.own.set.grown(refused, kept)?;
        Some(CrateAddresses {
            own: self.own.keeping(own),
            ..self.clone()
        })
    }

    /// Whether `function` takes and gives a shared reference to `pointee` as the place it was
    /// made of, as the crate that generated it keeps them.
    pub fn signature_holds(&self, function: &Function, pointee: &Type) -> bool {
        self.crate_holds(function.symbol.krate, pointee)
    }

    /// Whether the methods of `trait_item`, which every impl of it meets, take and give a shared
    /// reference to `pointee` as the place it was made of, as the crate that declares it keeps them.
    pub fn trait_holds(&self, trait_item: &Trait, pointee: &Type) -> bool {
        self.crate_holds(trait_item.symbol.krate, pointee)
    }

    /// Whether the crate `krate`, this one or one it links, writes a shared reference to `pointee`
    /// as the place it was made of inside what its functions take and give. One this crate does
    /// not link writes none.
    pub fn crate_holds(&self, krate: CrateKey, pointee: &Type) -> bool {
        if self.alike(krate) {
            return self.own.holds(pointee);
        }
        self.published
            .get(&krate)
            .is_some_and(|kept| kept.holds(pointee))
    }

    /// Whether what the methods of `trait_item` keep is this generation's to add to.
    pub fn trait_grows(&self, trait_item: &Trait) -> bool {
        self.alike(trait_item.symbol.krate)
    }

    /// Whether the crate `krate` keeps what this one does: it is this one, or generated with it.
    pub fn alike(&self, krate: CrateKey) -> bool {
        self.alike.contains(&krate)
    }
}
