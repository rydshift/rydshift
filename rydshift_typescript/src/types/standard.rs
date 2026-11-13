//! Standard-library IR types as TypeScript types.

use oxc_ast::ast::TSType;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::env::EnvType;
use rydshift_ir::std_item::fs::FsType;
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::types::{IntType, Type};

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
            Type::Std(StdType::String | StdType::TypeId | StdType::FpCategory, _) => js.ty_string(),
            // Operating-system text and a path are their bytes, and what owns them the vector of
            // them.
            Type::Std(StdType::Path(path), _) => match path {
                PathType::OsStr
                | PathType::OsString
                | PathType::Path
                | PathType::PathBuf
                | PathType::Display => js.ty_array(js.ty_number()),
                PathType::Component => self.runtime_type(RuntimeType::PathComponent),
                PathType::Prefix => self.runtime_type(RuntimeType::PathPrefix),
                PathType::PrefixComponent => self.runtime_type(RuntimeType::PathPrefixComponent),
                PathType::StripPrefixError => self.runtime_type(RuntimeType::StripPrefixError),
                PathType::NormalizeError => self.runtime_type(RuntimeType::NormalizeError),
            },
            Type::Std(StdType::Fs(fs), _) => self.runtime_type(match fs {
                FsType::File => RuntimeType::FsFile,
                FsType::OpenOptions => RuntimeType::FsOpenOptions,
                FsType::Metadata => RuntimeType::FsMetadata,
                FsType::FileType => RuntimeType::FsFileType,
                FsType::Permissions => RuntimeType::FsPermissions,
                FsType::DirEntry => RuntimeType::FsDirEntry,
                FsType::DirBuilder => RuntimeType::FsDirBuilder,
                FsType::FileTimes => RuntimeType::FsFileTimes,
                FsType::TryLockError => RuntimeType::FsTryLockError,
            }),
            Type::Std(StdType::Env(env), _) => match env {
                EnvType::VarError => self.runtime_type(RuntimeType::VarError),
                EnvType::JoinPathsError => self.runtime_type(RuntimeType::JoinPathsError),
            },
            // An `Ipv6MulticastScope` is its discriminant.
            Type::Std(StdType::Ipv6MulticastScope, _) => js.ty_number(),
            Type::Std(StdType::Assume, _) => js.ty_tuple(vec![
                js.ty_boolean(),
                js.ty_boolean(),
                js.ty_boolean(),
                js.ty_boolean(),
            ]),
            // A handle of a standard stream, and its lock, hold nothing: the runtime has one
            // of each stream, and one buffer of standard input.
            Type::Std(
                StdType::PhantomData
                | StdType::Stdout
                | StdType::StdoutLock
                | StdType::Stderr
                | StdType::StderrLock
                | StdType::Stdin
                | StdType::StdinLock,
                _,
            ) => js.ty_undefined(),
            Type::Std(StdType::Discriminant, _) => self.runtime_type(RuntimeType::Discriminant),
            Type::Std(StdType::Layout, _) => self.runtime_type(RuntimeType::RustLayout),
            Type::Std(StdType::IoError, _) => self.runtime_type(RuntimeType::IoError),
            Type::Std(StdType::IoErrorKind, _) => self.runtime_type(RuntimeType::ErrorKind),
            Type::Std(StdType::IpAddr, _) => self.runtime_type(RuntimeType::IpAddr),
            Type::Std(StdType::Ipv4Addr, _) => self.runtime_type(RuntimeType::Ipv4Addr),
            Type::Std(StdType::Ipv6Addr, _) => self.runtime_type(RuntimeType::Ipv6Addr),
            Type::Std(StdType::SocketAddr, _) => self.runtime_type(RuntimeType::SocketAddr),
            Type::Std(StdType::SocketAddrV4, _) => self.runtime_type(RuntimeType::SocketAddrV4),
            Type::Std(StdType::SocketAddrV6, _) => self.runtime_type(RuntimeType::SocketAddrV6),
            Type::Std(StdType::TryReserveError, _) => {
                self.runtime_type(RuntimeType::TryReserveError)
            }
            Type::Std(StdType::AddrParseError, _) => self.runtime_type(RuntimeType::AddrParseError),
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
            Type::Std(StdType::Result | StdType::ControlFlow, arguments) => {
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
            // integer, and an `UnsafeCell` what only an island changes in place.
            Type::Std(StdType::Box, arguments)
                if matches!(arguments.first(), Some(Type::Std(StdType::MaybeUninit, _))) =>
            {
                js.ty_unknown()
            }
            Type::Std(
                StdType::Box
                | StdType::MaybeUninit
                | StdType::ManuallyDrop
                | StdType::UnsafeCell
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
            Type::Std(StdType::Cursor, arguments) => {
                self.wrapper_type(RuntimeType::Cursor, arguments)
            }
            Type::Std(StdType::BufReader, arguments) => {
                self.wrapper_type(RuntimeType::BufReader, arguments)
            }
            Type::Std(StdType::BufWriter, arguments) => {
                self.wrapper_type(RuntimeType::BufWriter, arguments)
            }
            Type::Std(StdType::LineWriter, arguments) => {
                self.wrapper_type(RuntimeType::LineWriter, arguments)
            }
            Type::Std(StdType::IntoInnerError, arguments) => {
                self.wrapper_type(RuntimeType::IntoInnerError, arguments)
            }
            Type::Std(StdType::WriterPanicked, _) => self.runtime_type(RuntimeType::WriterPanicked),
            // A buffer of vectored io is the slice of bytes it views.
            Type::Std(standard @ (StdType::IoSlice | StdType::IoSliceMut), _) => {
                self.compile_type(&Type::Reference {
                    mutable: *standard == StdType::IoSliceMut,
                    pointee: Box::new(Type::Slice(Box::new(Type::Int(IntType::U8)))),
                })
            }
            Type::Std(StdType::IoTake, arguments) => {
                self.wrapper_type(RuntimeType::IoTake, arguments)
            }
            Type::Std(StdType::IoChain, arguments) => self.runtime_type_with_arguments(
                RuntimeType::IoChain,
                arguments
                    .iter()
                    .map(|part| self.compile_type(part))
                    .collect(),
            ),
            // Its offsets as the program holds a `u64`.
            Type::Std(StdType::SeekFrom, _) => self.runtime_type_with_arguments(
                RuntimeType::SeekFrom,
                vec![self.compile_type(&Type::Int(IntType::U64))],
            ),
            Type::Std(StdType::IoEmpty, _) => self.runtime_type(RuntimeType::IoEmpty),
            Type::Std(StdType::IoRepeat, _) => self.runtime_type(RuntimeType::IoRepeat),
            Type::Std(StdType::IoSink, _) => self.runtime_type(RuntimeType::IoSink),
            Type::Std(StdType::OnceCell, arguments) => {
                self.wrapper_type(RuntimeType::OnceCell, arguments)
            }
            Type::Std(StdType::OnceLock, arguments) => {
                self.wrapper_type(RuntimeType::OnceLock, arguments)
            }
            // A lazy cell's type names what it makes; its closure is a value it holds.
            Type::Std(StdType::LazyCell, arguments) => {
                self.wrapper_type(RuntimeType::LazyCell, arguments)
            }
            Type::Std(StdType::LazyLock, arguments) => {
                self.wrapper_type(RuntimeType::LazyLock, arguments)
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
            Type::Std(StdType::TryFromSliceError, _) => {
                self.runtime_type(RuntimeType::TryFromSliceError)
            }
            Type::Std(StdType::Duration, _) => self.runtime_type(RuntimeType::Duration),
            Type::Std(StdType::ExitCode, _) => js.ty_number(),
            Type::Std(StdType::ParseFloatError, _) => {
                self.runtime_type(RuntimeType::ParseFloatError)
            }
            Type::Std(StdType::ParseBoolError, _) => self.runtime_type(RuntimeType::ParseBoolError),
            Type::Std(StdType::AccessError, _) => self.runtime_type(RuntimeType::AccessError),
            Type::Std(StdType::ParseCharError, _) => self.runtime_type(RuntimeType::ParseCharError),
            Type::Std(StdType::DecodeUtf16Error, _) => {
                self.runtime_type(RuntimeType::DecodeUtf16Error)
            }
            Type::Std(StdType::Utf8Chunk, _) => self.runtime_type(RuntimeType::Utf8Chunk),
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
            // A hash set's type names what builds its hashers.
            Type::Std(StdType::HashSet, arguments) => {
                let element = arguments
                    .first()
                    .map_or_else(|| js.ty_never(), |ty| self.compile_type(ty));
                let mut parts = vec![element];
                parts.extend(arguments.get(1).map(|state| self.compile_type(state)));
                self.runtime_type_with_arguments(RuntimeType::HashSet, parts)
            }
            Type::Std(StdType::BTreeSet, arguments) => {
                self.wrapper_type(RuntimeType::BTreeSet, arguments)
            }
            Type::Std(StdType::VecDeque, arguments) => {
                self.wrapper_type(RuntimeType::VecDeque, arguments)
            }
            Type::Std(StdType::LinkedList, arguments) => {
                self.wrapper_type(RuntimeType::LinkedList, arguments)
            }
            Type::Std(StdType::BinaryHeap, arguments) => {
                self.wrapper_type(RuntimeType::BinaryHeap, arguments)
            }
            Type::Std(StdType::Reverse, arguments) => {
                self.wrapper_type(RuntimeType::Reverse, arguments)
            }
            Type::Std(StdType::AssertUnwindSafe, arguments) => {
                self.wrapper_type(RuntimeType::AssertUnwindSafe, arguments)
            }
            // A shared pointer of a type parameter may hold a trait object, whose vtable
            // travels beside the pointer.
            Type::Std(StdType::Rc, arguments) => {
                if arguments
                    .first()
                    .is_some_and(|argument| self.parameter_maybe_unsized(argument))
                {
                    self.wrapper_type(RuntimeType::RcValue, arguments)
                } else {
                    self.wrapper_type(RuntimeType::Rc, arguments)
                }
            }
            Type::Std(StdType::LocalKey, arguments) => {
                self.wrapper_type(RuntimeType::LocalKey, arguments)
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
