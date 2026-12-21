//! What a type is made of and what holds it: its parameters, its iterator's item, the values it
//! holds that a back end treats apart.

use crate::generics::GenericParamId;
use crate::std_item::StdType;

use super::{ArrayLength, Captures, ObjectBinding, Type};

impl Type {
    /// Whether the type mentions any type parameter anywhere inside it.
    pub fn mentions_parameters(&self) -> bool {
        self.flags().has_type_param()
    }

    /// The type parameters the type mentions, in the order it mentions them, after `found`.
    pub fn collect_parameters(&self, found: &mut Vec<GenericParamId>) {
        if !self.flags().has_type_param() {
            return;
        }
        match self {
            Type::Parameter(parameter) => {
                if !found.contains(parameter) {
                    found.push(parameter.clone());
                }
            }
            Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => {
                pointee.collect_parameters(found)
            }
            Type::Slice(element) | Type::Array { element, .. } => element.collect_parameters(found),
            Type::Tuple(parts) | Type::Adt(_, parts, _) | Type::Std(_, parts) => {
                for part in parts {
                    part.collect_parameters(found);
                }
            }
            Type::Function {
                params,
                output,
                captures,
                ..
            } => {
                for param in params {
                    param.collect_parameters(found);
                }
                output.collect_parameters(found);
                if let Captures::Owned(owned) = captures {
                    for owned in owned {
                        owned.collect_parameters(found);
                    }
                }
            }
            Type::TraitObject(object) => {
                for argument in object.types() {
                    argument.collect_parameters(found);
                }
                for named in object.associated.iter().flat_map(ObjectBinding::types) {
                    named.collect_parameters(found);
                }
            }
            Type::Projection { trait_ref, .. } => {
                trait_ref.self_ty.collect_parameters(found);
                for argument in trait_ref.types() {
                    argument.collect_parameters(found);
                }
            }
            Type::Host(host) => {
                for argument in host.arguments() {
                    argument.collect_parameters(found);
                }
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_) => {}
        }
    }

    /// Whether `self` is one type whatever generic code it is in: no type parameter or associated
    /// type names part of it, and no closure, each of which is a type of its own.
    pub fn is_one_type(&self) -> bool {
        !self.flags().intersects(
            super::TypeFlags::HAS_TYPE_PARAM
                .union(super::TypeFlags::HAS_PROJECTION)
                .union(super::TypeFlags::HAS_FUNCTION),
        )
    }

    pub fn iterator_item(&self) -> Option<&Type> {
        match self.peel_references() {
            Type::Std(
                StdType::Iterator | StdType::Iterated(_) | StdType::Peekable | StdType::VecSplice,
                arguments,
            ) => arguments.first(),
            // An iterator trait object, behind a box or not, yields what it names.
            Type::Std(StdType::Box, arguments) => arguments.first()?.iterator_item(),
            Type::TraitObject(object) => object.iterator_item(),
            _ => None,
        }
    }

    /// What an iterator or a future of the standard library owns, which is dropped with it:
    /// the types after what it yields and what names it.
    pub fn owned_by_iterator(std_type: StdType, arguments: &[Type]) -> &[Type] {
        // A map's iterators by value own each key and value, which are all their arguments, and
        // a split the pattern it searches by, its one argument.
        if matches!(
            std_type,
            StdType::HashMapIntoIter
                | StdType::MapIntoKeys
                | StdType::MapIntoValues
                | StdType::StrSplit
        ) {
            return arguments;
        }
        arguments
            .get(naming_count(std_type).saturating_add(1)..)
            .unwrap_or_default()
    }

    /// What names a standard iterator of type `std_type`: what it yields, then the types that
    /// follow, which the types it owns are made of. `None` where `std_type` is not an iterator
    /// whose owned types follow what names it.
    pub fn named_by_iterator(std_type: StdType, arguments: &[Type]) -> Option<&[Type]> {
        matches!(
            std_type,
            StdType::Iterator | StdType::Iterated(_) | StdType::Peekable
        )
        .then(|| {
            arguments
                .get(..naming_count(std_type).saturating_add(1))
                .unwrap_or(arguments)
        })
    }
}

