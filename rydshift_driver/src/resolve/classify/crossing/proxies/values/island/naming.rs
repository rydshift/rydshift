//! What a family's tables call the types it names, and the island values they take and give.

use rustc_middle::ty::{
    self, GenericArg, Region, Ty, TyCtxt, TypeFoldable, TypeFolder, TypeSuperFoldable,
};
use rustc_span::Symbol;

use super::super::super::slots::lifetime_name;
use super::super::{Associated, Family, key_of, mention_name, sibling_name};
use super::VALUE;

/// The names a family's tables give what its types name: the island's type of the island value a
/// table is made for, and the family's lifetimes, slot types and siblings, each in order.
#[derive(Clone)]
pub(super) struct Naming {
    pub(super) value: String,
    pub(super) lifetimes: Vec<String>,
    pub(super) mentioned: Vec<String>,
    pub(super) siblings: Vec<String>,
}

impl Naming {
    /// As the family's own tables name them.
    pub(super) fn of(family: &Family<'_>) -> Naming {
        Naming {
            value: VALUE.to_owned(),
            lifetimes: (0..family.lifetimes.len()).map(lifetime_name).collect(),
            mentioned: (0..family.mentioned.len()).map(mention_name).collect(),
            siblings: (0..family.siblings.len()).map(sibling_name).collect(),
        }
    }

    /// The lifetimes as a declaration and a use write them, empty where there are none.
    pub(super) fn lifetimes(&self) -> String {
        if self.lifetimes.is_empty() {
            String::new()
        } else {
            format!("<{}>", self.lifetimes.join(", "))
        }
    }

    /// The type parameters a table's functions take past the island's type: each slot type,
    /// then each sibling's island type, each after a comma.
    pub(super) fn made_at(&self) -> String {
        self.mentioned
            .iter()
            .chain(&self.siblings)
            .map(|name| format!(", {name}"))
            .collect()
    }
}

/// Writes types as the table of the island value at `place` sees them: that island value as
/// the island's type, and what else the family names as `naming` names it.
pub(super) struct Relative<'family, 'tcx> {
    pub(super) tcx: TyCtxt<'tcx>,
    pub(super) family: &'family Family<'tcx>,
    pub(super) place: usize,
    pub(super) naming: &'family Naming,
}

impl Relative<'_, '_> {
    fn param<'tcx>(tcx: TyCtxt<'tcx>, name: &str) -> Ty<'tcx> {
        Ty::new_param(tcx, u32::MAX, Symbol::intern(name))
    }
}

impl<'tcx> TypeFolder<TyCtxt<'tcx>> for Relative<'_, 'tcx> {
    fn cx(&self) -> TyCtxt<'tcx> {
        self.tcx
    }

    fn fold_ty(&mut self, ty: Ty<'tcx>) -> Ty<'tcx> {
        let at = self.family.nodes.get(self.place).map(|node| node.ty);
        let key = key_of(self.tcx, ty);
        if key.is_none() {
            return ty.super_fold_with(self);
        }
        if at.and_then(|at| key_of(self.tcx, at)) == key {
            return Relative::param(self.tcx, &self.naming.value);
        }
        let mentioned = self
            .family
            .mentioned
            .iter()
            .position(|slot| key_of(self.tcx, *slot) == key);
        if let Some(name) = mentioned.and_then(|index| self.naming.mentioned.get(index)) {
            return Relative::param(self.tcx, name);
        }
        let sibling = self
            .family
            .siblings
            .iter()
            .position(|sibling| key_of(self.tcx, sibling.ty) == key);
        if let Some(name) = sibling.and_then(|index| self.naming.siblings.get(index)) {
            return Relative::param(self.tcx, name);
        }
        // An associated type a bound fixes is what it fixes it to, as a node's own bound names
        // one of another node, as `IntoIterator::IntoIter`'s names `Self::Item`.
        if let ty::Alias(_, alias) = ty.kind()
            && let Some(associated) = Associated::projected(self.tcx, *alias)
            && let Some(value) = self.family.nodes.iter().find_map(|node| {
                (key_of(self.tcx, node.ty) == key_of(self.tcx, alias.self_ty()))
                    .then(|| node.fixed_at(&associated))
                    .flatten()
            })
        {
            return self.fold_ty(value);
        }
        // What a bound of the island value fixes an associated type to, where no value of the
        // family fixes it further, is that associated type of the island's type, as
        // `SerializeSeq::Error` is `Serializer::Error`.
        let fixing = self.family.nodes.get(self.place).and_then(|node| {
            node.fixed
                .iter()
                .filter(|(_, fixed)| key_of(self.tcx, **fixed) == key)
                .map(|(associated, _)| *associated)
                .min_by_key(|associated| self.tcx.def_path_str(associated.item))
        });
        if let Some(associated) = fixing {
            let value = Relative::param(self.tcx, &self.naming.value);
            let past: Vec<GenericArg<'tcx>> = associated
                .args
                .iter()
                .skip(1)
                .map(|argument| argument.fold_with(self))
                .collect();
            return Ty::new_projection(
                self.tcx,
                ty::IsRigid::No,
                associated.item,
                std::iter::once(GenericArg::from(value)).chain(past),
            );
        }
        ty.super_fold_with(self)
    }

    fn fold_region(&mut self, region: Region<'tcx>) -> Region<'tcx> {
        let index = self
            .family
            .lifetimes
            .iter()
            .position(|known| *known == region);
        match index.and_then(|index| self.naming.lifetimes.get(index)) {
            Some(name) => Region::new_early_param(
                self.tcx,
                ty::EarlyParamRegion {
                    index: u32::MAX,
                    name: Symbol::intern(name),
                },
            ),
            None => region,
        }
    }
}

/// An island value of the family's or of a sibling's, as a table's function takes and gives it.
pub(super) struct Valued {
    /// The island value's type, made of an entry.
    pub(super) name: String,
    /// Whether it holds a phantom of the lifetimes and slot types of its family.
    pub(super) phantom: bool,
    /// Whether the island's type holds no cell, so nothing changes a value of it through a
    /// shared reference.
    pub(super) frozen: bool,
    /// Its table's type, and the path its `of` is called by.
    pub(super) table: String,
    pub(super) path: String,
    /// The island's type of it.
    pub(super) island: String,
    /// What its table's `of` takes past the island's type, and the entries of its slot types.
    pub(super) made_at: String,
    pub(super) types: String,
}

impl Valued {
    /// Its table, made where the island gives it.
    pub(super) fn of(&self) -> String {
        format!(
            "{}::of::<{}{}>({})",
            self.path, self.island, self.made_at, self.types
        )
    }

    /// The island value made of `entry`.
    pub(super) fn made(&self, entry: &str) -> String {
        if self.phantom {
            format!(
                "{}({entry}, crate::__rydshift_extern_core::marker::PhantomData)",
                self.name
            )
        } else {
            format!("{}({entry})", self.name)
        }
    }
}
