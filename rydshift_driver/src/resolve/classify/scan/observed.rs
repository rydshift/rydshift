//! Which raw pointers a body observes the address of. One it only reads or writes through, offsets,
//! casts to another pointer or tests for null says nothing of where what it points at lies, so what
//! it was made of may lie anywhere.

use rustc_data_structures::fx::{FxHashMap, FxHashSet};
use rustc_middle::thir::{Expr, ExprId, ExprKind, LocalVarId, PatKind, StmtKind, Thir};
use rustc_middle::ty::adjustment::PointerCoercion;
use rustc_middle::ty::{TyCtxt, TyKind};

use crate::resolve::paths::std_key;

/// The methods of a raw pointer, by the name of each, that give a pointer an offset from it or of
/// another type.
const DERIVING: [&str; 13] = [
    "add",
    "byte_add",
    "byte_offset",
    "byte_sub",
    "cast",
    "cast_const",
    "cast_mut",
    "offset",
    "sub",
    "wrapping_add",
    "wrapping_byte_add",
    "wrapping_offset",
    "wrapping_sub",
];

/// The methods of a raw pointer that only reach what it points at, or whether it is null.
const REACHING: [&str; 14] = [
    "as_mut",
    "as_ref",
    "copy_from",
    "copy_from_nonoverlapping",
    "copy_to",
    "copy_to_nonoverlapping",
    "is_null",
    "read",
    "read_unaligned",
    "read_volatile",
    "write",
    "write_bytes",
    "write_unaligned",
    "write_volatile",
];

/// The functions that only reach what the pointers they are handed point at.
const REACHING_FUNCTIONS: [&str; 11] = [
    "core::intrinsics::copy",
    "core::intrinsics::copy_nonoverlapping",
    "core::ptr::copy",
    "core::ptr::copy_nonoverlapping",
    "core::ptr::read",
    "core::ptr::read_unaligned",
    "core::ptr::read_volatile",
    "core::ptr::write",
    "core::ptr::write_unaligned",
    "core::slice::raw::from_raw_parts",
    "core::slice::raw::from_raw_parts_mut",
];

/// What a call of a function of the standard library does with the pointers it is handed.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Handled {
    /// It gives one made of its receiver.
    Derived,
    /// It only reaches what they point at.
    Reached,
    /// It may do anything with where they point.
    Observed,
}

/// The expressions of a body that make or hold a raw pointer whose address the body does not
/// observe.
#[derive(Default)]
pub(super) struct Unobserved(FxHashSet<usize>);

impl Unobserved {
    /// Whether `expression` makes a pointer the body observes the address of.
    pub(super) fn observes(&self, expression: &Expr<'_>) -> bool {
        !self.0.contains(&std::ptr::from_ref(expression).addr())
    }

    pub(super) fn of<'tcx>(tcx: TyCtxt<'tcx>, thir: &Thir<'tcx>) -> Self {
        let pointers = Pointers::of(thir);
        let mut held: FxHashSet<LocalVarId> = pointers.given.keys().copied().collect();
        // A local is unobserved where every use of it is, which may be through another local, so
        // each is taken to be until a use says otherwise.
        let unobserved = loop {
            let found = pointers.unobserved(tcx, thir, &held);
            let before = held.len();
            held.retain(|local| {
                pointers
                    .uses
                    .get(local)
                    .is_none_or(|uses| uses.iter().all(|used| found.contains(used)))
            });
            if held.len() == before {
                break found;
            }
        };
        Self(
            unobserved
                .into_iter()
                .map(|expression| std::ptr::from_ref(&thir[expression]).addr())
                .collect(),
        )
    }
}

/// The locals of a body that hold raw pointers.
struct Pointers {
    /// What each local a `let` binds by name is given.
    given: FxHashMap<LocalVarId, Vec<ExprId>>,
    /// Where each is named, but as what an assignment writes.
    uses: FxHashMap<LocalVarId, Vec<ExprId>>,
}

