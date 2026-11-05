//! What of the standard library TypeScript does not translate: threads, waits, unwinding,
//! `NonZero::from_str_radix`, a heap's `PeekMut`, `Wrapping` and `Saturating`, and the errors of a
//! `RefCell`'s fallible borrows.
//! The runtime has one thread, so some of it would be exact there, but only a thread's own
//! statics are generated: each other call is rejected where it is, and each type where an item
//! declares it.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::item::{Code, Constant, ConstantKind, Function, Item};
use rydshift_ir::std_item::collection::CollectionFunction;
use rydshift_ir::std_item::collection_method::{CollectionCall, CollectionOperation};
use rydshift_ir::std_item::sync::SyncFunction;
use rydshift_ir::std_item::thread::ThreadFunction;
use rydshift_ir::std_item::unwind::UnwindFunction;
use rydshift_ir::std_item::{StdItem, StdType};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{Captures, Type};

use super::TsCodegen;

/// A family of the standard library the TypeScript back end does not translate.
#[derive(Clone, Copy)]
pub(crate) enum Untranslated {
    Threads,
    /// A `thread_local!` whose value Rust drops as its thread ends, and on the main thread only
    /// where the platform runs it at exit.
    ThreadLocalDestructors,
    Atomics,
    Condvars,
    Barriers,
    Channels,
    Unwinding,
    PanicHooks,
    IoErrors,
    AssertUnwindSafe,
    NonZeroFromStrRadix,
    PeekMut,
    Wrapping,
    Saturating,
    /// A trait's method that sorts what its own type parameters build, which each call through
    /// the trait hands the impl that meets it.
    RequiredLayouts,
    /// What `RefCell::try_borrow` and `try_borrow_mut` give while the cell is borrowed.
    BorrowErrors,
}

