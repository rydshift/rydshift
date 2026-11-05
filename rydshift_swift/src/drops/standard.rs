//! The glue of the standard library's types: a collection's, an option's, a range's or a box's is
//! what it holds; a pointer's, a borrow's or a guard's gives back what it holds; an iterator's is
//! what it still holds of what it owns, and a map's vacant entry's its key.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::{EntryVariant, StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::{Glue, drop_each};
use crate::SwiftCodegen;
use crate::swift::{Expression, Statement};
use crate::types::runtime_future_output;

/// How the glue of a type of the standard library's is made.
#[derive(Clone, Copy)]
enum Held {
    /// A vector's elements, each dropped in order.
    Elements,
    /// A deque's elements, front to back, as its two halves are dropped one after the other.
    Ring,
    /// A heap's elements, in the order its vector holds them.
    Heap,
    /// What a tree holds, which it drops with the drops it was made with, each child's subtree
    /// before its node's own pairs, as `drop_tree` does.
    Tree,
    /// The key a vacant entry of a tree holds, which it drops with its map's drops.
    TreeKey,
    /// What a `Reverse`, a `Wrapping`, a `Saturating` or a `SendError` wraps.
    Wrapped,
    /// What the variants named hold.
    Variants(&'static [&'static str]),
    /// A range's ends, these fields of it, each dropped in order.
    Span(&'static [&'static str]),
    /// What a `Ready` holds.
    Ready,
    /// What an owned `Cow` owns; a borrowed one owns nothing.
    Owned,
    /// What `Some` holds.
    Payload,
    /// What `Ok` or `Err` holds.
    Cases,
    /// What a box holds, or the function's `Owning` a box of one is.
    Boxed,
    /// What a pin pins.
    Pinned,
    /// What a cell or a lock holds.
    Contents,
    /// A hash map's or a hash set's state, then its entries in the order it iterates, the rest
    /// left undropped once one panics, as hashbrown's table drops them.
    Table,
    /// What a lock's error would have given.
    Poisoned,
    /// The `PoisonError` a `try_lock`'s error may hold.
    TryLocked,
    /// An `Rc`'s reference, and what it holds once none is left.
    Counted,
    /// A weak reference, given back.
    Weak,
    /// A guard's borrow or lock, given back.
    Guard,
    /// A heap's guard, which sifts the greatest down where it was lent mutably, by comparisons
    /// that may panic.
    Sifting,
    /// A thread's handle let go of, which drops what the thread gives, or its panic's payload,
    /// where nothing joined it.
    Joined,
    /// A channel's sender or receiver, whose drop disconnects it, and drops what a receiver's
    /// channel still holds.
    Channel,
    /// What a future's body holds across a suspension, which its type names after what it gives.
    Suspended,
    /// What an iterator still holds of what its type says it owns, which the runtime's drops.
    Iterated,
    /// What an iterator the IR names no further still holds: a drain's, a tree's, or one a value
    /// was made by its `IntoIterator`, which holds what that made of the value.
    Made,
    /// The key a vacant entry of a hash map holds; an occupied one dropped its key as it was made.
    VacantKey,
    /// Nothing: neither `MaybeUninit` nor `ManuallyDrop` drops what it holds.
    Kept,
    /// Nothing: it owns no value of its type arguments, as a borrowing iterator, a formatter's
    /// builder, a hasher or an error does.
    Borrowed,
    /// Glue the Swift back end does not generate where what the type holds has any.
    Untranslated,
}