/// How many types follow what a standard type yields before what it owns.
fn naming_count(std_type: StdType) -> usize {
    match std_type {
        StdType::Iterated(iterator) => iterator.naming_count(),
        // A peekable iterator names the iterator it peeks into.
        StdType::Peekable => 1,
        StdType::Option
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
        | StdType::OnceCell
        | StdType::OnceLock
        | StdType::LazyCell
        | StdType::LazyLock
        | StdType::Once
        | StdType::OnceState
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
        | StdType::Wrapping
        | StdType::Saturating
        | StdType::Alignment
        | StdType::AssertKind
        | StdType::Chars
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
        | StdType::ControlFlow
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
        | StdType::PeekMut
        | StdType::Reverse
        | StdType::AssertUnwindSafe
        | StdType::HashMapIntoIter
        | StdType::HashMapIter
        | StdType::MapValues
        | StdType::MapKeys
        | StdType::MapIntoKeys
        | StdType::MapIntoValues
        | StdType::BTreeMapRange
        | StdType::HashEntry(_)
        | StdType::BTreeEntry(_)
        | StdType::RangeTo
        | StdType::RangeToInclusive
        | StdType::Iterator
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
        | StdType::TryRecvError
        | StdType::RecvTimeoutError
        | StdType::BorrowError
        | StdType::BorrowMutError
        | StdType::Atomic
        | StdType::AtomicOrdering
        | StdType::Ipv6MulticastScope
        | StdType::IoError
        | StdType::IoErrorKind
        | StdType::Cursor
        | StdType::SeekFrom
        | StdType::IoEmpty
        | StdType::IoRepeat
        | StdType::IoSink
        | StdType::IoTake
        | StdType::IoChain
        | StdType::AccessError
        | StdType::PanicHookInfo
        | StdType::PanicLocation
        | StdType::IpAddr
        | StdType::Ipv4Addr
        | StdType::Ipv6Addr
        | StdType::SocketAddr
        | StdType::SocketAddrV4
        | StdType::SocketAddrV6
        | StdType::AddrParseError
        | StdType::TryReserveError
        | StdType::BufReader
        | StdType::BufWriter
        | StdType::LineWriter
        | StdType::IntoInnerError
        | StdType::WriterPanicked
        | StdType::IoSlice
        | StdType::IoSliceMut
        | StdType::BorrowedBuf
        | StdType::BorrowedCursor
        | StdType::Stdout
        | StdType::StdoutLock
        | StdType::Stderr
        | StdType::StderrLock
        | StdType::Stdin
        | StdType::StdinLock
        | StdType::Path(_)
        | StdType::CStr(_)
        | StdType::Env(_)
        | StdType::Fs(_)
        | StdType::Process(_)
        | StdType::ProcMacro(_) => 0,
    }
}

impl Type {
    /// The length of the first array this type holds, through its references, the parts of a
    /// tuple and a standard type's arguments: the array a slice's `first_chunk` and its kin give.
    pub fn held_array_length(&self) -> Option<&ArrayLength> {
        match self {
            Type::Array { length, .. } => Some(length),
            Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => {
                pointee.held_array_length()
            }
            Type::Std(_, parts) | Type::Tuple(parts) => {
                parts.iter().find_map(Type::held_array_length)
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Host(_) => None,
        }
    }

    /// The type behind any references.
    pub fn peel_references(&self) -> &Type {
        match self {
            Type::Reference { pointee, .. } => pointee.peel_references(),
            other => other,
        }
    }

    /// What its shared references refer to, a mutable one kept.
    pub fn peel_shared_references(&self) -> &Type {
        match self {
            Type::Reference {
                mutable: false,
                pointee,
            } => pointee.peel_shared_references(),
            other => other,
        }
    }

    /// Whether a poll of a future of this type reaches the future it forwards to through
    /// `Pin<P>`'s impl of `Future`, which polls what it pins from a line of the library's. The
    /// impls of `&mut F` and `Box<F>` need `F: Unpin`, which no async body is, so only a pin
    /// polls one: a body that tracks its caller reports that line.
    pub fn polled_through_pin(&self) -> bool {
        match self {
            Type::Std(StdType::Pin, _) => true,
            Type::Reference {
                mutable: true,
                pointee,
            } => pointee.polled_through_pin(),
            Type::Std(StdType::Box, held) => held.first().is_some_and(Type::polled_through_pin),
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
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => false,
        }
    }

    /// What the shared references the type is or holds refer to, after `found`, as far as it
    /// nests: in references, pointers, tuples, arrays, slices and the arguments of the types it
    /// is made of.
    pub fn shared_pointees(&self, found: &mut Vec<Type>) {
        match self {
            Type::Reference {
                mutable: false,
                pointee,
            } => {
                found.push(pointee.as_ref().clone());
                pointee.shared_pointees(found);
            }
            Type::Reference {
                mutable: true,
                pointee,
            }
            | Type::RawPointer { pointee, .. } => pointee.shared_pointees(found),
            Type::Slice(element) | Type::Array { element, .. } => element.shared_pointees(found),
            Type::Tuple(parts) | Type::Adt(_, parts, _) | Type::Std(_, parts) => {
                for part in parts.iter() {
                    part.shared_pointees(found);
                }
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Str
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => {}
        }
    }

    /// Whether a value of the type may hold text: it is or holds a `str`, or a struct or an enum,
    /// whose fields may.
    pub fn may_hold_text(&self) -> bool {
        match self {
            Type::Str | Type::Adt(..) => true,
            Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => {
                pointee.may_hold_text()
            }
            Type::Slice(element) | Type::Array { element, .. } => element.may_hold_text(),
            Type::Tuple(parts) | Type::Std(_, parts) => parts.iter().any(Type::may_hold_text),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => false,
        }
    }

    /// What the mutable references the type is or holds refer to, after `found`, as far as it
    /// nests: in references, pointers, tuples, arrays, slices and the arguments of the types it
    /// is made of.
    pub fn mutable_pointees(&self, found: &mut Vec<Type>) {
        match self {
            Type::Reference {
                mutable: true,
                pointee,
            } => {
                found.push(pointee.as_ref().clone());
                pointee.mutable_pointees(found);
            }
            Type::Reference {
                mutable: false,
                pointee,
            }
            | Type::RawPointer { pointee, .. } => pointee.mutable_pointees(found),
            Type::Slice(element) | Type::Array { element, .. } => element.mutable_pointees(found),
            Type::Tuple(parts) | Type::Adt(_, parts, _) | Type::Std(_, parts) => {
                for part in parts.iter() {
                    part.mutable_pointees(found);
                }
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Str
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => {}
        }
    }
}
