//! A value of a type of the standard library's crossing a call: made again around what it holds
//! crossed, or a view of the original where the other side reaches it through a place.

use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use super::tried::{tried_where, tried_where_either};
use super::{CROSSING, Instantiation, Toward};
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::runtime::owning::owning_of;
use crate::swift::{Expression as SwiftExpression, Statement};

impl Lowering<'_, '_> {
    /// `value`, of `declared`, a type of the standard library's, as the side `toward`
    /// holds it.
    pub(super) fn crossed_standard(
        &mut self,
        value: SwiftExpression,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if let Some(crossed) = self.crossed_iterator(&value, declared, instantiation, toward, span)
        {
            return crossed;
        }
        match declared {
            // A `Poll` and a `Bound` map what they hold, where they hold it, through the
            // runtime's `map`, which may throw.
            Type::Std(StdType::Poll | StdType::Bound, parts)
                if let Some(element) = parts.first() =>
            {
                let each = self.crossing(element, instantiation, toward, span)?;
                Some(value.member("map").call(vec![each]).tried())
            }
            // An option and a `MaybeUninit`, which Swift holds as one, map what they hold.
            Type::Std(StdType::Option | StdType::MaybeUninit, parts)
                if let Some(element) = parts.first() =>
            {
                let each = self.crossing(element, instantiation, toward, span)?;
                Some(tried_where(
                    &each,
                    value.member("map").call(vec![each.clone()]),
                ))
            }
            // A vector or a deque moves to the other side, where nothing reaches it again: each
            // element crosses into one of the same capacity, which grows by the same layout.
            Type::Std(StdType::Vec | StdType::VecDeque, parts)
                if let Some(element) = parts.first() =>
            {
                let each = self.crossing(element, instantiation, toward, span)?;
                Some(tried_where(
                    &each,
                    value.member("crossed").call(vec![each.clone()]),
                ))
            }
            // A hash map moves too: each value crosses into the same bucket. A key never holds a
            // closure, which has no `Hash`.
            // A map whose keys hold what either side holds otherwise moves with them crossed too,
            // each in the bucket or the place it was in, which its keys' own impls, run on them
            // crossed back, keep.
            Type::Std(standard @ (StdType::HashMap | StdType::BTreeMap), parts)
                if let [key, held, ..] = parts.as_slice()
                    && self.module.held_otherwise(key, instantiation) =>
            {
                let key_there = self.placed_crossing(key, instantiation, toward, span)?;
                let key_back = self.placed_crossing(key, instantiation, toward.back(), span)?;
                let keyed = value.member("crossedKeys").call(vec![key_there, key_back]);
                if !self.module.held_otherwise(held, instantiation) {
                    Some(keyed)
                } else if *standard == StdType::HashMap {
                    let each = self.crossing(held, instantiation, toward, span)?;
                    Some(tried_where(
                        &each,
                        keyed.member("crossed").call(vec![each.clone()]),
                    ))
                } else {
                    let there = self.placed_crossing(held, instantiation, toward, span)?;
                    let back = self.placed_crossing(held, instantiation, toward.back(), span)?;
                    Some(keyed.member("crossed").call(vec![there, back]))
                }
            }
            Type::Std(StdType::HashMap, parts)
                if let [key, held, _] = parts.as_slice()
                    && !self.module.held_otherwise(key, instantiation) =>
            {
                let each = self.crossing(held, instantiation, toward, span)?;
                Some(tried_where(
                    &each,
                    value.member("crossed").call(vec![each.clone()]),
                ))
            }
            // A pin, a `ManuallyDrop` and an `UnsafeCell` are the value they hold.
            Type::Std(StdType::Pin | StdType::ManuallyDrop | StdType::UnsafeCell, parts)
                if let Some(held) = parts.first() =>
            {
                self.crossed(value, held, instantiation, toward, span, out)
            }
            // A box of anything but a callable, a `Reverse` and an `AssertUnwindSafe` move to the
            // other side made again around what they hold, crossed.
            Type::Std(StdType::Box, parts)
                if let Some(held) = parts.first()
                    && self.module.callable_signature(held).is_none() =>
            {
                let held_value = self.crossed(
                    value.member("value"),
                    held,
                    instantiation,
                    toward,
                    span,
                    out,
                )?;
                Some(Runtime::Box.value().call(vec![held_value]))
            }
            // A box of a function, as a `dyn Fn` is held, crosses as the function.
            Type::Std(StdType::Box, parts)
                if matches!(parts.first(), Some(Type::Function { .. })) =>
            {
                self.crossed_function(value, declared, instantiation, toward, span, out)
            }
            Type::Std(StdType::Reverse, parts) if let Some(held) = parts.first() => {
                let held_value =
                    self.crossed(value.member("_0"), held, instantiation, toward, span, out)?;
                Some(Runtime::Reverse.value().call(vec![held_value]))
            }
            // An `AssertUnwindSafe` of a closure the caller holds as the closure's `Owning`, the
            // wrapper erased: the callee's is made around what it holds crossed, and the caller's
            // is the `Owning` of what the callee's holds crossed back.
            Type::Std(StdType::AssertUnwindSafe, parts)
                if let Some(held) = parts.first()
                    && crate::types::erased_assertion(&instantiation.instantiated(declared)) =>
            {
                let caller = instantiation.instantiated(declared);
                match toward {
                    Toward::Callee => {
                        let held_value = self.crossed(
                            self.module.asserted_field(value, &caller),
                            held,
                            instantiation,
                            toward,
                            span,
                            out,
                        )?;
                        Some(Runtime::AssertUnwindSafe.value().call(vec![held_value]))
                    }
                    Toward::Caller => {
                        let held_value = self.crossed(
                            value.member("_0"),
                            held,
                            instantiation,
                            toward,
                            span,
                            out,
                        )?;
                        Some(
                            if self.module.is_owning(&instantiation.instantiated(held)) {
                                held_value
                            } else {
                                owning_of(held_value)
                            },
                        )
                    }
                }
            }
            Type::Std(StdType::AssertUnwindSafe, parts) if let Some(held) = parts.first() => {
                let held_value =
                    self.crossed(value.member("_0"), held, instantiation, toward, span, out)?;
                Some(Runtime::AssertUnwindSafe.value().call(vec![held_value]))
            }
            Type::Std(StdType::LinkedList, parts) if let Some(element) = parts.first() => {
                let each = self.crossing(element, instantiation, toward, span)?;
                Some(tried_where(
                    &each,
                    value.member("crossed").call(vec![each.clone()]),
                ))
            }
            // A `Cow` crosses what it borrows, or what it owns, as it holds the one or the other.
            Type::Std(StdType::Cow, parts) if let [borrowed, owned] = parts.as_slice() => {
                let lent = Type::Reference {
                    mutable: false,
                    pointee: Ty::new(borrowed.clone()),
                };
                let borrowing = self.crossing(&lent, instantiation, toward, span)?;
                let owning = self.crossing(owned, instantiation, toward, span)?;
                Some(tried_where_either(
                    &borrowing,
                    &owning,
                    value
                        .member("crossed")
                        .call(vec![borrowing.clone(), owning.clone()]),
                ))
            }
            // A tree's keys never hold a closure, which has no `Ord`.
            Type::Std(StdType::BTreeMap, parts)
                if let [key, held] = parts.as_slice()
                    && !self.module.held_otherwise(key, instantiation) =>
            {
                self.crossed_placed(value, held, instantiation, toward, span)
            }
            Type::Std(StdType::OnceCell | StdType::OnceLock, parts)
                if let Some(element) = parts.first() =>
            {
                self.crossed_placed(value, element, instantiation, toward, span)
            }
            Type::Std(StdType::Rc | StdType::Weak, parts) if let Some(element) = parts.first() => {
                self.crossed_counted(value, element, instantiation, toward, span)
            }
            Type::Std(
                StdType::Cell | StdType::RefCell | StdType::Mutex | StdType::RwLock,
                parts,
            ) if let Some(element) = parts.first() => {
                self.crossed_placed(value, element, instantiation, toward, span)
            }
            // A `ControlFlow` is the runtime's result, of what it goes on with and what stops it.
            Type::Std(StdType::Result | StdType::ControlFlow, parts)
                if let [ok, err] = parts.as_slice() =>
            {
                let oks = self.crossing(ok, instantiation, toward, span)?;
                let errs = self.crossing(err, instantiation, toward, span)?;
                let mapped = tried_where(&oks, value.member("map").call(vec![oks.clone()]));
                Some(tried_where(
                    &errs,
                    mapped.member("mapErr").call(vec![errs.clone()]),
                ))
            }
            // A lock's poison, a send that failed and what a thread will give hold what they hold
            // crossed: a thread's, as its join gives it.
            Type::Std(
                StdType::PoisonError
                | StdType::TryLockError
                | StdType::SendError
                | StdType::TrySendError,
                parts,
            ) if let Some(held) = parts.first() => {
                let each = self.crossing(held, instantiation, toward, span)?;
                Some(tried_where(
                    &each,
                    value.member("crossed").call(vec![each.clone()]),
                ))
            }
            Type::Std(StdType::JoinHandle | StdType::ScopedJoinHandle, parts)
                if let Some(held) = parts.first() =>
            {
                let there = self.placed_crossing(held, instantiation, toward, span)?;
                Some(value.member("crossed").call(vec![there]))
            }
            // A heap's guard given back is the guard of the caller's heap where it is of a copy
            // lent of it, and otherwise a view of the guard, as one handed is.
            Type::Std(StdType::PeekMut, parts)
                if toward == Toward::Caller
                    && let Some(held) = parts.first() =>
            {
                let there = self.placed_crossing(held, instantiation, toward, span)?;
                let back = self.placed_crossing(held, instantiation, toward.back(), span)?;
                Some(value.member("givenBack").call(vec![there, back]))
            }
            // A channel's end is a view of the caller's, which sends each message crossed back
            // and receives each crossed, and a heap's guard a view of the caller's guard, which
            // reads its greatest crossed and writes it crossed back.
            Type::Std(
                StdType::Sender | StdType::SyncSender | StdType::Receiver | StdType::PeekMut,
                parts,
            ) if let Some(held) = parts.first() => {
                self.crossed_placed(value, held, instantiation, toward, span)
            }
            // A lazy cell is made again of what it holds, and one not yet made of a closure that
            // forces the original's.
            Type::Std(StdType::LazyCell | StdType::LazyLock, parts)
                if let Some(held) = parts.first() =>
            {
                let there = self.placed_crossing(held, instantiation, toward, span)?;
                Some(value.member("crossed").call(vec![there]))
            }
            // A future crosses as a view that polls it, where what it gives is held otherwise.
            Type::Std(StdType::Future, parts)
                if let Some(output) = parts.first()
                    && self.module.held_otherwise(output, instantiation) =>
            {
                let there = self.placed_crossing(output, instantiation, toward, span)?;
                Some(value.member("crossed").call(vec![there]))
            }
            // What Swift writes alike on both sides crosses as itself.
            Type::Std(..) if self.module.written_alike(declared, instantiation, span) => {
                Some(value)
            }
            Type::Std(..) => self.module.unsupported(Some(span), CROSSING),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::Adt(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::TraitObject(_)
            | Type::Host(_) => {
                self.module.error(
                    span,
                    "rydshift: a standard type crossing generic code that is none",
                );
                None
            }
        }
    }
}
