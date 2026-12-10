//! Whether the place a raw pointer is made of is given a new value whole while the pointer may
//! live: an assignment, in the function or in a closure of it, to that place or to one that
//! holds it. A back end that holds a place as the value in it cannot follow that.

use rustc_abi::{FieldIdx, VariantIdx};
use rustc_hir::def_id::DefId;
use rustc_middle::thir::{ExprId, ExprKind, LocalVarId, Thir};
use rustc_middle::ty::TyCtxt;
use rydshift_ir::coercion::Replaced;

use super::super::body::BodyResolver;

/// A step from a variable into the place a raw pointer or an assignment names.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Field(VariantIdx, FieldIdx),
    /// Any element: two indexes may name the same one.
    Index,
}

/// A place in a variable's own storage, reached through no dereference.
#[derive(Clone, PartialEq, Eq)]
pub(in crate::resolve) struct StoredPlace {
    root: LocalVarId,
    steps: Vec<Step>,
}

/// The place `id` names in a variable's own storage, where it is one.
fn stored_place(thir: &Thir<'_>, id: ExprId) -> Option<StoredPlace> {
    let mut steps = Vec::new();
    let mut place = id;
    let root = loop {
        match &thir[place].kind {
            ExprKind::Scope { value, .. } => place = *value,
            ExprKind::PlaceTypeAscription { source, .. }
            | ExprKind::PlaceUnwrapUnsafeBinder { source } => place = *source,
            ExprKind::Field {
                lhs,
                variant_index,
                name,
            } => {
                steps.push(Step::Field(*variant_index, *name));
                place = *lhs;
            }
            ExprKind::Index { lhs, .. } => {
                steps.push(Step::Index);
                place = *lhs;
            }
            ExprKind::VarRef { id } => break *id,
            ExprKind::UpvarRef { var_hir_id, .. } => break *var_hir_id,
            _ => return None,
        }
    };
    steps.reverse();
    Some(StoredPlace { root, steps })
}

/// Every place in a variable's storage that `owner`'s body, or a closure in it, assigns.
pub(in crate::resolve) fn assigned_places(tcx: TyCtxt<'_>, owner: DefId) -> Vec<StoredPlace> {
    let mut places = Vec::new();
    let mut bodies = vec![tcx.typeck_root_def_id(owner)];
    while let Some(body) = bodies.pop() {
        let Some(local) = body.as_local() else {
            continue;
        };
        let Ok((thir, _)) = tcx.thir_body(local) else {
            continue;
        };
        let thir = thir.borrow();
        for expr in &thir.exprs {
            match &expr.kind {
                ExprKind::Assign { lhs, .. } | ExprKind::AssignOp { lhs, .. } => {
                    places.extend(stored_place(&thir, *lhs));
                }
                ExprKind::Closure(closure) => bodies.push(closure.closure_id.to_def_id()),
                _ => {}
            }
        }
    }
    places
}

impl BodyResolver<'_, '_> {
    /// Whether the place `place`, which a raw pointer is made of, is given a new value whole.
    pub(super) fn replaced(&self, place: ExprId) -> Replaced {
        let Some(pointed) = stored_place(self.thir, place) else {
            return Replaced::Kept;
        };
        let assigned = self
            .assigned_places
            .get_or_init(|| assigned_places(self.resolver.tcx, self.owner));
        let mut replaced = Replaced::Kept;
        for target in assigned.iter().filter(|target| target.root == pointed.root) {
            if target.steps.len() > pointed.steps.len() {
                continue;
            }
            if !target
                .steps
                .iter()
                .zip(&pointed.steps)
                .all(|(left, right)| left == right)
            {
                continue;
            }
            if target.steps.len() < pointed.steps.len() {
                return Replaced::Holder;
            }
            replaced = Replaced::Itself;
        }
        replaced
    }
}
