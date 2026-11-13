//! What a worker's messages are: each a copy of a value, written as its bytes on one side and
//! read back on the other, as the platform's `post` says. A value crosses when every part of it
//! is a value of its own: scalars, text, the standard library's collections, cells and values,
//! and the structs and enums of any translated crate made of them.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, Ty, TyKind, TypingEnv, Unnormalized};
use rustc_span::{Span, sym};
use rydshift_ir::call::Proof;
use rydshift_ir::need::Need;
use rydshift_ir::std_item::fs::FsType;
use rydshift_ir::std_item::iterator_type::{Owner, StdIterator};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::Type;

use crate::resolve::Resolver;
use crate::resolve::paths::std_path;

/// Where a message's type is read: by the item `owner`, in its typing environment. Its type
/// parameters cross by the codecs it is handed of them where `handed` says so.
#[derive(Clone, Copy)]
pub(in crate::resolve) struct MessageCx<'r, 'tcx> {
    pub(in crate::resolve) resolver: &'r Resolver<'tcx>,
    pub(in crate::resolve) typing_env: TypingEnv<'tcx>,
    pub(in crate::resolve) owner: DefId,
    pub(in crate::resolve) handed: Handed,
}

/// Whether a message's type parameters cross by the codecs their item is handed.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::resolve) enum Handed {
    No,
    Codecs,
}

/// A walk of a message's type: the records its decoded collections keep, and the types it is
/// inside of, which a recursive type reaches again.
pub(in crate::resolve) struct Messages<'tcx> {
    pub(in crate::resolve) proofs: Vec<Proof>,
    proved: Vec<(StdTrait, Ty<'tcx>)>,
    within: Vec<DefId>,
}

impl Messages<'_> {
    pub(in crate::resolve) fn new() -> Self {
        Messages {
            proofs: Vec::new(),
            proved: Vec::new(),
            within: Vec::new(),
        }
    }
}

