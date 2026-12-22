//! The runtime's class each of the standard library's iterators is.

use oxc_ast::ast::TSType;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::proc_macro::ProcMacroType;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::types::RuntimeType;

impl<'a> TsCodegen<'_, 'a> {
    /// The runtime's class a standard iterator of type `ty` is, typed by what it holds.
    pub(super) fn iterator_type(&self, ty: &Type) -> TSType<'a> {
        let js = &self.js;
        let item = self.iterated(ty).unwrap_or_else(|| js.ty_never());
        let Type::Std(std_type, arguments) = ty.peel_references() else {
            return self.runtime_type_with_arguments(RuntimeType::Iter, vec![item]);
        };
        let class = match std_type {
            StdType::SliceIter
            | StdType::SliceIterMut
            | StdType::OptionIter
            | StdType::Windows
            | StdType::Chunks
            | StdType::Bytes
            | StdType::HashMapIntoIter
            | StdType::HashMapIter
            | StdType::MapValues
            | StdType::MapKeys => RuntimeType::ArrayIter,
            StdType::CharIndices if self.crossed_iterator(ty) => {
                let source = js.ty_tuple(vec![js.ty_number(), js.ty_string()]);
                return self.runtime_type_with_arguments(RuntimeType::MapIter, vec![source, item]);
            }
            StdType::Chars | StdType::CharIndices => RuntimeType::TextIter,
            StdType::BTreeMapRange => RuntimeType::UncountedIter,
            // A search of text the crate reads the addresses of places each piece it finds.
            StdType::StrSplit | StdType::SplitWhitespace | StdType::Lines
                if self.places_pieces() =>
            {
                return self.runtime_type(RuntimeType::PlacedPieces);
            }
            StdType::StrSplit | StdType::SplitWhitespace | StdType::Lines => RuntimeType::Iter,
            StdType::VecSplice => RuntimeType::SpliceIter,
            StdType::ProcMacro(ProcMacroType::TokenStreamIntoIter) => RuntimeType::Iter,
            StdType::Iterated(kind) => return self.iterated_type(*kind, arguments),
            StdType::Iterator
            | StdType::MapIntoKeys
            | StdType::MapIntoValues
            | StdType::Option
            | StdType::Result
            | StdType::ControlFlow
            | StdType::String
            | StdType::Vec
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
            | StdType::IpAddr
            | StdType::Ipv4Addr
            | StdType::Ipv6Addr
            | StdType::SocketAddr
            | StdType::SocketAddrV4
            | StdType::SocketAddrV6
            | StdType::AddrParseError
            | StdType::TryReserveError
            | StdType::Stdout
            | StdType::StdoutLock
            | StdType::Stdin
            | StdType::StdinLock
            | StdType::Stderr
            | StdType::StderrLock
            | StdType::Instant
            | StdType::SystemTime
            | StdType::SystemTimeError
            | StdType::DefaultHasher
            | StdType::RandomState
            | StdType::BuildHasherDefault
            | StdType::Cell
            | StdType::RefCell
            | StdType::OnceCell
            | StdType::OnceLock
            | StdType::LazyCell
            | StdType::LazyLock
            | StdType::Ref
            | StdType::RefMut
            | StdType::MaybeUninit
            | StdType::ManuallyDrop
            | StdType::UnsafeCell
            | StdType::Assume
            | StdType::ExitCode
            | StdType::FmtArguments
            | StdType::FmtArgument
            | StdType::ParseIntError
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
            | StdType::Discriminant
            | StdType::NonZero
            | StdType::Alignment
            | StdType::AssertKind
            | StdType::CharToLowercase
            | StdType::CharToUppercase
            | StdType::RangeFull
            | StdType::PhantomData
            | StdType::Future
            | StdType::Context
            | StdType::ContextBuilder
            | StdType::Waker
            | StdType::LocalWaker
            | StdType::RawWaker
            | StdType::RawWakerVTable
            | StdType::RangeView
            | StdType::Poll
            | StdType::Bound
            | StdType::Cow
            | StdType::Pin
            | StdType::FmtError
            | StdType::Formatter
            | StdType::Layout
            | StdType::LayoutError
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
            | StdType::LinkedList
            | StdType::BinaryHeap
            | StdType::Reverse
            | StdType::AssertUnwindSafe
            | StdType::HashEntry(_)
            | StdType::BTreeEntry(_)
            | StdType::RangeTo
            | StdType::RangeToInclusive
            | StdType::PeekMut
            | StdType::Wrapping
            | StdType::Saturating
            | StdType::JoinHandle
            | StdType::ScopedJoinHandle
            | StdType::ThreadScope
            | StdType::ThreadBuilder
            | StdType::Thread
            | StdType::ThreadId
            | StdType::LocalKey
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
            | StdType::Atomic
            | StdType::AtomicOrdering
            | StdType::Ipv6MulticastScope
            | StdType::Path(_)
            | StdType::CStr(_)
            | StdType::Env(_)
            | StdType::Fs(_)
            | StdType::Process(_)
            | StdType::ProcMacro(_)
            | StdType::Once
            | StdType::OnceState
            | StdType::IoError
            | StdType::IoErrorKind
            | StdType::Cursor
            | StdType::SeekFrom
            | StdType::IoEmpty
            | StdType::IoRepeat
            | StdType::IoSink
            | StdType::IoTake
            | StdType::BufReader
            | StdType::BufWriter
            | StdType::LineWriter
            | StdType::IntoInnerError
            | StdType::WriterPanicked
            | StdType::IoSlice
            | StdType::IoSliceMut
            | StdType::BorrowedBuf
            | StdType::BorrowedCursor
            | StdType::IoChain
            | StdType::AccessError
            | StdType::PanicHookInfo
            | StdType::PanicLocation => RuntimeType::Iter,
            StdType::Peekable => RuntimeType::Peekable,
        };
        self.runtime_type_with_arguments(class, vec![item])
    }
}