impl Untranslated {
    const fn described(self) -> &'static str {
        match self {
            Self::Threads => "threads",
            Self::ThreadLocalDestructors => "a `thread_local!` whose value has a destructor",
            Self::Atomics => "atomics",
            Self::Condvars => "`Condvar`",
            Self::Barriers => "`Barrier`",
            Self::Channels => "the channels of `std::sync::mpsc`",
            Self::Unwinding => "`catch_unwind`, `resume_unwind` or `panic_any`",
            Self::PanicHooks => "panic hooks",
            Self::IoErrors => "`io::Error`",
            Self::AssertUnwindSafe => "`AssertUnwindSafe`",
            Self::NonZeroFromStrRadix => "`NonZero::from_str_radix`",
            Self::PeekMut => "`BinaryHeap::peek_mut`",
            Self::Wrapping => "`num::Wrapping`",
            Self::Saturating => "`num::Saturating`",
            Self::RequiredLayouts => {
                "a trait's method that sorts what its own type parameters build"
            }
            Self::BorrowErrors => "the errors of `RefCell::try_borrow` and `try_borrow_mut`",
        }
    }

    fn message(self) -> String {
        format!(
            "rydshift: the TypeScript back end does not translate {}",
            self.described()
        )
    }

    /// The family a function of `std::thread` is of, where TypeScript does not translate it: a
    /// thread's own statics are translated, and threads are not.
    pub(crate) const fn of_thread(function: ThreadFunction) -> Option<Self> {
        match function {
            ThreadFunction::LocalKeyWith
            | ThreadFunction::LocalKeyTryWith
            | ThreadFunction::LocalKeySet
            | ThreadFunction::LocalKeyTake
            | ThreadFunction::LocalKeyReplace
            | ThreadFunction::LocalKeyGet
            | ThreadFunction::LocalKeyUpdate
            | ThreadFunction::LocalKeyWithBorrow
            | ThreadFunction::LocalKeyWithBorrowMut => None,
            ThreadFunction::Spawn
            | ThreadFunction::Sleep
            | ThreadFunction::SleepMs
            | ThreadFunction::Park
            | ThreadFunction::ParkTimeout
            | ThreadFunction::AvailableParallelism
            | ThreadFunction::Current
            | ThreadFunction::Scope
            | ThreadFunction::ScopeSpawn
            | ThreadFunction::ScopedJoinHandleJoin
            | ThreadFunction::ScopedJoinHandleIsFinished
            | ThreadFunction::ScopedJoinHandleThread
            | ThreadFunction::JoinHandleJoin
            | ThreadFunction::JoinHandleIsFinished
            | ThreadFunction::JoinHandleThread
            | ThreadFunction::BuilderNew
            | ThreadFunction::BuilderName
            | ThreadFunction::BuilderStackSize
            | ThreadFunction::BuilderSpawn
            | ThreadFunction::BuilderSpawnScoped
            | ThreadFunction::ThreadName
            | ThreadFunction::ThreadId
            | ThreadFunction::ThreadUnpark
            | ThreadFunction::ThreadIdAsU64 => Some(Self::Threads),
        }
    }

    pub(crate) const fn of_sync(function: SyncFunction) -> Self {
        match function {
            SyncFunction::CondvarNew
            | SyncFunction::CondvarWait
            | SyncFunction::CondvarWaitWhile
            | SyncFunction::CondvarWaitTimeout
            | SyncFunction::CondvarWaitTimeoutMs
            | SyncFunction::CondvarWaitTimeoutWhile
            | SyncFunction::CondvarNotifyOne
            | SyncFunction::CondvarNotifyAll
            | SyncFunction::WaitTimeoutResultTimedOut => Self::Condvars,
            SyncFunction::BarrierNew
            | SyncFunction::BarrierWait
            | SyncFunction::BarrierWaitResultIsLeader => Self::Barriers,
            SyncFunction::Channel
            | SyncFunction::SyncChannel
            | SyncFunction::SenderSend
            | SyncFunction::SyncSenderSend
            | SyncFunction::SyncSenderTrySend
            | SyncFunction::ReceiverRecv
            | SyncFunction::ReceiverTryRecv
            | SyncFunction::ReceiverRecvTimeout
            | SyncFunction::ReceiverIter
            | SyncFunction::ReceiverTryIter => Self::Channels,
        }
    }

    pub(crate) const fn of_unwind(function: UnwindFunction) -> Self {
        match function {
            UnwindFunction::CatchUnwind
            | UnwindFunction::ResumeUnwind
            | UnwindFunction::PanicAny => Self::Unwinding,
            UnwindFunction::SetHook
            | UnwindFunction::TakeHook
            | UnwindFunction::HookInfoPayload
            | UnwindFunction::HookInfoPayloadAsStr
            | UnwindFunction::HookInfoLocation
            | UnwindFunction::LocationCaller
            | UnwindFunction::LocationFile
            | UnwindFunction::LocationLine
            | UnwindFunction::LocationColumn => Self::PanicHooks,
        }
    }

    /// The family a call of `item` is of, where TypeScript does not translate it.
    pub(crate) const fn of_item(item: StdItem) -> Option<Self> {
        match item {
            StdItem::Thread(function) => Self::of_thread(function),
            StdItem::Sync(function) => Some(Self::of_sync(function)),
            StdItem::Atomic(_) => Some(Self::Atomics),
            StdItem::Unwind(function) => Some(Self::of_unwind(function)),
            StdItem::Collection(
                CollectionFunction::PeekMutPop | CollectionFunction::PeekMutRefresh,
            )
            | StdItem::CollectionMethod(CollectionCall {
                operation: CollectionOperation::PeekMut,
                ..
            }) => Some(Self::PeekMut),
            StdItem::Any(_)
            | StdItem::Cell(_)
            | StdItem::Char(_)
            | StdItem::Clone(_)
            | StdItem::Collection(_)
            | StdItem::Cmp(_)
            | StdItem::Duration(_)
            | StdItem::Fmt(_)
            | StdItem::Future(_)
            | StdItem::Hint(_)
            | StdItem::Iter(_)
            | StdItem::Mem(_)
            | StdItem::Num(_)
            | StdItem::OptionResult(_)
            | StdItem::Ops(_)
            | StdItem::Panic(_)
            | StdItem::Range(_)
            | StdItem::Slice(_)
            | StdItem::String(_)
            | StdItem::Vec(_)
            | StdItem::Library(_)
            | StdItem::CollectionMethod(_) => None,
        }
    }

    /// The family a standard type is of, where TypeScript does not translate it.
    pub(crate) const fn of_type(std_type: StdType) -> Option<Self> {
        Some(match std_type {
            StdType::JoinHandle
            | StdType::ScopedJoinHandle
            | StdType::ThreadScope
            | StdType::ThreadBuilder
            | StdType::Thread
            | StdType::ThreadId => Self::Threads,
            StdType::Condvar | StdType::WaitTimeoutResult => Self::Condvars,
            StdType::Barrier | StdType::BarrierWaitResult => Self::Barriers,
            StdType::Sender
            | StdType::SyncSender
            | StdType::Receiver
            | StdType::SendError
            | StdType::TrySendError
            | StdType::RecvError
            | StdType::TryRecvError
            | StdType::RecvTimeoutError => Self::Channels,
            StdType::BorrowError | StdType::BorrowMutError => Self::BorrowErrors,
            StdType::Atomic | StdType::AtomicOrdering => Self::Atomics,
            StdType::PanicHookInfo | StdType::PanicLocation => Self::PanicHooks,
            StdType::IoError => Self::IoErrors,
            StdType::AssertUnwindSafe => Self::AssertUnwindSafe,
            StdType::PeekMut => Self::PeekMut,
            StdType::Wrapping => Self::Wrapping,
            StdType::Saturating => Self::Saturating,
            StdType::LocalKey
            | StdType::AccessError
            | StdType::Option
            | StdType::Result
            | StdType::String
            | StdType::Vec
            | StdType::SliceIter
            | StdType::SliceIterMut
            | StdType::OptionIter
            | StdType::RangeInclusive
            | StdType::Range
            | StdType::RangeFrom
            | StdType::Box
            | StdType::Rc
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
            | StdType::Future
            | StdType::Context
            | StdType::Waker
            | StdType::Poll
            | StdType::Bound
            | StdType::Cow
            | StdType::RangeView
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
            | StdType::DebugStruct
            | StdType::DebugTuple
            | StdType::DebugList
            | StdType::DebugSet
            | StdType::DebugMap
            | StdType::HashMap
            | StdType::HashSet
            | StdType::BTreeMap
            | StdType::BTreeSet
            | StdType::VecDeque
            | StdType::BinaryHeap
            | StdType::Reverse
            | StdType::HashMapIntoIter
            | StdType::HashMapIter
            | StdType::MapValues
            | StdType::MapKeys
            | StdType::BTreeMapRange
            | StdType::HashEntry(_)
            | StdType::BTreeEntry(_)
            | StdType::RangeTo
            | StdType::RangeToInclusive
            | StdType::Peekable
            | StdType::TypeId
            | StdType::Discriminant
            | StdType::NonZero
            | StdType::Iterated(_)
            | StdType::Iterator => return None,
        })
    }
}

