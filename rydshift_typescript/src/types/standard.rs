//! Standard-library IR types as TypeScript types.

use oxc_ast::ast::TSType;
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::Type;

use super::super::runtime::records::AssertKind;
use super::super::{TsCodegen, runtime::RuntimeType};

impl<'a> TsCodegen<'_, 'a> {
    /// A runtime type that wraps one value, such as a cell or a borrow guard.
    fn wrapper_type(&self, runtime: RuntimeType, arguments: &[Type]) -> TSType<'a> {
        let inner = arguments
            .first()
            .map_or_else(|| self.js.ty_never(), |ty| self.compile_type(ty));
        self.runtime_type_with_arguments(runtime, vec![inner])
    }

    pub(super) fn ts_std_type(&self, ty: &Type) -> TSType<'a> {
        let js = &self.js;
        match ty {
            Type::Std(StdType::String, _) if self.holds_string_objects() => {
                self.runtime_type(RuntimeType::RustString)
            }
            Type::Std(StdType::String | StdType::TypeId, _) => js.ty_string(),
            Type::Std(StdType::PhantomData, _) => js.ty_undefined(),
            Type::Std(StdType::Discriminant, _) => self.runtime_type(RuntimeType::Discriminant),
            Type::Std(StdType::Layout, _) => self.runtime_type(RuntimeType::SortLayout),
            Type::Std(StdType::IoError, _) => self.runtime_type(RuntimeType::IoError),
            Type::Std(StdType::IoErrorKind, _) => self.runtime_type(RuntimeType::ErrorKind),
            Type::Std(StdType::RangeView, arguments) => self.runtime_type_with_arguments(
                RuntimeType::RangeBounds,
                arguments
                    .iter()
                    .map(|argument| self.compile_type(argument))
                    .collect(),
            ),
            // What it borrows, borrowed, and what owns one.
            Type::Std(StdType::Cow, arguments) => self.runtime_type_with_arguments(
                RuntimeType::Cow,
                arguments
                    .iter()
                    .enumerate()
                    .map(|(index, argument)| {
                        if index == 0 {
                            self.compile_type(&Type::Reference {
                                mutable: false,
                                pointee: Box::new(argument.clone()),
                            })
                        } else {
                            self.compile_type(argument)
                        }
                    })
                    .collect(),
            ),
            Type::Std(StdType::Bound, arguments) => self.runtime_type_with_arguments(
                RuntimeType::Bound,
                arguments
                    .iter()
                    .map(|argument| self.compile_type(argument))
                    .collect(),
            ),
            Type::Std(StdType::Future | StdType::Poll, arguments) => {
                let output = arguments
                    .first()
                    .map_or_else(|| js.ty_never(), |inner| self.compile_type(inner));
                let runtime = if matches!(ty, Type::Std(StdType::Future, _)) {
                    RuntimeType::Future
                } else {
                    RuntimeType::Poll
                };
                self.runtime_type_with_arguments(runtime, vec![output])
            }
            Type::Std(StdType::Context, _) => self.runtime_type(RuntimeType::Context),
            Type::Std(StdType::Waker, _) => self.runtime_type(RuntimeType::Waker),
            Type::Std(StdType::Pin, arguments) => arguments
                .first()
                .map_or_else(|| js.ty_never(), |inner| self.compile_type(inner)),
            Type::Std(StdType::Option, arguments) => {
                let payload = arguments
                    .first()
                    .map_or_else(|| js.ty_never(), |inner| self.compile_type(inner));
                self.runtime_type_with_arguments(RuntimeType::Option, vec![payload])
            }
            Type::Std(StdType::Result, arguments) => {
                let ok = arguments
                    .first()
                    .map_or_else(|| js.ty_never(), |inner| self.compile_type(inner));
                let error = arguments
                    .get(1)
                    .map_or_else(|| js.ty_never(), |inner| self.compile_type(inner));
                self.runtime_type_with_arguments(RuntimeType::Result, vec![ok, error])
            }
            Type::Std(StdType::Vec, arguments) => match arguments.first() {
                Some(element) => js.ty_array(self.compile_type(element)),
                None => js.ty_array(js.ty_never()),
            },
            Type::Std(
                StdType::SliceIter
                | StdType::OptionIter
                | StdType::Iterator
                | StdType::VecSplice
                | StdType::Windows
                | StdType::Chunks
                | StdType::CharIndices
                | StdType::Bytes
                | StdType::StrSplit
                | StdType::SplitWhitespace
                | StdType::Lines
                | StdType::SliceIterMut,
                _,
            ) => self.iterator_type(ty),
            Type::Std(StdType::RangeInclusive, arguments) => {
                let argument = arguments
                    .first()
                    .map_or_else(|| js.ty_never(), |element| self.compile_type(element));
                self.runtime_type_with_arguments(RuntimeType::RangeInclusive, vec![argument])
            }
            Type::Std(StdType::Range, arguments) => {
                let argument = arguments
                    .first()
                    .map_or_else(|| js.ty_never(), |element| self.compile_type(element));
                self.runtime_type_with_arguments(RuntimeType::Range, vec![argument])
            }
            // Each is the value it holds: a `NonZero`, a `Wrapping` and a `Saturating` are their
            // integer.
            Type::Std(
                StdType::Box
                | StdType::MaybeUninit
                | StdType::ManuallyDrop
                | StdType::NonZero
                | StdType::Wrapping
                | StdType::Saturating,
                arguments,
            ) => arguments
                .first()
                .map_or_else(|| js.ty_never(), |inner| self.compile_type(inner)),
            Type::Std(StdType::Cell, arguments) => self.wrapper_type(RuntimeType::Cell, arguments),
            Type::Std(StdType::Atomic, arguments) => {
                self.wrapper_type(RuntimeType::Atomic, arguments)
            }
            Type::Std(StdType::AtomicOrdering, _) => self.runtime_type(RuntimeType::AtomicOrdering),
            Type::Std(StdType::Weak, arguments) => self.wrapper_type(RuntimeType::Weak, arguments),
            Type::Std(StdType::Mutex, arguments) => {
                self.wrapper_type(RuntimeType::Mutex, arguments)
            }
            Type::Std(StdType::MutexGuard, arguments) => {
                self.wrapper_type(RuntimeType::MutexGuard, arguments)
            }
            Type::Std(StdType::RwLock, arguments) => {
                self.wrapper_type(RuntimeType::RwLock, arguments)
            }
            Type::Std(StdType::RwLockReadGuard, arguments) => {
                self.wrapper_type(RuntimeType::RwLockReadGuard, arguments)
            }
            Type::Std(StdType::RwLockWriteGuard, arguments) => {
                self.wrapper_type(RuntimeType::RwLockWriteGuard, arguments)
            }
            Type::Std(StdType::PoisonError, arguments) => {
                self.wrapper_type(RuntimeType::PoisonError, arguments)
            }
            Type::Std(StdType::TryLockError, arguments) => {
                self.wrapper_type(RuntimeType::TryLockError, arguments)
            }
            Type::Std(StdType::Instant, _) => self.runtime_type(RuntimeType::Instant),
            Type::Std(StdType::DefaultHasher, _) => self.runtime_type(RuntimeType::DefaultHasher),
            Type::Std(StdType::RandomState, _) => self.runtime_type(RuntimeType::RandomState),
            Type::Std(StdType::BuildHasherDefault, _) => {
                self.runtime_type(RuntimeType::BuildHasherDefault)
            }
            Type::Std(StdType::SystemTime, _) => self.runtime_type(RuntimeType::SystemTime),
            Type::Std(StdType::SystemTimeError, _) => {
                self.runtime_type(RuntimeType::SystemTimeError)
            }
            Type::Std(StdType::RefCell, arguments) => {
                self.wrapper_type(RuntimeType::RefCell, arguments)
            }
            Type::Std(StdType::Ref, arguments) => {
                self.wrapper_type(RuntimeType::BorrowRef, arguments)
            }
            Type::Std(StdType::RefMut, arguments) => {
                self.wrapper_type(RuntimeType::BorrowRefMut, arguments)
            }
            Type::Std(StdType::FmtArguments, _) => self.runtime_type(RuntimeType::Arguments),
            Type::Std(StdType::FmtArgument, _) => self.runtime_type(RuntimeType::Argument),
            Type::Std(StdType::ParseIntError, _) => self.runtime_type(RuntimeType::ParseIntError),
            Type::Std(StdType::Utf8Error, _) => self.runtime_type(RuntimeType::Utf8Error),
            Type::Std(StdType::BorrowError, _) => self.runtime_type(RuntimeType::BorrowError),
            Type::Std(StdType::BorrowMutError, _) => self.runtime_type(RuntimeType::BorrowMutError),
            Type::Std(StdType::FromUtf8Error, _) => self.runtime_type(RuntimeType::FromUtf8Error),
            Type::Std(StdType::TryFromIntError, _) => {
                self.runtime_type(RuntimeType::TryFromIntError)
            }
            Type::Std(StdType::TryFromCharError, _) => {
                self.runtime_type(RuntimeType::TryFromCharError)
            }
            Type::Std(StdType::CharTryFromError, _) => {
                self.runtime_type(RuntimeType::CharTryFromError)
            }
            Type::Std(StdType::TryFromCharError, _) => {
                self.runtime_type(RuntimeType::TryFromCharError)
            }
            Type::Std(StdType::Duration, _) => self.runtime_type(RuntimeType::Duration),
            Type::Std(StdType::ExitCode, _) => js.ty_number(),
            Type::Std(StdType::ParseFloatError, _) => {
                self.runtime_type(RuntimeType::ParseFloatError)
            }
            Type::Std(StdType::ParseBoolError, _) => self.runtime_type(RuntimeType::ParseBoolError),
            Type::Std(StdType::AccessError, _) => self.runtime_type(RuntimeType::AccessError),
            Type::Std(StdType::ParseCharError, _) => self.runtime_type(RuntimeType::ParseCharError),
            Type::Std(StdType::Ordering, _) => self.runtime_type(RuntimeType::Ordering),
            Type::Std(StdType::Alignment, _) => self.runtime_type(RuntimeType::Alignment),
            Type::Std(StdType::AssertKind, _) => js.ty_union(vec![
                js.ty_string_literal(AssertKind::Eq.as_str()),
                js.ty_string_literal(AssertKind::Ne.as_str()),
                js.ty_string_literal(AssertKind::Match.as_str()),
            ]),
            Type::Std(StdType::Chars, _) => self.iterator_type(ty),
            Type::Std(StdType::CharToLowercase, _) => self.runtime_type(RuntimeType::ToLowercase),
            Type::Std(StdType::CharToUppercase, _) => self.runtime_type(RuntimeType::ToUppercase),
            Type::Std(StdType::RangeFull, _) => self.runtime_type(RuntimeType::RangeFull),
            Type::Std(StdType::FmtError, _) => self.runtime_type(RuntimeType::FmtError),
            Type::Std(StdType::Formatter, _) => self.runtime_type(RuntimeType::Formatter),
            Type::Std(StdType::DebugStruct, _) => self.runtime_type(RuntimeType::DebugStruct),
            Type::Std(StdType::DebugTuple, _) => self.runtime_type(RuntimeType::DebugTuple),
            // A set is written as a list is, between braces.
            Type::Std(StdType::DebugList | StdType::DebugSet, _) => {
                self.runtime_type(RuntimeType::DebugList)
            }
            Type::Std(StdType::DebugMap, _) => self.runtime_type(RuntimeType::DebugMap),
            Type::Std(StdType::HashMap | StdType::BTreeMap, arguments) => {
                let runtime = if matches!(ty, Type::Std(StdType::HashMap, _)) {
                    RuntimeType::HashMap
                } else {
                    RuntimeType::BTreeMap
                };
                let key = arguments
                    .first()
                    .map_or_else(|| js.ty_never(), |ty| self.compile_type(ty));
                let value = arguments
                    .get(1)
                    .map_or_else(|| js.ty_never(), |ty| self.compile_type(ty));
                let mut parts = vec![key, value];
                // A hash map's type names what builds its hashers.
                parts.extend(arguments.get(2).map(|state| self.compile_type(state)));
                self.runtime_type_with_arguments(runtime, parts)
            }
            Type::Std(
                kind @ (StdType::HashSet
                | StdType::BTreeSet
                | StdType::VecDeque
                | StdType::BinaryHeap
                | StdType::Reverse
                | StdType::AssertUnwindSafe
                | StdType::Rc
                | StdType::LocalKey),
                arguments,
            ) => {
                let runtime = match kind {
                    StdType::HashSet => RuntimeType::HashSet,
                    StdType::BTreeSet => RuntimeType::BTreeSet,
                    StdType::VecDeque => RuntimeType::VecDeque,
                    StdType::BinaryHeap => RuntimeType::BinaryHeap,
                    StdType::Reverse => RuntimeType::Reverse,
                    StdType::AssertUnwindSafe => RuntimeType::AssertUnwindSafe,
                    StdType::Rc if matches!(arguments.first(), Some(Type::Parameter(_))) => {
                        RuntimeType::RcValue
                    }
                    StdType::Rc => RuntimeType::Rc,
                    StdType::LocalKey => RuntimeType::LocalKey,
                    StdType::Option
                    | StdType::Result
                    | StdType::String
                    | StdType::Vec
                    | StdType::SliceIter
                    | StdType::SliceIterMut
                    | StdType::OptionIter
                    | StdType::RangeInclusive
                    | StdType::Range
                    | StdType::Box
                    | StdType::Weak
                    | StdType::Mutex
                    | StdType::MutexGuard
                    | StdType::RwLock
                    | StdType::RwLockReadGuard
                    | StdType::RwLockWriteGuard
                    | StdType::PoisonError
                    | StdType::TryLockError
                    | StdType::Instant
                    | StdType::SystemTime
                    | StdType::SystemTimeError
                    | StdType::DefaultHasher
                    | StdType::RandomState
                    | StdType::BuildHasherDefault
                    | StdType::Cell
                    | StdType::RefCell
                    | StdType::Ref
                    | StdType::RefMut
                    | StdType::MaybeUninit
                    | StdType::ManuallyDrop
                    | StdType::ExitCode
                    | StdType::FmtArguments
                    | StdType::FmtArgument
                    | StdType::ParseIntError
                    | StdType::Utf8Error
                    | StdType::FromUtf8Error
                    | StdType::TryFromIntError
                    | StdType::TryFromCharError
                    | StdType::CharTryFromError
                    | StdType::TryFromCharError
                    | StdType::Duration
                    | StdType::ParseFloatError
                    | StdType::ParseBoolError
                    | StdType::ParseCharError
                    | StdType::Ordering
                    | StdType::TypeId
                    | StdType::Discriminant
                    | StdType::NonZero
                    | StdType::Alignment
                    | StdType::AssertKind
                    | StdType::Chars
                    | StdType::CharToLowercase
                    | StdType::CharToUppercase
                    | StdType::RangeFull
                    | StdType::PhantomData
                    | StdType::Future
                    | StdType::Context
                    | StdType::Waker
                    | StdType::RangeView
                    | StdType::Poll
                    | StdType::Bound
                    | StdType::Cow
                    | StdType::Pin
                    | StdType::VecSplice
                    | StdType::Windows
                    | StdType::Chunks
                    | StdType::CharIndices
                    | StdType::Bytes
                    | StdType::StrSplit
                    | StdType::SplitWhitespace
                    | StdType::Lines
                    | StdType::FmtError
                    | StdType::Formatter
                    | StdType::Layout
                    | StdType::DebugStruct
                    | StdType::DebugTuple
                    | StdType::DebugList
                    | StdType::DebugSet
                    | StdType::DebugMap
                    | StdType::HashMap
                    | StdType::BTreeMap
                    | StdType::HashMapIntoIter
                    | StdType::HashMapIter
                    | StdType::MapValues
                    | StdType::MapKeys
                    | StdType::MapIntoKeys
                    | StdType::MapIntoValues
                    | StdType::Iterated(_)
                    | StdType::BTreeMapRange
                    | StdType::HashEntry(_)
                    | StdType::BTreeEntry(_)
                    | StdType::RangeTo
                    | StdType::RangeToInclusive
                    | StdType::RangeFrom
                    | StdType::Peekable
                    | StdType::Iterator
                    | StdType::PeekMut
                    | StdType::Wrapping
                    | StdType::Saturating
                    | StdType::JoinHandle
                    | StdType::ScopedJoinHandle
                    | StdType::ThreadScope
                    | StdType::ThreadBuilder
                    | StdType::Thread
                    | StdType::ThreadId
                    | StdType::Condvar
                    | StdType::WaitTimeoutResult
                    | StdType::Barrier
                    | StdType::BarrierWaitResult
                    | StdType::Sender
                    | StdType::SyncSender
                    | StdType::Receiver
                    | StdType::SendError
                    | StdType::TrySendError
                    | StdType::RecvError
                    | StdType::BorrowError
                    | StdType::BorrowMutError
                    | StdType::TryRecvError
                    | StdType::RecvTimeoutError
                    | StdType::IoError
                    | StdType::IoErrorKind
                    | StdType::AccessError
                    | StdType::PanicHookInfo
                    | StdType::PanicLocation => return js.ty_never(),
                    StdType::Atomic | StdType::AtomicOrdering => return js.ty_never(),
                };
                let element = arguments
                    .first()
                    .map_or_else(|| js.ty_never(), |ty| self.compile_type(ty));
                let mut parts = vec![element];
                // A hash set's type names what builds its hashers.
                if *kind == StdType::HashSet {
                    parts.extend(arguments.get(1).map(|state| self.compile_type(state)));
                }
                self.runtime_type_with_arguments(runtime, parts)
            }
            Type::Std(
                StdType::HashMapIntoIter
                | StdType::HashMapIter
                | StdType::BTreeMapRange
                | StdType::MapValues
                | StdType::MapKeys
                | StdType::MapIntoKeys
                | StdType::MapIntoValues,
                _,
            ) => self.iterator_type(ty),
            Type::Std(StdType::Iterated(kind), arguments) => self.iterated_type(*kind, arguments),
            Type::Std(StdType::HashEntry(_), arguments) => {
                let key = arguments
                    .first()
                    .map_or_else(|| js.ty_never(), |ty| self.compile_type(ty));
                let value = arguments
                    .get(1)
                    .map_or_else(|| js.ty_never(), |ty| self.compile_type(ty));
                self.runtime_type_with_arguments(RuntimeType::Entry, vec![key, value])
            }
            Type::Std(StdType::BTreeEntry(_), arguments) => {
                let key = arguments
                    .first()
                    .map_or_else(|| js.ty_never(), |ty| self.compile_type(ty));
                let value = arguments
                    .get(1)
                    .map_or_else(|| js.ty_never(), |ty| self.compile_type(ty));
                self.runtime_type_with_arguments(RuntimeType::BTreeEntry, vec![key, value])
            }
            Type::Std(StdType::RangeTo, arguments) => {
                let element = arguments
                    .first()
                    .map_or_else(|| js.ty_never(), |ty| self.compile_type(ty));
                self.runtime_type_with_arguments(RuntimeType::RangeTo, vec![element])
            }
            Type::Std(StdType::RangeToInclusive, arguments) => {
                let element = arguments
                    .first()
                    .map_or_else(|| js.ty_never(), |ty| self.compile_type(ty));
                self.runtime_type_with_arguments(RuntimeType::RangeToInclusive, vec![element])
            }
            Type::Std(StdType::RangeFrom, arguments) => {
                let element = arguments
                    .first()
                    .map_or_else(|| js.ty_never(), |ty| self.compile_type(ty));
                self.runtime_type_with_arguments(RuntimeType::RangeFrom, vec![element])
            }
            Type::Std(StdType::PeekMut, arguments) => {
                self.wrapper_type(RuntimeType::PeekMut, arguments)
            }
            Type::Std(StdType::Peekable, arguments) => {
                let element = arguments
                    .first()
                    .map_or_else(|| js.ty_never(), |ty| self.compile_type(ty));
                self.runtime_type_with_arguments(RuntimeType::Peekable, vec![element])
            }
            // The back end rejects each of these where an item declares it or a call makes it.
            Type::Std(
                StdType::JoinHandle
                | StdType::ScopedJoinHandle
                | StdType::ThreadScope
                | StdType::ThreadBuilder
                | StdType::Thread
                | StdType::ThreadId
                | StdType::Condvar
                | StdType::WaitTimeoutResult
                | StdType::Barrier
                | StdType::BarrierWaitResult
                | StdType::Sender
                | StdType::SyncSender
                | StdType::Receiver
                | StdType::SendError
                | StdType::TrySendError
                | StdType::RecvError
                | StdType::TryRecvError
                | StdType::RecvTimeoutError,
                _,
            ) => js.ty_never(),
            Type::Std(StdType::PanicLocation, _) => self.runtime_type(RuntimeType::Location),
            Type::Std(StdType::PanicHookInfo, _) => self.runtime_type(RuntimeType::PanicHookInfo),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Parameter(_)
            | Type::Projection { .. } => js.ty_never(),
        }
    }
}
