//! What each call of a trait's method hands it (`Layouts::requirements`): the layouts of the types
//! built from the method's own type parameters that its default, or a local impl's method for it,
//! needs. Only the call knows those parameters, so a call through the trait demands them as a
//! call of a generic function demands its callee's needs, and the member of a record that meets
//! the method reads them from what the call handed.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{
    self, Const, GenericArgKind, GenericArgs, Ty, TyCtxt, TypeFoldable, TypeFolder,
    TypeSuperFoldable, TypeVisitableExt,
};
use rydshift_ir::link::NeedKind;

use super::{LayoutNeed, Needs, below, portable};
use crate::resolve::Resolver;

impl<'tcx> Resolver<'tcx> {
    /// The trait method `function` meets, as a default of it or an impl's method for it, and
    /// `need`, one of `function`'s built from its own type parameters, in the method's generics.
    /// None for any other need, and for one an impl's method builds from the impl's parameters as
    /// well, which the call cannot rebuild.
    pub(super) fn requirement_of(
        &self,
        function: DefId,
        need: LayoutNeed<'tcx>,
    ) -> Option<(DefId, LayoutNeed<'tcx>)> {
        let tcx = self.tcx;
        let parent = tcx.generics_of(function).parent_count;
        if below(need.ty, parent) {
            return None;
        }
        // A default is the method itself.
        if tcx.trait_of_assoc(function).is_some() {
            return Some((function, need));
        }
        // Any function but a method of an impl meets no trait's method.
        tcx.impl_of_assoc(function)?;
        let method = tcx.associated_item(function).trait_item_def_id()?;
        // The impl's method's own parameters stand for the method's by position.
        let declared = GenericArgs::identity_for_item(tcx, method);
        let declared_parent = tcx.generics_of(method).parent_count;
        let own = GenericArgs::identity_for_item(tcx, function);
        if own.len().checked_sub(parent) != declared.len().checked_sub(declared_parent) {
            return None;
        }
        let implementation = tcx.impl_of_assoc(function)?;
        let trait_ref = tcx
            .impl_opt_trait_ref(implementation)?
            .instantiate_identity()
            .skip_normalization();
        let mut rebasing = Rebasing::new(tcx, parent);
        rebasing.extend(trait_ref.args.iter(), declared.iter().take(declared_parent));
        rebasing.extend(
            own.iter().skip(parent),
            declared.iter().skip(declared_parent),
        );
        let ty = need.ty.fold_with(&mut rebasing);
        if rebasing.unexpressed_parent {
            return None;
        }
        Some((
            method,
            LayoutNeed {
                ty: tcx.erase_and_anonymize_regions(ty),
                kind: need.kind,
            },
        ))
    }

    /// What each call of each of the crate's traits' methods hands it, from what the defaults and
    /// the impls' methods need so far: what they build of the method's own type parameters, and,
    /// of a need handed from the table (`tabled_parameters`), the identities of the own type
    /// parameters it is keyed by.
    pub(super) fn settled_requirements(
        &self,
        needs: &Needs<'tcx>,
        exported: &Needs<'tcx>,
    ) -> Needs<'tcx> {
        let mut requirements = exported.clone();
        let empty = Needs::default();
        for (function, needed) in needs {
            let parent = self.tcx.generics_of(*function).parent_count;
            for need in needed {
                let required: Vec<LayoutNeed<'tcx>> =
                    match self.tabled_parameters(*function, *need, &empty) {
                        Some(parameters) => parameters
                            .into_iter()
                            .filter(|parameter| !below(*parameter, parent))
                            .map(|ty| LayoutNeed {
                                ty,
                                kind: NeedKind::Whole,
                            })
                            .collect(),
                        None => vec![*need],
                    };
                for need in required {
                    if let Some((method, need)) = self.requirement_of(*function, need) {
                        require(&mut requirements, method, need);
                    }
                }
            }
        }
        requirements
    }

    /// What every call of a method of a trait of the crate's that other crates may implement
    /// hands it: the identity of each of the method's own type parameters, which an impl of
    /// another crate's keys what it is handed from the table by. So does every use of a bound of
    /// such a trait's associated type of each of the type's own type parameters
    /// (`associated.rs`).
    pub(super) fn exported_requirements(&self) -> Needs<'tcx> {
        let tcx = self.tcx;
        let visibilities = tcx.effective_visibilities(());
        let mut requirements = Needs::default();
        for local in tcx.hir_crate_items(()).definitions() {
            if tcx.def_kind(local) != DefKind::Trait || !visibilities.is_exported(local) {
                continue;
            }
            for item in tcx.associated_items(local).in_definition_order() {
                if !matches!(
                    tcx.def_kind(item.def_id),
                    DefKind::AssocFn | DefKind::AssocTy
                ) {
                    continue;
                }
                let parent = tcx.generics_of(item.def_id).parent_count;
                for argument in GenericArgs::identity_for_item(tcx, item.def_id)
                    .iter()
                    .skip(parent)
                {
                    if let GenericArgKind::Type(ty) = argument.kind() {
                        require(
                            &mut requirements,
                            item.def_id,
                            LayoutNeed {
                                ty,
                                kind: NeedKind::Whole,
                            },
                        );
                    }
                }
            }
        }
        requirements
    }

    /// What each call of the trait method `method` hands it: as settled for a method of this
    /// crate, and as its crate wrote it for a linked one.
    pub(super) fn requirements_of(
        &self,
        method: DefId,
        requirements: &Needs<'tcx>,
    ) -> Result<Vec<LayoutNeed<'tcx>>, String> {
        if method.is_local() {
            return Ok(requirements.get(&method).cloned().unwrap_or_default());
        }
        if let Some(rebuilt) = self.rebuilt_requirements.borrow().get(&method) {
            return rebuilt.clone();
        }
        let extras = match self.symbol_of(method) {
            Some(symbol) => self.linked_extras(symbol)?,
            None => None,
        };
        let rebuilt = extras.map_or_else(
            || Ok(Vec::new()),
            |written| {
                written
                    .requirements
                    .iter()
                    .map(|need| {
                        portable::rebuilt::rebuild(self.tcx, &need.ty).map(|ty| LayoutNeed {
                            ty,
                            kind: need.kind,
                        })
                    })
                    .collect::<Result<Vec<_>, _>>()
            },
        );
        self.rebuilt_requirements
            .borrow_mut()
            .insert(method, rebuilt.clone());
        rebuilt
    }
}