/// A part of a message that does not cross, and why.
#[derive(Clone, Copy)]
pub(in crate::resolve) enum Uncopied<'tcx> {
    /// A place in the memory of the side that sends it, or what shares one: a pointer, a
    /// borrow that may change it, a closure, what holds a lock or a thread, a channel's end, a
    /// value held in this side's island or by the platform. The other side has no copy of it.
    Place(Ty<'tcx>),
    /// A type the type parameters around the spawn choose.
    Chosen(Ty<'tcx>),
    /// A value of the standard library the runtime writes no codec of yet.
    Unwritten(Ty<'tcx>),
}

/// Why `uncopied`, a part of the message `message`, does not cross.
pub(in crate::resolve) fn uncopied_message<'tcx>(
    uncopied: Uncopied<'tcx>,
    message: Ty<'tcx>,
) -> String {
    let (Uncopied::Place(part) | Uncopied::Chosen(part) | Uncopied::Unwritten(part)) = uncopied;
    let whole = if part == message {
        String::new()
    } else {
        format!(", in `{message}`")
    };
    match uncopied {
        Uncopied::Place(_) => format!(
            "rydshift: a worker's messages cross as copies, and `{part}` is a place in the memory of the side that sends it, which the other side has no copy of{whole}"
        ),
        Uncopied::Chosen(_) => format!(
            "rydshift: a worker's messages cross as the bytes of their type, and `{part}` names no type a codec can be written of{whole}"
        ),
        Uncopied::Unwritten(_) => format!(
            "rydshift: a worker's messages cross as copies, and the runtime writes no copy of `{part}` yet{whole}"
        ),
    }
}

/// What of a standard type a message is made of: nothing beyond its own bytes, the values of
/// its type arguments, or what does not cross.
enum Parts {
    Own,
    Held(Held),
    Place,
    Unwritten,
}

/// Which type arguments of a standard type are values it holds.
enum Held {
    All,
    /// The first ones: what a collection allocates with is no part of a copy.
    First(usize),
}

impl<'tcx> MessageCx<'_, 'tcx> {
    fn ty(&self, ty: Ty<'tcx>, span: Span) -> Type {
        self.resolver.resolve_type(ty, span)
    }

    fn try_prove(&self, trait_id: StdTrait, ty: Ty<'tcx>, span: Span) -> Option<Proof> {
        self.resolver.try_prove_in(self.owner, trait_id, ty, span)
    }

    /// The part of `ty` that does not cross, if one, with what a decoded collection of `ty`
    /// keeps gathered into `messages`.
    pub(in crate::resolve) fn uncopied(
        &self,
        ty: Ty<'tcx>,
        messages: &mut Messages<'tcx>,
        span: Span,
    ) -> Option<Uncopied<'tcx>> {
        let tcx = self.resolver.tcx;
        let ty = tcx
            .try_normalize_erasing_regions(self.typing_env, Unnormalized::new_wip(ty))
            .unwrap_or(ty);
        match ty.kind() {
            // A `!` is a value no message holds, so its codec is never asked.
            TyKind::Bool
            | TyKind::Char
            | TyKind::Int(_)
            | TyKind::Uint(_)
            | TyKind::Float(_)
            | TyKind::Str
            | TyKind::Never => None,
            TyKind::Tuple(fields) => fields
                .iter()
                .find_map(|field| self.uncopied(field, messages, span)),
            // What is borrowed crosses as what it borrows, as a box's value does.
            TyKind::Ref(_, pointee, ty::Mutability::Not) => self.uncopied(*pointee, messages, span),
            TyKind::Slice(element) | TyKind::Array(element, _) => {
                self.uncopied(*element, messages, span)
            }
            TyKind::Adt(adt, args) => {
                let path = std_path(tcx, adt.did());
                // A value of threads where the language has none is held in this side's island.
                if Need::of_std_type(&path).is_some_and(|need| !self.resolver.expresses(need)) {
                    return Some(Uncopied::Place(ty));
                }
                match StdType::parse(&path) {
                    Some(standard) => self.standard_uncopied(standard, ty, args, messages, span),
                    None => self.adt_uncopied(adt.did(), ty, args, messages, span),
                }
            }
            TyKind::Foreign(_)
            | TyKind::RawPtr(..)
            | TyKind::Ref(_, _, ty::Mutability::Mut)
            | TyKind::Closure(..)
            | TyKind::CoroutineClosure(..)
            | TyKind::Coroutine(..)
            | TyKind::CoroutineWitness(..) => Some(Uncopied::Place(ty)),
            // A type parameter, and a projection of one, crosses by the codec its item is handed.
            TyKind::Param(_) if self.handed == Handed::Codecs => None,
            TyKind::Alias(_, alias)
                if self.handed == Handed::Codecs
                    && matches!(alias.kind, ty::AliasTyKind::Projection { .. }) =>
            {
                None
            }
            TyKind::Alias(..)
            | TyKind::Param(_)
            | TyKind::Bound(..)
            | TyKind::Placeholder(_)
            | TyKind::Infer(_) => Some(Uncopied::Chosen(ty)),
            // A function crosses as the key its program registered it under, which names the same
            // code on the other side.
            TyKind::FnDef(..) | TyKind::FnPtr(..) => None,
            // An object that may be sent to another thread crosses as the value it was made of,
            // which the place it was made at registers the copy of; any other shares this side's.
            TyKind::Dynamic(predicates, ..) => {
                let send = tcx.get_diagnostic_item(sym::Send);
                if predicates.auto_traits().any(|auto| Some(auto) == send) {
                    None
                } else {
                    Some(Uncopied::Place(ty))
                }
            }
            TyKind::Pat(..) | TyKind::UnsafeBinder(_) | TyKind::Error(_) => {
                Some(Uncopied::Unwritten(ty))
            }
        }
    }

    /// A struct or an enum of a translated crate crosses as its fields, unless its values stay
    /// in an island or it is the platform's.
    fn adt_uncopied(
        &self,
        def_id: DefId,
        ty: Ty<'tcx>,
        args: ty::GenericArgsRef<'tcx>,
        messages: &mut Messages<'tcx>,
        span: Span,
    ) -> Option<Uncopied<'tcx>> {
        let resolver = self.resolver;
        if resolver.stays_in_island(def_id) || matches!(self.ty(ty, span), Type::Host(_)) {
            return Some(Uncopied::Place(ty));
        }
        if !resolver.is_user(def_id) {
            return Some(Uncopied::Unwritten(ty));
        }
        if messages.within.contains(&def_id) {
            return None;
        }
        messages.within.push(def_id);
        let part = resolver.tcx.adt_def(def_id).all_fields().find_map(|field| {
            self.uncopied(
                field.ty(resolver.tcx, args).skip_normalization(),
                messages,
                span,
            )
        });
        let _left = messages.within.pop();
        part
    }

    fn standard_uncopied(
        &self,
        standard: StdType,
        ty: Ty<'tcx>,
        args: ty::GenericArgsRef<'tcx>,
        messages: &mut Messages<'tcx>,
        span: Span,
    ) -> Option<Uncopied<'tcx>> {
        let types: Vec<Ty<'tcx>> = args.types().collect();
        let held = match parts(standard) {
            Parts::Own => return None,
            Parts::Place => return Some(Uncopied::Place(ty)),
            Parts::Unwritten => return Some(Uncopied::Unwritten(ty)),
            Parts::Held(Held::All) => types.as_slice(),
            Parts::Held(Held::First(count)) => types.get(..count).unwrap_or_default(),
        };
        // A key's records, and those of what builds a hash map's hashers.
        if let (StdType::HashMap, [key, _, state]) | (StdType::HashSet, [key, state]) =
            (standard, held)
        {
            self.keep(StdTrait::Hash, *key, messages, span);
            self.keep(StdTrait::PartialEq, *key, messages, span);
            self.keep(StdTrait::BuildHasher, *state, messages, span);
        }
        if let (StdType::BTreeMap, [key, _]) | (StdType::BTreeSet, [key]) = (standard, held) {
            self.keep(StdTrait::Ord, *key, messages, span);
        }
        if let (StdType::BinaryHeap, [element]) = (standard, held) {
            self.keep(StdTrait::PartialOrd, *element, messages, span);
        }
        // A buffered writer is made again writing through its writer's record.
        if let (StdType::BufWriter | StdType::LineWriter, [inner]) = (standard, held) {
            self.keep(StdTrait::IoWrite, *inner, messages, span);
        }
        held.iter()
            .find_map(|part| self.uncopied(*part, messages, span))
    }

    /// Keeps the proof that `ty` implements `trait_id`, once. A collection whose keys have no
    /// such impl was never given one, so it holds none and its record is never asked for.
    fn keep(&self, trait_id: StdTrait, ty: Ty<'tcx>, messages: &mut Messages<'tcx>, span: Span) {
        if messages
            .proved
            .iter()
            .any(|(proved, of)| *proved == trait_id && *of == ty)
        {
            return;
        }
        messages.proved.push((trait_id, ty));
        messages.proofs.extend(self.try_prove(trait_id, ty, span));
    }
}