/// The first family TypeScript does not translate that `ty` holds anywhere in it. A type of the
/// crate is judged where it is declared, not where it is named.
fn untranslated_in(ty: &Type) -> Option<Untranslated> {
    match ty {
        Type::Std(std_type, arguments) => {
            Untranslated::of_type(*std_type).or_else(|| arguments.iter().find_map(untranslated_in))
        }
        Type::Adt(_, parts) | Type::Tuple(parts) => parts.iter().find_map(untranslated_in),
        Type::Reference { pointee, .. } | Type::Slice(pointee) => untranslated_in(pointee),
        Type::Array { element, .. } => untranslated_in(element),
        Type::Function {
            params,
            output,
            captures,
            ..
        } => {
            let owned: &[Type] = match captures {
                Captures::Owned(owned) => owned.as_slice(),
                Captures::None | Captures::Unknown => &[],
            };
            params
                .iter()
                .chain(std::iter::once(&**output))
                .chain(owned)
                .find_map(untranslated_in)
        }
        Type::TraitObject(object) => object
            .associated
            .iter()
            .find_map(|(_, associated)| untranslated_in(associated)),
        Type::Projection { trait_ref, .. } => std::iter::once(&trait_ref.self_ty)
            .chain(&trait_ref.arguments)
            .find_map(untranslated_in),
        Type::Host(host) => host.arguments().iter().find_map(untranslated_in),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_) => None,
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// A call of a family TypeScript does not translate, rejected where it is.
    pub(crate) fn reject_untranslated(
        &self,
        family: Untranslated,
        span: SpanId,
    ) -> JsExpression<'a> {
        self.rejected(span, family.message())
    }

    /// Rejects each type `item` declares that holds a family TypeScript does not translate,
    /// where it is declared, and a `thread_local!` whose value has a destructor.
    pub(crate) fn reject_untranslated_declarations(&self, item: &Item) {
        match item {
            Item::Adt(adt) => self.reject_declared(
                adt.fields()
                    .into_iter()
                    .flat_map(|fields| &fields.variants)
                    .flat_map(|variant| &variant.fields)
                    .map(|field| &field.ty),
                adt.symbol,
            ),
            Item::TypeAlias(alias) => self.reject_declared([&alias.ty], alias.symbol),
            Item::Constant(constant) => self.reject_constant(constant),
            Item::Function(function) => self.reject_signature(function),
            Item::Trait(trait_item) => {
                for method in &trait_item.methods {
                    self.reject_declared(
                        method.params.iter().chain([&method.output]),
                        method.symbol,
                    );
                }
                for constant in &trait_item.associated_constants {
                    self.reject_declared([&constant.ty], constant.symbol);
                }
                self.reject_declared(
                    trait_item
                        .associated_types
                        .iter()
                        .filter_map(|associated| associated.default.as_ref()),
                    trait_item.symbol,
                );
            }
            Item::Impl(implementation) => {
                self.reject_declared(
                    std::iter::once(&implementation.self_ty)
                        .chain(
                            implementation
                                .trait_ref
                                .iter()
                                .flat_map(|trait_ref| &trait_ref.arguments),
                        )
                        .chain(
                            implementation
                                .associated_types
                                .iter()
                                .map(|associated| &associated.ty),
                        ),
                    implementation.symbol,
                );
                for function in &implementation.functions {
                    self.reject_signature(function);
                }
                for constant in &implementation.associated_constants {
                    self.reject_constant(constant);
                }
            }
        }
    }

    fn reject_constant(&self, constant: &Constant) {
        let held_drops = matches!(
            &constant.ty,
            Type::Std(StdType::LocalKey, held)
                if held.first().is_some_and(|held| self.needs_drop(held))
        );
        match constant.kind {
            ConstantKind::ThreadLocal if held_drops => {
                if let Some(span) = self.symbol_span(constant.symbol) {
                    self.error(span, Untranslated::ThreadLocalDestructors.message());
                }
            }
            ConstantKind::ThreadLocal | ConstantKind::Const(_) | ConstantKind::Static { .. } => {
                self.reject_declared([&constant.ty], constant.symbol);
            }
        }
    }

    /// A function's parameters, each where it is declared, and what it gives, at the function.
    fn reject_signature(&self, function: &Function) {
        if let Code::Body { params, .. } = &function.code {
            for param in params {
                if let Some(family) = untranslated_in(&param.ty) {
                    self.error(param.span, family.message());
                }
            }
        }
        self.reject_declared([&function.output], function.symbol);
    }

    fn reject_declared<'t>(&self, types: impl IntoIterator<Item = &'t Type>, symbol: SymbolId) {
        if let Some(family) = types.into_iter().find_map(untranslated_in)
            && let Some(span) = self.symbol_span(symbol)
        {
            self.error(span, family.message());
        }
    }
}
