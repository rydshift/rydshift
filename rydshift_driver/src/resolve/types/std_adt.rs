//! Standard library algebraic data types.

use rustc_middle::ty::{AdtDef, GenericArgsRef, IsRigid, Ty, TyKind, Unnormalized};
use rustc_span::Span;
use rydshift_ir::std_item::iterator_type::{NamedTypes, StdIterator};
use rydshift_ir::std_item::sync::holds_receiver;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::Type;
use rydshift_ir::types::{StdAssociatedType, Tys};

use super::super::Resolver;
use super::super::classify::scan::has_needs;
use super::super::paths::{is_cow, is_erased_runtime_type, is_transparent_wrapper, std_path};
use super::super::selection::{reveal_opaque, std_trait_def};

impl<'tcx> Resolver<'tcx> {
    pub(super) fn std_adt_type(
        &self,
        adt: &AdtDef<'tcx>,
        args: GenericArgsRef<'tcx>,
        ty: Ty<'tcx>,
        span: Span,
    ) -> Type {
        if is_transparent_wrapper(self.tcx, adt.did())
            && let Some(wrapped) = args.types().next()
        {
            return self.resolve_type(wrapped, span);
        }
        // A `Cow` borrows or owns, which the runtime tells apart.
        if is_cow(self.tcx, adt.did()) {
            let Some(borrowed) = args.types().next() else {
                return self.unresolved_type(ty, span);
            };
            let owned = self.owned_type(borrowed, span);
            return Type::Std(
                StdType::Cow,
                Tys::new(vec![self.resolve_type(borrowed, span), owned]),
            );
        }
        let path = std_path(self.tcx, adt.did());
        // `future::ready`'s future is a future of what it holds, which it drops unpolled.
        if path == "core::future::ready::Ready"
            && let Some(held) = args.types().next()
        {
            let output = self.resolve_type(held, span);
            let mut arguments = vec![output.clone()];
            if held.needs_drop(self.tcx, self.typing_env()) {
                arguments.push(output);
            }
            return Type::Std(StdType::Future, Tys::new(arguments));
        }
        match StdType::parse(&path) {
            Some(kind @ (StdType::Peekable | StdType::VecSplice)) => self
                .std_iterator_type(kind, ty, span)
                .unwrap_or_else(|| self.unresolved_type(ty, span)),
            Some(std_type) => {
                // An address of either version is one of the two it may hold.
                if std_type == StdType::IpAddr {
                    return Type::Std(
                        StdType::IpAddr,
                        Tys::new(vec![
                            Type::Std(StdType::Ipv4Addr, Tys::new(Vec::new())),
                            Type::Std(StdType::Ipv6Addr, Tys::new(Vec::new())),
                        ]),
                    );
                }
                if std_type == StdType::SocketAddr {
                    return Type::Std(
                        StdType::SocketAddr,
                        Tys::new(vec![
                            Type::Std(StdType::SocketAddrV4, Tys::new(Vec::new())),
                            Type::Std(StdType::SocketAddrV6, Tys::new(Vec::new())),
                        ]),
                    );
                }
                let arity = match std_type {
                    StdType::Option | StdType::Discriminant | StdType::NonZero => 1,
                    StdType::OnceCell | StdType::OnceLock => 1,
                    StdType::Cursor | StdType::IoTake => 1,
                    // The type of the elements it lends.
                    StdType::BorrowedBuf | StdType::BorrowedCursor => 1,
                    // Each of the reader or writer it wraps, and a writer's error of its writer.
                    StdType::BufReader
                    | StdType::BufWriter
                    | StdType::LineWriter
                    | StdType::IntoInnerError => 1,
                    StdType::WriterPanicked | StdType::IoSlice | StdType::IoSliceMut => 0,
                    StdType::IoChain => 2,
                    StdType::SeekFrom | StdType::IoEmpty | StdType::IoRepeat | StdType::IoSink => 0,
                    // A lazy cell's closure is a value it holds, which its drop drops.
                    StdType::LazyCell | StdType::LazyLock => 2,
                    StdType::Result | StdType::ControlFlow => 2,
                    StdType::Vec
                    | StdType::SliceIter
                    | StdType::SliceIterMut
                    | StdType::OptionIter => 1,
                    StdType::VecSplice | StdType::Windows | StdType::Chunks => 1,
                    StdType::RangeInclusive => 1,
                    StdType::Range => 1,
                    StdType::RangeFrom => 1,
                    StdType::Box
                    | StdType::Rc
                    | StdType::Weak
                    | StdType::Mutex
                    | StdType::MutexGuard
                    | StdType::RwLock
                    | StdType::RwLockReadGuard
                    | StdType::RwLockWriteGuard
                    | StdType::PoisonError
                    | StdType::TryLockError
                    | StdType::Cell
                    | StdType::RefCell
                    | StdType::Ref
                    | StdType::RefMut
                    | StdType::MaybeUninit
                    | StdType::ManuallyDrop
                    | StdType::UnsafeCell => 1,
                    StdType::String
                    | StdType::FmtArguments
                    | StdType::FmtArgument
                    | StdType::ExitCode
                    | StdType::Stdout
                    | StdType::StdoutLock
                    | StdType::Stderr
                    | StdType::StderrLock
                    | StdType::Stdin
                    | StdType::StdinLock => 0,
                    StdType::ParseIntError
                    | StdType::Utf8Error
                    | StdType::FromUtf8Error
                    | StdType::TryFromIntError
                    | StdType::TryFromCharError
                    | StdType::CharTryFromError
                    | StdType::TryFromSliceError
                    | StdType::Duration
                    | StdType::ParseFloatError
                    | StdType::ParseBoolError
                    | StdType::ParseCharError
                    | StdType::DecodeUtf16Error
                    | StdType::Utf8Chunk
                    | StdType::FpCategory
                    | StdType::IntErrorKind
                    | StdType::Ordering
                    | StdType::TypeId
                    | StdType::Assume
                    | StdType::Alignment
                    | StdType::AssertKind
                    | StdType::Chars
                    | StdType::CharToLowercase
                    | StdType::CharToUppercase
                    | StdType::Instant
                    | StdType::SystemTime
                    | StdType::SystemTimeError
                    | StdType::DefaultHasher
                    | StdType::RandomState
                    | StdType::RangeFull => 0,
                    StdType::BuildHasherDefault => 1,
                    StdType::PhantomData => 1,
                    StdType::Future => 1,
                    StdType::Context | StdType::ContextBuilder => 0,
                    StdType::Waker
                    | StdType::LocalWaker
                    | StdType::RawWaker
                    | StdType::RawWakerVTable => 0,
                    StdType::Poll => 1,
                    StdType::Bound | StdType::RangeView => 1,
                    StdType::Cow => 2,
                    StdType::Pin => 1,
                    StdType::CharIndices
                    | StdType::Bytes
                    | StdType::SplitWhitespace
                    | StdType::Lines => 0,
                    // A split keeps the pattern it searches by, which it owns.
                    StdType::StrSplit => 1,
                    StdType::FmtError
                    | StdType::Formatter
                    | StdType::Layout
                    | StdType::LayoutError
                    | StdType::DebugStruct
                    | StdType::DebugTuple
                    | StdType::DebugList
                    | StdType::DebugSet
                    | StdType::DebugMap => 0,
                    // A hash map or set keeps what builds its hashers.
                    StdType::HashMap => 3,
                    StdType::HashSet => 2,
                    StdType::BTreeMap => 2,
                    StdType::BTreeSet
                    | StdType::VecDeque
                    | StdType::LinkedList
                    | StdType::BinaryHeap
                    | StdType::PeekMut
                    | StdType::Reverse
                    | StdType::Wrapping
                    | StdType::Saturating
                    | StdType::AssertUnwindSafe => 1,
                    StdType::HashMapIntoIter
                    | StdType::HashMapIter
                    | StdType::MapValues
                    | StdType::MapKeys
                    | StdType::MapIntoKeys
                    | StdType::MapIntoValues
                    | StdType::BTreeMapRange => 2,
                    StdType::HashEntry(_) | StdType::BTreeEntry(_) => 2,
                    StdType::RangeTo => 1,
                    StdType::RangeToInclusive => 1,
                    StdType::Peekable | StdType::Iterator | StdType::Iterated(_) => 1,
                    // What a thread gives, what a channel carries, what an atomic holds and
                    // what each thread's own value is.
                    StdType::JoinHandle
                    | StdType::ScopedJoinHandle
                    | StdType::LocalKey
                    | StdType::Sender
                    | StdType::SyncSender
                    | StdType::Receiver
                    | StdType::SendError
                    | StdType::TrySendError
                    | StdType::Atomic => 1,
                    StdType::ThreadScope
                    | StdType::ThreadBuilder
                    | StdType::Thread
                    | StdType::ThreadId
                    | StdType::Condvar
                    | StdType::WaitTimeoutResult
                    | StdType::Barrier
                    | StdType::BarrierWaitResult
                    | StdType::RecvError
                    | StdType::BorrowError
                    | StdType::BorrowMutError
                    | StdType::TryRecvError
                    | StdType::RecvTimeoutError
                    | StdType::AtomicOrdering
                    | StdType::Ipv6MulticastScope
                    | StdType::IoError
                    | StdType::IoErrorKind
                    | StdType::IpAddr
                    | StdType::Ipv4Addr
                    | StdType::Ipv6Addr
                    | StdType::SocketAddr
                    | StdType::SocketAddrV4
                    | StdType::SocketAddrV6
                    | StdType::AddrParseError
                    | StdType::TryReserveError
                    | StdType::AccessError
                    | StdType::PanicHookInfo
                    | StdType::PanicLocation
                    | StdType::Path(_)
                    | StdType::CStr(_)
                    | StdType::Env(_)
                    | StdType::Fs(_)
                    | StdType::Process(_)
                    | StdType::ProcMacro(_)
                    | StdType::Once
                    | StdType::OnceState => 0,
                };
                let mut arguments: Vec<_> = args
                    .types()
                    .take(arity)
                    .map(|argument| {
                        // A `PhantomData` holds nothing of the type it names, whose name and
                        // identity are rustc's, so one no back end may express names no type.
                        if std_type == StdType::PhantomData && has_needs(self.tcx, argument) {
                            Type::Never
                        } else {
                            self.resolve_type(argument, span)
                        }
                    })
                    .collect();
                // The result-shaped representation orders Continue before Break.
                if std_type == StdType::ControlFlow {
                    arguments.reverse();
                }
                Type::Std(std_type, Tys::new(arguments))
            }
            // An iterator of a type the IR names keeps that name, which says what it is.
            None => self
                .std_iterator_type(
                    StdIterator::parse(&path).map_or(StdType::Iterator, StdType::Iterated),
                    ty,
                    span,
                )
                .unwrap_or_else(|| self.unresolved_type(ty, span)),
        }
    }
}
