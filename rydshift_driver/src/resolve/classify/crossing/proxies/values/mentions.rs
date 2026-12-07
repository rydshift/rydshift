//! The types of a function's slots that a family's bounds name, which the family is generic over
//! (`docs/whitepaper/generic-islands.md`).

use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::{self, Ty, TyCtxt};

use super::super::slots::Slots;
use super::is_values_module;

/// What the name of each type parameter of a family that stands for a slot's type starts with.
pub(in crate::resolve) const MENTION_PREFIX: &str = "__RydshiftMentioned";

/// The name of the family's type parameter for the slot type it names at `index`.
pub(in crate::resolve) fn mention_name(index: usize) -> String {
    format!("{MENTION_PREFIX}{index}")
}

/// The slot of each slot type the family names, in its order, where `def` is the island function
/// of a method of an island value: the island function declares one type parameter for each,
/// named for its place. None for any other function.
pub(in crate::resolve) fn mention_slots<'tcx>(
    tcx: TyCtxt<'tcx>,
    def: LocalDefId,
    found: &Slots<'tcx>,
) -> Vec<usize> {
    if !tcx
        .opt_local_parent(def)
        .is_some_and(|parent| is_values_module(tcx, parent))
    {
        return Vec::new();
    }
    let generics = tcx.generics_of(def);
    (0..)
        .map_while(|index| {
            let name = mention_name(index);
            let parameter = generics
                .own_params
                .iter()
                .find(|parameter| parameter.name.as_str() == name)?;
            found.place(tcx, Ty::new_param(tcx, parameter.index, parameter.name))
        })
        .collect()
}

/// Where the indices of a method's own type parameters start, as the classification numbers
/// them apart from the function's (`Numbered`): a type below is one of the function's slots'.
const OWN_START: u32 = 1 << 16;

/// What a type a family's bounds name, its island values written past `floor`, names below them.
pub(super) struct Mentions<'tcx> {
    /// Each type of the function's slots, outermost.
    pub(super) slots: Vec<Ty<'tcx>>,
    /// Each other of the method's own type parameters, that it is or an associated type of.
    pub(super) own: Vec<Ty<'tcx>>,
    /// Whether a const parameter.
    pub(super) constant: bool,
}

impl<'tcx> Mentions<'tcx> {
    pub(super) fn of(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>, floor: u32) -> Mentions<'tcx> {
        let mut found = Mentions {
            slots: Vec::new(),
            own: Vec::new(),
            constant: false,
        };
        let mut walker = ty.walk();
        while let Some(argument) = walker.next() {
            match argument.kind() {
                ty::GenericArgKind::Type(part) => {
                    let Some(root) = root_parameter(part) else {
                        continue;
                    };
                    walker.skip_current_subtree();
                    // A slot type of an island function the driver writes for another family's
                    // method is a slot type like any, which this family is generic over in turn.
                    if root.index > floor {
                        continue;
                    }
                    if root.index < OWN_START {
                        found.slots.push(part);
                    } else {
                        found.own.push(Ty::new_param(tcx, root.index, root.name));
                    }
                }
                ty::GenericArgKind::Const(constant) => {
                    found.constant |= matches!(constant.kind(), ty::ConstKind::Param(_));
                }
                ty::GenericArgKind::Lifetime(_) => {}
            }
        }
        found
    }
}

/// The type parameter `ty` is, or the one an associated type of it is reached from.
fn root_parameter(ty: Ty<'_>) -> Option<ty::ParamTy> {
    match ty.kind() {
        ty::Param(parameter) => Some(*parameter),
        ty::Alias(_, alias) if alias.kind.try_to_projection().is_some() => {
            root_parameter(alias.self_ty())
        }
        _ => None,
    }
}
