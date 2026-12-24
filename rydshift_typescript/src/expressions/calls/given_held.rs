//! What a call gives back that holds pinned `Cow`s inside a holder of the standard library's: a
//! box, a pin, a `ManuallyDrop`, an `UnsafeCell` and an integer's wrapper are the value they hold,
//! and every other is made the caller's in place by a function of the runtime's, handed what makes
//! each of its type arguments the caller's (`borrow/kept-holders.ts`, `borrow/kept-collections.ts`,
//! `borrow/kept-guards.ts`, `borrow/kept-io.ts`, `borrow/kept-places.ts`).

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::{EntryVariant, StdType};
use rydshift_ir::types::Type;

use super::given_walk::{Leaf, Reach, Walk};
use crate::TsCodegen;
use crate::runtime::RuntimeValue;

/// The holders that are the value they hold; a box the crate reads the address of is the `Ref` of
/// its place.
const TRANSPARENT: [StdType; 7] = [
    StdType::Box,
    StdType::Pin,
    StdType::ManuallyDrop,
    StdType::UnsafeCell,
    StdType::Wrapping,
    StdType::Saturating,
    StdType::NonZero,
];

/// Each holder the runtime makes the caller's in place, by the member of `Cow` it names, and the
/// type arguments that member is handed what makes the caller's of, in its order.
const HELD: [(StdType, &str, &[usize]); 50] = [
    (StdType::ControlFlow, "givenResult", &[0, 1]),
    (StdType::Rc, "givenRc", &[0]),
    (StdType::Weak, "givenWeak", &[0]),
    (StdType::Cell, "givenCell", &[0]),
    (StdType::RefCell, "givenRefCell", &[0]),
    (StdType::Mutex, "givenMutex", &[0]),
    (StdType::RwLock, "givenRwLock", &[0]),
    (StdType::OnceCell, "givenOnceCell", &[0]),
    (StdType::OnceLock, "givenOnceCell", &[0]),
    (StdType::LazyCell, "givenLazyCell", &[0]),
    (StdType::LazyLock, "givenLazyCell", &[0]),
    (StdType::Reverse, "givenReverse", &[0]),
    (StdType::AssertUnwindSafe, "givenAssertUnwindSafe", &[0]),
    (StdType::PoisonError, "givenPoisonError", &[0]),
    (StdType::TryLockError, "givenTryLockError", &[0]),
    (StdType::RefMut, "givenRefMut", &[0]),
    (StdType::MutexGuard, "givenMutexGuard", &[0]),
    (StdType::RwLockWriteGuard, "givenRwLockWriteGuard", &[0]),
    (StdType::Poll, "givenPoll", &[0]),
    (StdType::Bound, "givenBound", &[0]),
    (StdType::VecDeque, "givenDeque", &[0]),
    (StdType::BinaryHeap, "givenHeap", &[0]),
    (StdType::LinkedList, "givenList", &[0]),
    (StdType::BTreeSet, "givenBTreeSet", &[0]),
    (StdType::HashSet, "givenHashSet", &[0]),
    (StdType::BTreeMap, "givenBTreeMap", &[0, 1]),
    (StdType::HashMap, "givenHashMap", &[0, 1]),
    (StdType::Ref, "givenBorrowRef", &[0]),
    (StdType::RwLockReadGuard, "givenReadGuard", &[0]),
    (StdType::PeekMut, "givenPeekMut", &[0]),
    (StdType::Range, "givenRange", &[0]),
    (StdType::RangeInclusive, "givenRangeInclusive", &[0]),
    (StdType::RangeFrom, "givenRangeFrom", &[0]),
    (StdType::RangeTo, "givenRangeTo", &[0]),
    (StdType::RangeToInclusive, "givenRangeToInclusive", &[0]),
    (StdType::LocalKey, "givenLocalKey", &[0]),
    (
        StdType::HashEntry(EntryVariant::Entry),
        "givenEntry",
        &[0, 1],
    ),
    (
        StdType::HashEntry(EntryVariant::Occupied),
        "givenEntry",
        &[0, 1],
    ),
    (
        StdType::HashEntry(EntryVariant::Vacant),
        "givenEntry",
        &[0, 1],
    ),
    (
        StdType::BTreeEntry(EntryVariant::Entry),
        "givenBTreeEntry",
        &[0, 1],
    ),
    (
        StdType::BTreeEntry(EntryVariant::Occupied),
        "givenBTreeEntry",
        &[0, 1],
    ),
    (
        StdType::BTreeEntry(EntryVariant::Vacant),
        "givenBTreeEntry",
        &[0, 1],
    ),
    (StdType::Cursor, "givenCursor", &[0]),
    (StdType::IoTake, "givenTake", &[0]),
    (StdType::IoChain, "givenChain", &[0, 1]),
    (StdType::BufReader, "givenBufReader", &[0]),
    (StdType::BufWriter, "givenBufWriter", &[0]),
    (StdType::LineWriter, "givenLineWriter", &[0]),
    (StdType::IntoInnerError, "givenIntoInnerError", &[0]),
    // What it holds once a value is written, which nothing is until one is.
    (StdType::MaybeUninit, "givenUninit", &[0]),
];

/// Whether a value of the standard library's `standard` is made the caller's part by part.
pub(super) fn remade_holder(standard: StdType) -> bool {
    TRANSPARENT.contains(&standard) || HELD.iter().any(|(held, ..)| *held == standard)
}

impl<'a> TsCodegen<'_, 'a> {
    /// `value`, of `declared`, a holder of the standard library's `remade_holder` names, at
    /// `actual`, whose `parts` are its type arguments on either side, made as `walk` makes them.
    pub(super) fn remade_held(
        &self,
        value: JsExpression<'a>,
        declared: &Type,
        (actual, parts): (&Type, &[(Type, Type)]),
        (proofs, walk): (&[Proof], Walk<'_>),
    ) -> JsExpression<'a> {
        let Type::Std(standard, _) = declared else {
            return value;
        };
        let given = |member: &str, operands: Vec<JsExpression<'a>>| {
            self.js
                .call(self.runtime_member(RuntimeValue::Cow, member), operands)
        };
        if TRANSPARENT.contains(standard) {
            let celled = matches!(
                (standard, actual),
                (StdType::Box, Type::Std(_, held))
                    if held.first().is_some_and(|held| self.celled_box(held))
            );
            // A shared box's place is read through a `Ref` of a copy of what it holds.
            let shared = walk.leaf == Leaf::Handed(Reach::Shared);
            return match parts.first() {
                Some(part) if celled => given(
                    if shared { "handedRef" } else { "givenRef" },
                    vec![value, self.made_part(Some(part), proofs, walk)],
                ),
                Some((declared, actual)) => {
                    self.remade_within(value, (declared, actual), proofs, walk)
                }
                None => value,
            };
        }
        let (value, walk) = match self.handed_held(value, *standard, parts, (proofs, walk)) {
            Ok(made) => return made,
            Err(rest) => rest,
        };
        let Some((_, member, positions)) = HELD.iter().find(|(held, ..)| held == standard) else {
            return value;
        };
        let mut operands = vec![value];
        operands.extend(
            positions
                .iter()
                .map(|position| self.made_part(parts.get(*position), proofs, walk)),
        );
        given(member, operands)
    }
}