impl Pointers {
    fn of(thir: &Thir<'_>) -> Self {
        let mut given: FxHashMap<LocalVarId, Vec<ExprId>> = FxHashMap::default();
        for statement in thir.stmts.iter() {
            if let StmtKind::Let {
                pattern,
                initializer,
                ..
            } = &statement.kind
                && let PatKind::Binding {
                    var,
                    ty,
                    subpattern: None,
                    ..
                } = &pattern.kind
                && ty.is_raw_ptr()
                && pattern.ty == *ty
            {
                given.entry(*var).or_default().extend(*initializer);
            }
        }
        let mut written = FxHashSet::default();
        for expression in thir.exprs.iter() {
            if let ExprKind::Assign { lhs, rhs } = &expression.kind
                && let Some((named, local)) = named_local(thir, *lhs)
                && let Some(sources) = given.get_mut(&local)
            {
                sources.push(*rhs);
                written.insert(named);
            }
        }
        let mut uses: FxHashMap<LocalVarId, Vec<ExprId>> = FxHashMap::default();
        for (id, expression) in thir.exprs.iter_enumerated() {
            if let ExprKind::VarRef { id: local }
            | ExprKind::UpvarRef {
                var_hir_id: local, ..
            } = &expression.kind
                && !written.contains(&id)
            {
                uses.entry(*local).or_default().push(id);
            }
        }
        Self { given, uses }
    }

    /// The pointers whose address the body does not observe, where it observes none of `held`.
    fn unobserved<'tcx>(
        &self,
        tcx: TyCtxt<'tcx>,
        thir: &Thir<'tcx>,
        held: &FxHashSet<LocalVarId>,
    ) -> FxHashSet<ExprId> {
        let mut pending: Vec<ExprId> = Vec::new();
        for expression in thir.exprs.iter() {
            match &expression.kind {
                ExprKind::Deref { arg } => pending.push(*arg),
                ExprKind::Call { fun, args, .. }
                    if handled(tcx, thir, *fun) == Handled::Reached =>
                {
                    pending.extend(args.iter().copied());
                }
                _ => {}
            }
        }
        for local in held {
            pending.extend(self.given.get(local).into_iter().flatten().copied());
        }
        let mut found = FxHashSet::default();
        while let Some(id) = pending.pop() {
            if !thir[id].ty.is_raw_ptr() || !found.insert(id) {
                continue;
            }
            match &thir[id].kind {
                ExprKind::Scope { value, .. } => pending.push(*value),
                ExprKind::Cast { source }
                | ExprKind::PointerCoercion {
                    cast: PointerCoercion::MutToConstPointer,
                    source,
                    ..
                } => pending.push(*source),
                ExprKind::Call { fun, args, .. }
                    if handled(tcx, thir, *fun) == Handled::Derived =>
                {
                    pending.extend(args.first().copied());
                }
                _ => {}
            }
        }
        found
    }
}

/// The expression that names the local `place` is, and the local.
fn named_local(thir: &Thir<'_>, place: ExprId) -> Option<(ExprId, LocalVarId)> {
    match &thir[place].kind {
        ExprKind::Scope { value, .. } => named_local(thir, *value),
        ExprKind::VarRef { id } => Some((place, *id)),
        _ => None,
    }
}

/// What a call of `function` does with the pointers it is handed.
fn handled<'tcx>(tcx: TyCtxt<'tcx>, thir: &Thir<'tcx>, function: ExprId) -> Handled {
    let TyKind::FnDef(function, _) = thir[function].ty.kind() else {
        return Handled::Observed;
    };
    if function.is_local() {
        return Handled::Observed;
    }
    let key = std_key(tcx, *function);
    let method = key
        .strip_prefix("core::ptr::const_ptr::")
        .or_else(|| key.strip_prefix("core::ptr::mut_ptr::"));
    match method {
        Some(method) if DERIVING.contains(&method) => Handled::Derived,
        Some(method) if REACHING.contains(&method) => Handled::Reached,
        None if REACHING_FUNCTIONS.contains(&key.as_str()) => Handled::Reached,
        Some(_) | None => Handled::Observed,
    }
}
