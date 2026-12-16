//! The functions of the standard library that call a closure they are handed from more than one
//! of their lines, or after the call that takes it returns, whose runtime counterparts hand a closure that tracks its caller the line of
//! each call: an adapter, which calls it from each of its methods, a search or a loop that calls
//! it from two, a sort by key, which calls it for each of the two keys it compares, a search of
//! text, which calls it as the iterator it gives steps, a thread, which calls it once it starts,
//! and a fold, which calls it where the iterator it folds does.

use rustc_middle::ty::{Ty, TyCtxt, TyKind};
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind};

use super::super::paths::std_path;
use super::struct_callables::lent::unit_at;

/// The functions whose every call of the closure the runtimes hand the line of.
const SITED: &[&str] = &[
    "core::iter::traits::iterator::Iterator::map",
    "core::iter::traits::iterator::Iterator::filter",
    "core::iter::traits::iterator::Iterator::filter_map",
    "core::iter::traits::iterator::Iterator::inspect",
    "core::iter::traits::iterator::Iterator::take_while",
    "core::iter::traits::iterator::Iterator::skip_while",
    "core::iter::traits::iterator::Iterator::map_while",
    "core::iter::traits::iterator::Iterator::scan",
    "core::iter::traits::iterator::Iterator::flat_map",
    "core::iter::sources::repeat_with::repeat_with",
    "core::iter::sources::from_fn::from_fn",
    "core::iter::sources::successors::successors",
    "core::iter::sources::once_with::once_with",
    "core::cell::lazy::LazyCell::new",
    "std::sync::lazy_lock::LazyLock::new",
    "core::slice::slice::split",
    "core::slice::slice::split_mut",
    "core::slice::slice::rsplit",
    "core::slice::slice::rsplit_mut",
    "core::slice::slice::splitn",
    "core::slice::slice::splitn_mut",
    "core::slice::slice::rsplitn",
    "core::slice::slice::rsplitn_mut",
    "core::slice::slice::split_inclusive",
    "core::slice::slice::split_inclusive_mut",
    "core::slice::slice::chunk_by",
    "core::slice::slice::chunk_by_mut",
    "core::slice::slice::binary_search_by",
    "alloc::collections::vec_deque::VecDeque::binary_search_by",
    "alloc::collections::vec_deque::VecDeque::retain_mut",
    "alloc::vec::Vec::dedup_by",
    "alloc::vec::Vec::extract_if",
    "alloc::collections::linked_list::LinkedList::extract_if",
    "std::collections::hash::map::HashMap::extract_if",
    "std::collections::hash::set::HashSet::extract_if",
    "alloc::collections::btree::map::BTreeMap::extract_if",
    "alloc::collections::btree::set::BTreeSet::extract_if",
    "core::slice::slice::sort_by_key",
    "core::slice::slice::sort_unstable_by_key",
    "core::slice::slice::select_nth_unstable_by_key",
    "core::str::str::split",
    "core::str::str::rsplit",
    "core::str::str::split_terminator",
    "core::str::str::rsplit_terminator",
    "core::str::str::splitn",
    "core::str::str::rsplitn",
    "core::str::str::split_inclusive",
    "core::str::str::matches",
    "core::str::str::rmatches",
    "core::str::str::match_indices",
    "core::str::str::rmatch_indices",
    "std::thread::functions::spawn",
    "std::thread::scoped::Scope::spawn",
    "std::thread::builder::Builder::spawn",
    "std::thread::builder::Builder::spawn_scoped",
];

/// Which end a fold starts from.
#[derive(Clone, Copy)]
enum End {
    Front,
    Back,
}

/// Whether the runtimes hand a closure that tracks its caller, handed by value to `function` at
/// `receiver`, the line of each of the library's calls of it.
pub(super) fn sites_each_call<'tcx>(tcx: TyCtxt<'tcx>, function: &str, receiver: Ty<'tcx>) -> bool {
    match function {
        "core::iter::traits::iterator::Iterator::fold"
        | "core::iter::traits::iterator::Iterator::reduce" => folds(tcx, receiver, End::Front),
        "core::iter::traits::double_ended::DoubleEndedIterator::rfold" => {
            folds(tcx, receiver, End::Back)
        }
        _ => SITED.contains(&function),
    }
}

/// Whether the runtime's fold of `iterator` from `end` calls its folder where Rust's does: a
/// chain folds the part it starts at by a borrow of it, and an array's iterator and a copy call
/// it from lines of their own, which the runtime's do.
fn folds<'tcx>(tcx: TyCtxt<'tcx>, iterator: Ty<'tcx>, end: End) -> bool {
    let TyKind::Adt(adt, arguments) = iterator.kind() else {
        return false;
    };
    match std_path(tcx, adt.did()).as_str() {
        "core::iter::adapters::chain::Chain" => {
            let last = match end {
                End::Front => arguments.types().nth(1),
                End::Back => arguments.types().next(),
            };
            last.is_some_and(|part| folds(tcx, part, end))
        }
        "core::array::iter::IntoIter" | "core::iter::adapters::copied::Copied" => true,
        _ => false,
    }
}

/// `argument`, a callable the runtime hands the line of each of the library's calls of it.
pub(super) fn tracking(argument: &mut Expression) {
    let span = argument.span;
    let ty = argument.ty.clone();
    let operand = std::mem::replace(argument, unit_at(span));
    *argument = Expression {
        kind: ExpressionKind::Coerce {
            kind: CoercionKind::Tracking,
            operand: Box::new(operand),
        },
        ty,
        span,
    };
}
