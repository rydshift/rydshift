//! The order an export reads its parameters in. A cell or a value with cells in it that is lent
//! alone is one cell with the same one in another parameter that holds it, and the island finds
//! the one it was lent already only in what it read first: so each parameter is read after every
//! other that may hold what it refers to.

use rustc_middle::ty::{Ty, TyCtxt, TyKind, TypingEnv};
use rydshift_ir::island::home::ReadOrder;

use super::normalized::field_type;
use super::normalized;

/// How deep the types inside a type are looked through, which ends a type that holds itself.
const DEPTH: usize = 64;

/// The order the export of a function of `inputs` reads them in.
pub(super) fn read_order<'tcx>(
    tcx: TyCtxt<'tcx>,
    env: TypingEnv<'tcx>,
    inputs: &[Ty<'tcx>],
) -> ReadOrder {
    let referred: Vec<Ty<'tcx>> = inputs
        .iter()
        .map(|input| tcx.erase_and_anonymize_regions(input.peel_refs()))
        .collect();
    let holders = |inner: Ty<'tcx>| {
        referred
            .iter()
            .filter(|outer| **outer != inner && holds(tcx, env, **outer, inner, &mut Vec::new()))
            .count()
    };
    let ranks: Vec<usize> = referred.iter().map(|referred| holders(*referred)).collect();
    if ranks.iter().all(|rank| *rank == 0) {
        return ReadOrder::default();
    }
    let mut positions: Vec<usize> = (0..inputs.len()).collect();
    positions.sort_by_key(|position| ranks.get(*position).copied().unwrap_or_default());
    ReadOrder(
        positions
            .into_iter()
            .filter_map(|position| u32::try_from(position).ok())
            .collect(),
    )
}

/// Whether a value of `outer` may hold one of `inner`: in its fields, its elements, what it
/// refers to or what its type arguments say it owns.
fn holds<'tcx>(
    tcx: TyCtxt<'tcx>,
    env: TypingEnv<'tcx>,
    outer: Ty<'tcx>,
    inner: Ty<'tcx>,
    seen: &mut Vec<Ty<'tcx>>,
) -> bool {
    let outer = tcx.erase_and_anonymize_regions(normalized(tcx, env, outer));
    if outer == inner {
        return true;
    }
    if seen.contains(&outer) || seen.len() >= DEPTH {
        return false;
    }
    seen.push(outer);
    match outer.kind() {
        TyKind::Adt(adt, arguments) => {
            arguments
                .types()
                .any(|argument| holds(tcx, env, argument, inner, seen))
                || adt
                    .all_fields()
                    .any(|field| holds(tcx, env, field_type(tcx, field, arguments), inner, seen))
        }
        TyKind::Tuple(types) => types.iter().any(|ty| holds(tcx, env, ty, inner, seen)),
        TyKind::Array(element, _) | TyKind::Slice(element) => {
            holds(tcx, env, *element, inner, seen)
        }
        TyKind::Ref(_, referred, _) | TyKind::RawPtr(referred, _) => {
            holds(tcx, env, *referred, inner, seen)
        }
        _ => false,
    }
}