/// What a value of the standard type `standard` is made of, as a message.
fn parts(standard: StdType) -> Parts {
    match standard {
        // A `PhantomData` holds nothing, whatever it names, and the others their own bytes.
        StdType::String
        // The bytes of operating-system text and of a path, and what a path is made of, and an
        // error of the environment: what is not UTF-8 of a variable, or nothing.
        | StdType::Path(_)
        | StdType::Env(_)
        // What of the file system holds values alone, beside a descriptor and a stream of this
        // side's, and an error that holds an `io::Error`.
        | StdType::Fs(
            FsType::OpenOptions
            | FsType::Metadata
            | FsType::FileType
            | FsType::Permissions
            | FsType::DirEntry
            | FsType::DirBuilder
            | FsType::FileTimes,
        )
        | StdType::FmtError
        | StdType::Duration
        | StdType::Ordering
        | StdType::RangeFull
        | StdType::RandomState
        | StdType::BuildHasherDefault
        | StdType::PhantomData
        | StdType::Instant
        | StdType::SystemTime
        | StdType::SystemTimeError
        | StdType::DefaultHasher
        | StdType::BorrowError
        | StdType::BorrowMutError
        | StdType::AccessError
        | StdType::TryFromCharError
        | StdType::CharTryFromError
        | StdType::TryFromSliceError
        | StdType::ParseBoolError
        | StdType::ParseIntError
        | StdType::TryFromIntError
        | StdType::ParseFloatError
        | StdType::ParseCharError
        | StdType::DecodeUtf16Error
        | StdType::Utf8Chunk
        | StdType::Utf8Error
        | StdType::FromUtf8Error
        | StdType::ExitCode
        | StdType::FpCategory
        | StdType::TypeId
        | StdType::AssertKind
        | StdType::Alignment
        | StdType::IoErrorKind
        | StdType::AtomicOrdering
        | StdType::Ipv6MulticastScope
        | StdType::IpAddr
        | StdType::Ipv4Addr
        | StdType::Ipv6Addr
        | StdType::SocketAddr
        | StdType::SocketAddrV4
        | StdType::SocketAddrV6
        | StdType::AddrParseError
        | StdType::TryReserveError
        | StdType::CharToLowercase
        | StdType::CharToUppercase
        | StdType::Assume
        | StdType::Stdout
        | StdType::Stderr
        | StdType::Stdin
        | StdType::PanicLocation
        | StdType::Layout
        | StdType::Discriminant
        | StdType::SeekFrom
        | StdType::IoEmpty
        | StdType::IoRepeat
        | StdType::IoSink
        // Moved, a lock of threads has no thread waiting on it, and an error of a channel holds
        // no channel.
        | StdType::ThreadBuilder
        | StdType::ThreadId
        | StdType::Condvar
        | StdType::WaitTimeoutResult
        | StdType::Barrier
        | StdType::BarrierWaitResult
        | StdType::RecvError
        | StdType::TryRecvError
        | StdType::RecvTimeoutError
        // A thread-local's key names the same static on the other side, and an error of io's
        // custom error is a trait object that may be sent to another thread.
        | StdType::LocalKey
        | StdType::IoError
        | StdType::WriterPanicked
        | StdType::Fs(FsType::TryLockError) => Parts::Own,
        // What gives up a collection's elements holds those it has left.
        StdType::Iterated(StdIterator::Owning(
            Owner::Vec
            | Owner::Array
            | Owner::Option
            | Owner::Result
            | Owner::VecDeque
            | Owner::BinaryHeap
            | Owner::HashSet,
        )) => Parts::Held(Held::First(1)),
        StdType::Vec
        | StdType::Box
        | StdType::VecDeque
        | StdType::LinkedList
        | StdType::BinaryHeap
        | StdType::BTreeSet => Parts::Held(Held::First(1)),
        StdType::BTreeMap | StdType::HashSet => Parts::Held(Held::First(2)),
        StdType::HashMap => Parts::Held(Held::First(3)),
        StdType::Option
        | StdType::Result
        | StdType::ControlFlow
        | StdType::Pin
        | StdType::Cell
        | StdType::RefCell
        | StdType::UnsafeCell
        | StdType::ManuallyDrop
        | StdType::NonZero
        | StdType::Wrapping
        | StdType::Saturating
        | StdType::Reverse
        | StdType::Range
        | StdType::RangeInclusive
        | StdType::RangeFrom
        | StdType::RangeTo
        | StdType::RangeToInclusive
        | StdType::Bound
        | StdType::Cow
        | StdType::Mutex
        | StdType::RwLock
        | StdType::PoisonError
        | StdType::TryLockError
        | StdType::Poll
        | StdType::Atomic
        | StdType::AssertUnwindSafe
        | StdType::MaybeUninit
        | StdType::SendError
        | StdType::TrySendError
        | StdType::OnceCell
        | StdType::OnceLock
        | StdType::LazyCell
        | StdType::LazyLock
        | StdType::Cursor
        | StdType::IoTake
        | StdType::IoChain
        // A buffered reader or writer holds what it wraps beside its buffer.
        | StdType::BufReader
        | StdType::BufWriter
        | StdType::LineWriter
        | StdType::IntoInnerError => Parts::Held(Held::All),
        // A shared pointer, a borrow of a lock, a cell or a collection, a buffer of vectored io, a
        // thread, a channel's end, what wakes a task, and what holds a formatter or a panic's
        // payload are the place they point at, or share one.
        StdType::Rc
        | StdType::IoSlice
        | StdType::IoSliceMut
        | StdType::Weak
        | StdType::MutexGuard
        | StdType::RwLockReadGuard
        | StdType::RwLockWriteGuard
        | StdType::Ref
        | StdType::RefMut
        | StdType::PeekMut
        | StdType::StdoutLock
        | StdType::StderrLock
        | StdType::StdinLock
        | StdType::JoinHandle
        | StdType::ScopedJoinHandle
        | StdType::ThreadScope
        | StdType::Thread
        | StdType::Sender
        | StdType::SyncSender
        | StdType::Receiver
        | StdType::Context
        | StdType::Waker
        | StdType::FmtArguments
        | StdType::FmtArgument
        | StdType::Formatter
        | StdType::DebugStruct
        | StdType::DebugTuple
        | StdType::DebugList
        | StdType::DebugSet
        | StdType::DebugMap
        | StdType::HashEntry(_)
        | StdType::BTreeEntry(_)
        | StdType::VecSplice
        | StdType::SliceIterMut
        | StdType::PanicHookInfo
        // A file is a descriptor in this side's own table of them.
        | StdType::Fs(FsType::File) => Parts::Place,
        StdType::SliceIter
        | StdType::OptionIter
        | StdType::Chars
        | StdType::Future
        | StdType::RangeView
        | StdType::Windows
        | StdType::Chunks
        | StdType::CharIndices
        | StdType::Bytes
        | StdType::StrSplit
        | StdType::SplitWhitespace
        | StdType::Lines
        | StdType::HashMapIntoIter
        | StdType::HashMapIter
        | StdType::MapValues
        | StdType::MapKeys
        | StdType::MapIntoValues
        | StdType::MapIntoKeys
        | StdType::BTreeMapRange
        | StdType::Peekable
        | StdType::Iterated(_)
        | StdType::Iterator => Parts::Unwritten,
    }
}