impl Held {
    fn of(std_type: StdType) -> Held {
        match std_type {
            StdType::Vec => Held::Elements,
            StdType::VecDeque => Held::Ring,
            StdType::BinaryHeap => Held::Heap,
            StdType::BTreeMap | StdType::BTreeSet => Held::Tree,
            StdType::BTreeEntry(EntryVariant::Entry | EntryVariant::Vacant) => Held::TreeKey,
            StdType::Reverse
            | StdType::Wrapping
            | StdType::Saturating
            | StdType::AssertUnwindSafe
            | StdType::SendError => Held::Wrapped,
            StdType::Bound => Held::Variants(&["Included", "Excluded"]),
            StdType::TrySendError => Held::Variants(&["Full", "Disconnected"]),
            StdType::Range | StdType::RangeInclusive => Held::Span(&["start", "end"]),
            StdType::RangeFrom => Held::Span(&["start"]),
            StdType::RangeTo | StdType::RangeToInclusive => Held::Span(&["end"]),
            StdType::Poll => Held::Ready,
            StdType::Cow => Held::Owned,
            StdType::Option => Held::Payload,
            StdType::Result => Held::Cases,
            StdType::Box => Held::Boxed,
            StdType::Pin => Held::Pinned,
            StdType::Cell | StdType::RefCell | StdType::Mutex | StdType::RwLock => Held::Contents,
            StdType::PoisonError => Held::Poisoned,
            StdType::HashMap | StdType::HashSet => Held::Table,
            StdType::TryLockError => Held::TryLocked,
            StdType::Rc => Held::Counted,
            StdType::Weak => Held::Weak,
            StdType::Ref
            | StdType::RefMut
            | StdType::MutexGuard
            | StdType::RwLockReadGuard
            | StdType::RwLockWriteGuard => Held::Guard,
            StdType::PeekMut => Held::Sifting,
            StdType::Future => Held::Suspended,
            StdType::JoinHandle | StdType::ScopedJoinHandle => Held::Joined,
            StdType::Sender | StdType::SyncSender | StdType::Receiver => Held::Channel,
            StdType::Iterated(_) | StdType::Peekable | StdType::VecSplice => Held::Iterated,
            StdType::Iterator => Held::Made,
            StdType::HashEntry(EntryVariant::Entry | EntryVariant::Vacant) => Held::VacantKey,
            StdType::MaybeUninit | StdType::ManuallyDrop => Held::Kept,
            StdType::HashEntry(EntryVariant::Occupied)
            | StdType::BTreeEntry(EntryVariant::Occupied)
            | StdType::String
            | StdType::SliceIter
            | StdType::SliceIterMut
            | StdType::OptionIter
            | StdType::Instant
            | StdType::SystemTime
            | StdType::SystemTimeError
            | StdType::DefaultHasher
            | StdType::RandomState
            | StdType::BuildHasherDefault
            | StdType::ExitCode
            | StdType::FmtArguments
            | StdType::FmtArgument
            | StdType::ParseIntError
            | StdType::BorrowError
            | StdType::BorrowMutError
            | StdType::Utf8Error
            | StdType::FromUtf8Error
            | StdType::TryFromIntError
            | StdType::CharTryFromError
            | StdType::Duration
            | StdType::ParseFloatError
            | StdType::ParseBoolError
            | StdType::ParseCharError
            | StdType::Ordering
            | StdType::Alignment
            | StdType::AssertKind
            | StdType::Chars
            | StdType::CharToLowercase
            | StdType::CharToUppercase
            | StdType::RangeFull
            | StdType::PhantomData
            | StdType::Context
            | StdType::Waker
            | StdType::RangeView
            | StdType::Windows
            | StdType::Chunks
            | StdType::CharIndices
            | StdType::Bytes
            | StdType::StrSplit
            | StdType::SplitWhitespace
            | StdType::Lines
            | StdType::FmtError
            | StdType::Formatter
            | StdType::DebugStruct
            | StdType::DebugTuple
            | StdType::DebugList
            | StdType::DebugSet
            | StdType::DebugMap
            | StdType::HashMapIter
            | StdType::MapValues
            | StdType::MapKeys
            | StdType::BTreeMapRange
            | StdType::TypeId
            | StdType::Discriminant
            | StdType::NonZero
            | StdType::ThreadScope
            | StdType::ThreadBuilder
            | StdType::Thread
            | StdType::ThreadId
            | StdType::LocalKey
            | StdType::Condvar
            | StdType::WaitTimeoutResult
            | StdType::Barrier
            | StdType::BarrierWaitResult
            | StdType::RecvError
            | StdType::TryRecvError
            | StdType::RecvTimeoutError
            | StdType::Atomic
            | StdType::AtomicOrdering
            | StdType::IoError
            | StdType::AccessError
            | StdType::PanicHookInfo
            | StdType::PanicLocation => Held::Borrowed,
            StdType::HashMapIntoIter => Held::Untranslated,
        }
    }
}