/// Adds `need` to what each call of `method` hands it.
fn require<'tcx>(requirements: &mut Needs<'tcx>, method: DefId, need: LayoutNeed<'tcx>) {
    let required = requirements.entry(method).or_default();
    match required.iter_mut().find(|known| known.ty == need.ty) {
        Some(known) => known.kind = known.kind.max(need.kind),
        None => required.push(need),
    }
}

/// Rewrites an impl item's trait arguments and own arguments as the declaration's. A parent
/// parameter left outside a trait argument cannot be named by a call through the trait.
pub(super) struct Rebasing<'tcx> {
    tcx: TyCtxt<'tcx>,
    parent: u32,
    types: Vec<(Ty<'tcx>, Ty<'tcx>)>,
    constants: Vec<(Const<'tcx>, Const<'tcx>)>,
    pub(super) unexpressed_parent: bool,
}

impl<'tcx> Rebasing<'tcx> {
    pub(super) fn new(tcx: TyCtxt<'tcx>, parent: usize) -> Self {
        Self {
            tcx,
            parent: u32::try_from(parent).unwrap_or(u32::MAX),
            types: Vec::new(),
            constants: Vec::new(),
            unexpressed_parent: false,
        }
    }

    pub(super) fn extend(
        &mut self,
        sources: impl Iterator<Item = ty::GenericArg<'tcx>>,
        targets: impl Iterator<Item = ty::GenericArg<'tcx>>,
    ) {
        for (source, target) in sources.zip(targets) {
            // An argument of no parameter is the same type in the declaration's generics; rewriting
            // it would also rewrite every equal type in what is moved, as a closure's kind.
            if !source.has_param() {
                continue;
            }
            match (source.kind(), target.kind()) {
                (GenericArgKind::Type(source), GenericArgKind::Type(target)) => {
                    self.types.push((source, target));
                }
                (GenericArgKind::Const(source), GenericArgKind::Const(target)) => {
                    self.constants.push((source, target));
                }
                (GenericArgKind::Lifetime(_), GenericArgKind::Lifetime(_)) => {}
                _ => self.unexpressed_parent = true,
            }
        }
    }
}

impl<'tcx> TypeFolder<TyCtxt<'tcx>> for Rebasing<'tcx> {
    fn cx(&self) -> TyCtxt<'tcx> {
        self.tcx
    }

    fn fold_ty(&mut self, ty: Ty<'tcx>) -> Ty<'tcx> {
        if let Some((_, target)) = self.types.iter().find(|(source, _)| same_type(*source, ty)) {
            return *target;
        }
        if matches!(ty.kind(), ty::TyKind::Param(parameter) if parameter.index < self.parent) {
            self.unexpressed_parent = true;
            return ty;
        }
        ty.super_fold_with(self)
    }

    fn fold_const(&mut self, constant: Const<'tcx>) -> Const<'tcx> {
        if let Some((_, target)) = self
            .constants
            .iter()
            .find(|(source, _)| same_const(*source, constant))
        {
            return *target;
        }
        if matches!(constant.kind(), ty::ConstKind::Param(parameter) if parameter.index < self.parent)
        {
            self.unexpressed_parent = true;
            return constant;
        }
        constant.super_fold_with(self)
    }
}

/// Whether `source` and `ty` are one type, a parameter by its index alone: an impl's item that
/// rustc makes of a trait's, as the opaque type a method returns, names the parameters it shares
/// with the impl's method by the trait's names.
fn same_type<'tcx>(source: Ty<'tcx>, ty: Ty<'tcx>) -> bool {
    match (source.kind(), ty.kind()) {
        (ty::TyKind::Param(source), ty::TyKind::Param(param)) => source.index == param.index,
        _ => source == ty,
    }
}

/// Whether `source` and `constant` are one constant, a parameter by its index alone.
fn same_const<'tcx>(source: Const<'tcx>, constant: Const<'tcx>) -> bool {
    match (source.kind(), constant.kind()) {
        (ty::ConstKind::Param(source), ty::ConstKind::Param(param)) => source.index == param.index,
        _ => source == constant,
    }
}
