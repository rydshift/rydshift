//! The records of `Clone` of what the runtime holds as functions and iterators of its own: a
//! function of the runtime's for each type, handed the records its `Clone` impl's bounds select.

use oxc_ast::ast::{Expression as JsExpression, TSType};
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::iterator_type::{ClonePart, Owner, StdIterator};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Cloning, Type};

use super::super::super::TsCodegen;
use super::super::super::runtime::clones::CloneFunction;
use super::super::super::runtime::trait_records::TraitMethod;
use crate::decisions::IntegerHolding;

/// How the runtime clones a type: the function, its type arguments, and what each bound of the
/// type's `Clone` impl clones.
struct RuntimeClone<'a> {
    function: CloneFunction,
    type_arguments: Vec<TSType<'a>>,
    parts: &'static [ClonePart],
}

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `bound`, a proof of `Clone`, where its type is a closure, a function or a
    /// standard iterator. None for any other type.
    pub(super) fn runtime_clone_record(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<Option<JsExpression<'a>>> {
        let js = &self.js;
        let clone = self.runtime_clone(&bound.trait_ref.self_ty)?;
        let parts: Vec<&Proof> = bound
            .nested
            .iter()
            .filter(|part| part.trait_ref.trait_id == TraitId::Std(StdTrait::Clone))
            .collect();
        if parts.len() != clone.parts.len() {
            return Some(Some(self.rejected(
                span,
                "rydshift: a standard iterator's clone is not handed what the runtime clones it with",
            )));
        }
        let mut records = Vec::new();
        for (part, role) in parts.into_iter().zip(clone.parts) {
            let record = match role {
                ClonePart::Iterator => self.iterator_clone_record(part, span),
                ClonePart::Callable | ClonePart::Value => self.trait_record(part, span),
                ClonePart::Unheld => continue,
            };
            let Some(record) = record else {
                return Some(None);
            };
            records.push(record);
        }
        let function = self.runtime_member(clone.function.namespace(), clone.function.as_str());
        Some(Some(if clone.function.is_made() {
            js.call_typed(function, clone.type_arguments, records)
        } else {
            function
        }))
    }

    /// The record of `bound`, a proof of `Clone` of an iterator a standard adapter holds. The
    /// runtime steps an iterator of the program's through its own `next`, in an iterator that
    /// holds it, which is what is cloned.
    pub(crate) fn iterator_clone_record(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let record = self.trait_record(bound, span)?;
        Some(
            if matches!(
                bound.trait_ref.self_ty,
                Type::Adt(..) | Type::Parameter(_) | Type::Projection { .. }
            ) {
                self.js.call(
                    self.runtime_member(
                        CloneFunction::Record.namespace(),
                        CloneFunction::Record.as_str(),
                    ),
                    [record],
                )
            } else {
                record
            },
        )
    }

    /// A copy of `value`, of a `Copy` type `ty` the runtime clones: a closure whose copy makes it
    /// again, whose clone of what it holds copies each, or a standard type whose clone is its copy.
    pub(crate) fn runtime_copy(
        &self,
        value: JsExpression<'a>,
        ty: &Type,
    ) -> Option<JsExpression<'a>> {
        let clone = self.runtime_clone(ty)?;
        let function = self.runtime_member(clone.function.namespace(), clone.function.as_str());
        let record = if clone.function.is_made() {
            self.js
                .call_typed(function, clone.type_arguments, Vec::new())
        } else {
            function
        };
        Some(
            self.js
                .call(self.js.member(record, TraitMethod::Clone.as_str()), [value]),
        )
    }

    /// How the runtime clones a value of type `ty`, where it is a closure, a function or a
    /// standard iterator.
    fn runtime_clone(&self, ty: &Type) -> Option<RuntimeClone<'a>> {
        let item = || self.iterated(ty).unwrap_or_else(|| self.js.ty_never());
        let plain = |function: CloneFunction, type_arguments: Vec<TSType<'a>>| RuntimeClone {
            function,
            type_arguments,
            parts: &[],
        };
        Some(match ty {
            // `Closure.cloneRemade<F>` is the record of a `Remade<F>`: it is named by the function.
            Type::Function {
                params,
                output,
                captures,
                cloning,
                caller,
            } => plain(
                match cloning {
                    Cloning::Remakes => CloneFunction::Remade,
                    Cloning::Shares => CloneFunction::Shared,
                },
                vec![self.compile_type(&Type::Function {
                    params: params.clone(),
                    output: output.clone(),
                    captures: captures.clone(),
                    cloning: Cloning::Shares,
                    caller: *caller,
                })],
            ),
            Type::Std(std_type, arguments) => match std_type {
                StdType::SliceIter
                | StdType::OptionIter
                | StdType::Windows
                | StdType::Chunks
                | StdType::Bytes
                | StdType::HashMapIter
                | StdType::MapKeys
                | StdType::MapValues => plain(CloneFunction::Array, vec![item()]),
                StdType::CharIndices if self.program.integers == IntegerHolding::Exact => plain(
                    CloneFunction::CrossedText,
                    vec![
                        self.js
                            .ty_tuple(vec![self.js.ty_number(), self.js.ty_string()]),
                        item(),
                    ],
                ),
                StdType::Chars | StdType::CharIndices => plain(CloneFunction::Text, vec![item()]),
                // A search of text clones its searcher, by the runtime's class it is.
                StdType::StrSplit | StdType::SplitWhitespace | StdType::Lines => {
                    plain(CloneFunction::StrPieces, Vec::new())
                }
                StdType::BTreeMapRange => plain(CloneFunction::Uncounted, vec![item()]),
                StdType::CharToLowercase => plain(CloneFunction::Lowercase, Vec::new()),
                StdType::CharToUppercase => plain(CloneFunction::Uppercase, Vec::new()),
                StdType::Peekable => RuntimeClone {
                    function: CloneFunction::Peekable,
                    type_arguments: vec![item()],
                    parts: &[ClonePart::Iterator, ClonePart::Value],
                },
                StdType::Iterated(kind) => self.iterated_clone(*kind, arguments),
                // None of these is cloned by the runtime as an iterator: what is `Clone` among
                // them has a record of its own, and the rest are not `Clone`.
                StdType::Iterator
                | StdType::SliceIterMut
                | StdType::VecSplice
                | StdType::HashMapIntoIter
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
                | StdType::PanicLocation => return None,
            },
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Host(_) => return None,
        })
    }

    /// How the runtime clones the standard iterator `kind`, from its type's `arguments`.
    fn iterated_clone(&self, kind: StdIterator, arguments: &[Type]) -> RuntimeClone<'a> {
        let (_, class_arguments) = self.iterated_class(kind, arguments);
        let item = || {
            arguments
                .first()
                .map_or_else(|| self.js.ty_never(), |item| self.compile_type(item))
        };
        let (function, type_arguments) = match kind {
            StdIterator::Map => (CloneFunction::Map, class_arguments),
            StdIterator::Filter => (CloneFunction::Filter, class_arguments),
            StdIterator::FilterMap => (CloneFunction::FilterMap, class_arguments),
            StdIterator::Enumerate if self.program.integers == IntegerHolding::Exact => {
                let source = match arguments.first() {
                    Some(Type::Tuple(parts)) => parts
                        .get(1)
                        .map_or_else(|| self.js.ty_never(), |part| self.compile_type(part)),
                    Some(_) | None => self.js.ty_never(),
                };
                (CloneFunction::CrossedEnumerate, vec![source, item()])
            }
            StdIterator::Enumerate => (CloneFunction::Enumerate, class_arguments),
            StdIterator::Zip => (CloneFunction::Zip, class_arguments),
            StdIterator::Chain => (CloneFunction::Chain, class_arguments),
            StdIterator::Take => (CloneFunction::Take, class_arguments),
            StdIterator::Skip => (CloneFunction::Skip, class_arguments),
            StdIterator::TakeWhile => (CloneFunction::TakeWhile, class_arguments),
            StdIterator::SkipWhile => (CloneFunction::SkipWhile, class_arguments),
            StdIterator::MapWhile => (CloneFunction::MapWhile, class_arguments),
            StdIterator::StepBy => (CloneFunction::StepBy, class_arguments),
            StdIterator::Rev => (CloneFunction::Rev, class_arguments),
            StdIterator::FlatMap => (CloneFunction::FlatMap, class_arguments),
            StdIterator::Flatten => (CloneFunction::Flatten, class_arguments),
            StdIterator::Scan => (CloneFunction::Scan, class_arguments),
            StdIterator::Inspect => (CloneFunction::Inspect, class_arguments),
            StdIterator::Fuse => (CloneFunction::Fuse, class_arguments),
            StdIterator::Cycle => (CloneFunction::Cycle, class_arguments),
            StdIterator::Successors => (CloneFunction::Successors, class_arguments),
            StdIterator::FromFn => (CloneFunction::FromFn, class_arguments),
            StdIterator::Repeat => (CloneFunction::Repeat, class_arguments),
            StdIterator::RepeatN => (CloneFunction::RepeatN, class_arguments),
            StdIterator::Cloned | StdIterator::Copied => (CloneFunction::Copied, vec![item()]),
            StdIterator::Once | StdIterator::Owning(Owner::Option | Owner::Result) => {
                (CloneFunction::OptionArray, vec![item()])
            }
            StdIterator::Owning(Owner::Vec | Owner::BinaryHeap) => {
                (CloneFunction::VecArray, vec![item()])
            }
            StdIterator::Owning(Owner::Array) => (CloneFunction::RustArray, vec![item()]),
            StdIterator::Owning(Owner::VecDeque) => (CloneFunction::VecDequeArray, vec![item()]),
            // A list's `IntoIter` is an array iterator of what it has left.
            StdIterator::Owning(Owner::LinkedList) => (CloneFunction::Array, vec![item()]),
            StdIterator::Empty | StdIterator::Borrowing(_) | StdIterator::HashDrain => {
                (CloneFunction::Array, vec![item()])
            }
            // A search of text clones its searcher, by the runtime's class it is; match indices
            // whose offsets cross out of the runtime are a mapping of its own.
            StdIterator::StrPieces
                if arguments
                    .first()
                    .and_then(|item| self.crossed_item_types(item))
                    .is_some() =>
            {
                (CloneFunction::CrossedMatchIndices, vec![item()])
            }
            StdIterator::StrPieces if matches!(arguments.first(), Some(Type::Tuple(_))) => {
                match self.program.integers {
                    IntegerHolding::Bigint => (CloneFunction::StrMatchIndicesWide, Vec::new()),
                    IntegerHolding::Exact | IntegerHolding::Number => {
                        (CloneFunction::StrMatchIndices, Vec::new())
                    }
                }
            }
            StdIterator::StrPieces => (CloneFunction::StrPieces, Vec::new()),
            StdIterator::BTreeSetRange => (CloneFunction::Uncounted, vec![item()]),
            StdIterator::HashSetDifference | StdIterator::HashSetIntersection => {
                (CloneFunction::HashSetDifference, vec![item()])
            }
            StdIterator::HashSetUnion => (CloneFunction::HashSetUnion, vec![item()]),
            StdIterator::HashSetSymmetricDifference => {
                (CloneFunction::HashSetSymmetricDifference, vec![item()])
            }
            StdIterator::BTreeSetDifference => (CloneFunction::BTreeSetDifference, vec![item()]),
            StdIterator::BTreeSetIntersection => {
                (CloneFunction::BTreeSetIntersection, vec![item()])
            }
            StdIterator::BTreeSetUnion => (CloneFunction::BTreeSetUnion, vec![item()]),
            StdIterator::BTreeSetSymmetricDifference => {
                (CloneFunction::BTreeSetSymmetricDifference, vec![item()])
            }
            StdIterator::StrEscapeDebug
            | StdIterator::StrEscapeDefault
            | StdIterator::StrEscapeUnicode => (CloneFunction::TextEscape, Vec::new()),
            // A `char`'s escape is the array of what it writes.
            StdIterator::CharEscapeDefault
            | StdIterator::CharEscapeUnicode
            | StdIterator::AsciiEscapeDefault => (CloneFunction::Array, vec![item()]),
            StdIterator::EncodeUtf16 => (CloneFunction::EncodeUtf16, Vec::new()),
            StdIterator::DecodeUtf16 => (CloneFunction::DecodeUtf16, Vec::new()),
            StdIterator::EscapeAscii => (CloneFunction::EscapeAscii, Vec::new()),
            StdIterator::Utf8Chunks => (CloneFunction::Utf8Chunks, Vec::new()),
            StdIterator::CStrBytes => (CloneFunction::CStrBytes, Vec::new()),
            StdIterator::OnceWith => (CloneFunction::OnceWith, vec![item()]),
            StdIterator::RepeatWith => (CloneFunction::RepeatWith, vec![item()]),
            StdIterator::SlicePieces => (CloneFunction::SlicePieces, Vec::new()),
            StdIterator::ChunkBy => (CloneFunction::ChunkBy, Vec::new()),
            StdIterator::PathComponents => (CloneFunction::PathComponents, Vec::new()),
            StdIterator::PathIter => (CloneFunction::PathIter, Vec::new()),
            StdIterator::PathAncestors => (CloneFunction::PathAncestors, Vec::new()),
            // Rust gives the mutable pieces and runs, the environment's and a reader's iterators,
            // the drains and what a set gives up by value no `Clone`, so rustc never asks for theirs.
            StdIterator::SlicePiecesMut
            | StdIterator::ChunkByMut
            | StdIterator::Args
            | StdIterator::ArgsOs
            | StdIterator::Vars
            | StdIterator::VarsOs
            | StdIterator::SplitPaths
            | StdIterator::ReadDir
            | StdIterator::CommandArgs
            | StdIterator::CommandEnvs
            | StdIterator::IoBytes
            | StdIterator::IoLines
            | StdIterator::IoSplit
            | StdIterator::Owning(Owner::BTreeSet | Owner::HashSet)
            | StdIterator::Draining(_) => (CloneFunction::SlicePieces, Vec::new()),
        };
        RuntimeClone {
            function,
            type_arguments,
            parts: kind.clone_parts(),
        }
    }
}