impl SwiftCodegen<'_> {
    /// What dropping a value of `std_type` of `arguments` runs.
    pub(super) fn std_glue(
        &self,
        std_type: StdType,
        arguments: &[Type],
        visiting: &mut Vec<Type>,
    ) -> Glue {
        match Held::of(std_type) {
            Held::Elements
            | Held::Ring
            | Held::Heap
            | Held::Tree
            | Held::Wrapped
            | Held::Variants(_)
            | Held::Span(_)
            | Held::Ready
            | Held::Payload
            | Held::Cases
            | Held::Boxed
            | Held::Pinned
            | Held::Contents
            | Held::Table
            | Held::Poisoned
            | Held::TryLocked => self.parts_glue(arguments, visiting),
            Held::Channel => Glue::Runs.and(self.parts_glue(arguments, visiting)),
            Held::Counted | Held::Weak | Held::Guard | Held::Joined => {
                Glue::Runs.and(self.parts_glue(arguments, visiting))
            }
            Held::Sifting => Glue::Runs,
            Held::Suspended => self.parts_glue(arguments.get(1..).unwrap_or_default(), visiting),
            Held::Iterated => {
                self.parts_glue(Type::owned_by_iterator(std_type, arguments), visiting)
            }
            Held::Made => Type::owned_by_iterator(std_type, arguments)
                .iter()
                .fold(Glue::Nothing, |glue, made_of| {
                    glue.and(self.made_glue(made_of, visiting))
                }),
            Held::VacantKey | Held::TreeKey => {
                self.parts_glue(arguments.get(..1).unwrap_or_default(), visiting)
            }
            // Its arguments are what it borrows, then what owns one.
            Held::Owned => self.parts_glue(arguments.get(1..2).unwrap_or_default(), visiting),
            Held::Kept | Held::Borrowed => Glue::Nothing,
            Held::Untranslated => match self.parts_glue(arguments, visiting) {
                Glue::Nothing => Glue::Nothing,
                Glue::Runs | Glue::Untranslated(_) | Glue::UntranslatedStd(_) => {
                    Glue::UntranslatedStd(std_type)
                }
            },
        }
    }

    /// What drops `value`, of `ty`, a `std_type` of `arguments` with glue.
    pub(super) fn std_drop(
        &self,
        ty: &Type,
        std_type: StdType,
        arguments: &[Type],
        value: Expression,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        let first = arguments.first();
        let dropped = |value: Expression| {
            vec![Statement::Expression(
                value.member("drop").call(Vec::new()).tried(),
            )]
        };
        Some(match Held::of(std_type) {
            Held::Elements | Held::Ring => match first {
                Some(element) => self.drop_all(element, value.member("elements"), span)?,
                None => Vec::new(),
            },
            Held::Heap => match first {
                Some(element) => self.drop_all(element, value.member("values"), span)?,
                None => Vec::new(),
            },
            Held::Tree | Held::TreeKey => dropped(value),
            Held::Wrapped => match first {
                Some(wrapped) if std_type == StdType::AssertUnwindSafe => {
                    let held = crate::types::asserted(
                        value,
                        &Type::Std(StdType::AssertUnwindSafe, vec![wrapped.clone()]),
                    );
                    self.drop_value(wrapped, held, span)?
                }
                Some(wrapped) => self.drop_value(wrapped, value.member("_0"), span)?,
                None => Vec::new(),
            },
            Held::Variants(cases) => match first {
                Some(end) => {
                    let mut drops = Vec::new();
                    for case in cases {
                        drops.push(Statement::IfCase {
                            case: (*case).to_owned(),
                            bindings: vec![Some("payload".to_owned())],
                            value: value.clone(),
                            then: self.drop_value(end, Expression::name("payload"), span)?,
                        });
                    }
                    drops
                }
                None => Vec::new(),
            },
            Held::Span(ends) => match first {
                Some(end) => {
                    let mut drops = Vec::new();
                    for field in ends {
                        drops.push(self.drop_value(end, value.clone().member(field), span)?);
                    }
                    drop_each(drops)
                }
                None => Vec::new(),
            },
            Held::Ready => match first {
                Some(payload) => vec![Statement::IfCase {
                    case: "ready".to_owned(),
                    bindings: vec![Some("payload".to_owned())],
                    value,
                    then: self.drop_value(payload, Expression::name("payload"), span)?,
                }],
                None => Vec::new(),
            },
            Held::Owned => match arguments.get(1) {
                Some(owned) => vec![Statement::IfCase {
                    case: "Owned".to_owned(),
                    bindings: vec![Some("payload".to_owned())],
                    value,
                    then: self.drop_value(owned, Expression::name("payload"), span)?,
                }],
                None => Vec::new(),
            },
            Held::Payload => match first {
                Some(payload) => vec![Statement::IfCase {
                    case: "some".to_owned(),
                    bindings: vec![Some("payload".to_owned())],
                    value,
                    then: self.drop_value(payload, Expression::name("payload"), span)?,
                }],
                None => Vec::new(),
            },
            // Only the variants whose payload has glue are matched.
            Held::Cases => {
                let mut drops = Vec::new();
                for (case, part) in ["ok", "err"].into_iter().zip(arguments) {
                    let dropped = self.drop_value(part, Expression::name("payload"), span)?;
                    if dropped.is_empty() {
                        continue;
                    }
                    drops.push(Statement::IfCase {
                        case: case.to_owned(),
                        bindings: vec![Some("payload".to_owned())],
                        value: value.clone(),
                        then: dropped,
                    });
                }
                drops
            }
            // A box of a function is the function's `Owning`.
            Held::Boxed if first.is_some_and(|held| self.callable_signature(held).is_some()) => {
                dropped(value)
            }
            // What the box holds is dropped, and Swift frees the box once nothing holds it.
            Held::Boxed => match first {
                Some(held) => self.drop_value(held, value.member("value"), span)?,
                None => Vec::new(),
            },
            Held::Pinned => match first {
                Some(pinned) => self.drop_value(pinned, value, span)?,
                None => Vec::new(),
            },
            Held::Contents => self.cell_drop(first, value, span)?,
            Held::Table => self.table_drop(arguments, value, span)?,
            Held::Poisoned => self.poison_drop(first, value, span)?,
            Held::TryLocked => self.try_lock_drop(arguments, value, span)?,
            Held::Counted => self.rc_drop(first, value, span)?,
            Held::Weak => vec![Statement::Expression(
                value.member("release").call(Vec::new()),
            )],
            Held::Guard | Held::Joined => {
                vec![Statement::Expression(value.member("drop").call(Vec::new()))]
            }
            Held::Channel | Held::Sifting => dropped(value),
            // A future suspended unwinds its body from where it stopped.
            Held::Suspended if runtime_future_output(ty).is_some() => dropped(value),
            Held::Iterated | Held::Made => dropped(value),
            Held::VacantKey => match first {
                Some(key) => vec![Statement::Expression(
                    value
                        .member("drop")
                        .call(vec![self.dropping_closure(key, span)?])
                        .tried(),
                )],
                None => Vec::new(),
            },
            Held::Suspended | Held::Kept | Held::Borrowed | Held::Untranslated => {
                return self.no_glue(span);
            }
        })
    }

    /// What an iterator made of a value of `made_of` by its `IntoIterator` drops: the glue of what
    /// that makes, where it is known or this code is handed its drop, and otherwise the value's,
    /// as an iterator, or a collection's iterator that drops what it gives up, holds it.
    fn made_glue(&self, made_of: &Type, visiting: &mut Vec<Type>) -> Glue {
        let made = Type::Projection {
            trait_ref: Box::new(TraitRef {
                trait_id: TraitId::Std(StdTrait::IntoIterator),
                self_ty: made_of.clone(),
                arguments: Vec::new(),
            }),
            associated: AssociatedTypeId::Std(StdAssociatedType::IntoIter),
        };
        if self.projected_drop_glue(&made).is_some() {
            return Glue::Runs;
        }
        match self.known_projection(&made) {
            Some(known) if known != *made_of => self.glue_within(&known, visiting),
            Some(_) | None => self.glue_within(made_of, visiting),
        }
    }
}
