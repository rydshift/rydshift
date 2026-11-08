//! Runtime records assembled from nested implementation proofs.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{EqCapability, Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_sites::{CollectionsSite, LibrarySite, SlicesSite};
use rydshift_ir::symbol::{SpanId, StdPanicSite};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::ordering::{TraitMethod, TraitRecordMember};
use super::super::runtime::records::RecordParameter;
use crate::js::Param as JsParam;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn nested_std_record(
        &self,
        bound: &Proof,
        member: TraitRecordMember,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let ty = &bound.trait_ref.self_ty;
        let nested = bound.nested.as_slice();
        if member == TraitRecordMember::BuildHasher
            && matches!(
                ty.peel_references(),
                Type::Std(StdType::BuildHasherDefault, _)
            )
        {
            return self.build_hasher_default_record(bound, span);
        }
        // A collection is empty by default whatever it holds; any other record is built from
        // the records of its parts.
        if nested.is_empty()
            && !(member == TraitRecordMember::Default
                && matches!(
                    ty.peel_references(),
                    Type::Std(std_type, _) if nested_std_namespace(*std_type).is_some()
                ))
        {
            return None;
        }
        // `Rc`'s `==` of what is `Eq` compares by identity first: the proof that it is says so.
        let identity = member == TraitRecordMember::PartialEq
            && matches!(ty.peel_references(), Type::Std(StdType::Rc, _))
            && bound.eq == EqCapability::Yes;
        let adaptive = member == TraitRecordMember::PartialEq
            && matches!(ty.peel_references(), Type::Std(StdType::Rc, _))
            && bound.eq == EqCapability::Handed;
        let member = match (identity, adaptive) {
            (true, false) => TraitRecordMember::PartialEqIdentity,
            (false, true) => TraitRecordMember::PartialEqAdaptive,
            (false, false) => member,
            (true, true) => member,
        };
        // A heap's guard is written by its element's `Debug` alone, though its impl bounds `Ord`.
        let guard = matches!(ty.peel_references(), Type::Std(StdType::PeekMut, _));
        // `Cell`'s impls bound `Copy` beside their own trait, as reading it copies: its records
        // are built of the trait's alone, and its `Clone` of the record `Copy` gives.
        let cell = matches!(ty.peel_references(), Type::Std(StdType::Cell, _));
        let atomic = matches!(ty.peel_references(), Type::Std(StdType::Atomic, _));
        let copied = |proof: &&Proof| {
            matches!(
                proof.trait_ref.trait_id,
                TraitId::Std(StdTrait::Copy | StdTrait::Clone)
            )
        };
        let records: Option<Vec<_>> = nested
            .iter()
            .filter(|proof| !(identity && proof.trait_ref.trait_id == TraitId::Std(StdTrait::Eq)))
            .filter(|proof| {
                !guard || matches!(proof.trait_ref.trait_id, TraitId::Std(StdTrait::Fmt(_)))
            })
            .filter(|proof| !cell || member == TraitRecordMember::Clone || !copied(proof))
            .filter(|proof| {
                !atomic || proof.trait_ref.trait_id != TraitId::Std(StdTrait::AtomicPrimitive)
            })
            .take(if cell && member == TraitRecordMember::Clone {
                1
            } else {
                usize::MAX
            })
            .map(|proof| match proof.trait_ref.trait_id {
                TraitId::Std(StdTrait::Fmt(_)) => self.fmt_record_for_bound(proof, span),
                TraitId::Std(
                    StdTrait::Clone
                    | StdTrait::Copy
                    | StdTrait::PartialEq
                    | StdTrait::Eq
                    | StdTrait::PartialOrd
                    | StdTrait::Ord
                    | StdTrait::Hash
                    | StdTrait::Hasher
                    | StdTrait::FmtWrite
                    | StdTrait::IoWrite
                    | StdTrait::BuildHasher
                    | StdTrait::Default
                    | StdTrait::StructuralPartialEq
                    | StdTrait::TrivialClone
                    | StdTrait::Iterator
                    | StdTrait::Freeze
                    | StdTrait::Tuple
                    | StdTrait::FusedIterator
                    | StdTrait::TrustedLen
                    | StdTrait::Sized
                    | StdTrait::MetaSized
                    | StdTrait::Send
                    | StdTrait::UnwindSafe
                    | StdTrait::RefUnwindSafe
                    | StdTrait::Sync
                    | StdTrait::Unpin
                    | StdTrait::ConstParamTy
                    | StdTrait::DerefPure
                    | StdTrait::AtomicPrimitive
                    | StdTrait::Any
                    | StdTrait::Binary(_)
                    | StdTrait::Assign(_)
                    | StdTrait::Unary(_)
                    | StdTrait::Deref
                    | StdTrait::DerefMut
                    | StdTrait::Index
                    | StdTrait::IndexMut
                    | StdTrait::From
                    | StdTrait::FromStr
                    | StdTrait::TryFrom
                    | StdTrait::Into
                    | StdTrait::TryInto
                    | StdTrait::IntoIterator
                    | StdTrait::FromIterator
                    | StdTrait::Drop
                    | StdTrait::Try
                    | StdTrait::FromResidual
                    | StdTrait::Future
                    | StdTrait::Fn
                    | StdTrait::FnMut
                    | StdTrait::FnOnce
                    | StdTrait::Error
                    | StdTrait::Destruct
                    | StdTrait::View(_)
                    | StdTrait::ToString
                    | StdTrait::ToOwned
                    | StdTrait::DoubleEndedIterator
                    | StdTrait::ExactSizeIterator
                    | StdTrait::Sum
                    | StdTrait::Product
                    | StdTrait::Extend
                    | StdTrait::RangeBounds,
                )
                | TraitId::User(_) => self.trait_record(proof, span),
            })
            .collect();
        let records = records?;
        // A clone that panics drops the clones already made, with their glue.
        let cloning = member == TraitRecordMember::Clone;
        let glue = |part: Option<&Type>| part.and_then(|part| self.drop_function(part));
        match ty.peel_references() {
            Type::Tuple(parts) => {
                let mut arguments = vec![self.js.array(records)];
                if cloning && parts.iter().any(|part| self.needs_drop(part)) {
                    arguments.push(
                        self.js.array(
                            parts.iter().map(|part| {
                                glue(Some(part)).unwrap_or_else(|| self.js.undefined())
                            }),
                        ),
                    );
                }
                // The record is of the tuple it is given, which its parts' cannot name.
                Some(self.js.call_typed(
                    self.runtime_member(RuntimeValue::Tuple, member.as_str()),
                    vec![self.compile_type(ty.peel_references())],
                    arguments,
                ))
            }
            Type::Array { element, .. } => self.sequence_record(
                member,
                records,
                cloning.then(|| glue(Some(element))).flatten(),
                cloning.then_some(StdPanicSite::Slices(SlicesSite::ArrayCloneElement)),
            ),
            Type::Slice(element) => self.sequence_record(
                member,
                records,
                cloning.then(|| glue(Some(element))).flatten(),
                cloning.then_some(StdPanicSite::Collections(CollectionsSite::VecCloneElement)),
            ),
            Type::Std(StdType::Vec, arguments) => self.sequence_record(
                member,
                records,
                cloning.then(|| glue(arguments.first())).flatten(),
                cloning.then_some(StdPanicSite::Collections(CollectionsSite::VecCloneElement)),
            ),
            Type::Std(StdType::Box, _) if cloning => {
                let record = records.into_iter().next()?;
                let value = RecordParameter::Value.as_str();
                let called = self.js.call(
                    self.js.member(record, TraitMethod::Clone.as_str()),
                    [
                        self.js.ident(value),
                        self.std_location(StdPanicSite::Library(LibrarySite::BoxCloneValue)),
                    ],
                );
                Some(self.js.object([(
                    TraitMethod::Clone.as_str().to_string(),
                    self.js.arrow_expr(
                        vec![JsParam {
                            name: value.to_string(),
                            ty: Some(self.compile_type(ty)),
                            optional: false,
                        }],
                        called,
                    ),
                )]))
            }
            Type::Std(StdType::Box, _) => records.into_iter().next(),
            // The value it holds, whose impls its derived ones are, but for `Debug`.
            Type::Std(StdType::ManuallyDrop, _) if member != TraitRecordMember::Debug => {
                records.into_iter().next()
            }
            Type::Std(std_type, arguments) => {
                let namespace = nested_std_namespace(*std_type)?;
                // A record that takes none of its parts' cannot infer their types.
                let types = if member == TraitRecordMember::Default {
                    arguments
                        .iter()
                        .map(|argument| self.compile_type(argument))
                        .collect()
                } else {
                    Vec::new()
                };
                // An empty hash map grows by the size of its entries, in groups of the target's.
                let mut records = records;
                records.extend(self.site_layouts(bound.layouts, span));
                if member == TraitRecordMember::Default
                    && *std_type == StdType::Atomic
                    && let Some(Type::Int(integer)) = arguments.first()
                {
                    records
                        .push(self.runtime(RuntimeValue::of_int(*integer, self.program.integers)));
                }
                if member == TraitRecordMember::Default
                    && matches!(std_type, StdType::HashMap | StdType::HashSet)
                {
                    records.push(self.table_group());
                }
                if cloning && matches!(std_type, StdType::HashMap | StdType::BTreeMap) {
                    records.extend(self.entry_glue(arguments.first(), arguments.get(1)));
                } else if cloning
                    && matches!(
                        std_type,
                        StdType::VecDeque
                            | StdType::BinaryHeap
                            | StdType::HashSet
                            | StdType::BTreeSet
                    )
                {
                    records.extend(glue(arguments.first()));
                }
                let member_name = if member == TraitRecordMember::Default
                    && *std_type == StdType::Atomic
                    && arguments
                        .first()
                        .is_some_and(|argument| argument == &Type::Bool)
                {
                    "DefaultBool"
                } else {
                    member.as_str()
                };
                Some(self.js.call_typed(
                    self.runtime_member(namespace, member_name),
                    types,
                    records,
                ))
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
            | Type::Reference { .. }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..) => None,
        }
    }

    /// The record of an array, a slice or a vector, from its element's, with the glue a clone
    /// that panics drops the clones already made with.
    fn sequence_record(
        &self,
        member: TraitRecordMember,
        records: Vec<JsExpression<'a>>,
        element_glue: Option<JsExpression<'a>>,
        clone_site: Option<StdPanicSite>,
    ) -> Option<JsExpression<'a>> {
        let record = records.into_iter().next()?;
        let mut arguments = vec![record];
        if member == TraitRecordMember::PartialEq {
            arguments.push(self.std_location(StdPanicSite::Slices(SlicesSite::SliceNeElement)));
        } else if let Some(site) = clone_site {
            arguments.push(element_glue.unwrap_or_else(|| self.js.undefined()));
            arguments.push(self.std_location(site));
        } else {
            arguments.extend(element_glue);
        }
        Some(self.js.call(
            self.runtime_member(RuntimeValue::Vec, member.as_str()),
            arguments,
        ))
    }
}

fn nested_std_namespace(std_type: StdType) -> Option<RuntimeValue> {
    Some(match std_type {
        StdType::Option => RuntimeValue::Option,
        StdType::Result | StdType::ControlFlow => RuntimeValue::Result,
        StdType::Reverse => RuntimeValue::Reverse,
        StdType::AssertUnwindSafe => RuntimeValue::AssertUnwindSafe,
        StdType::Poll => RuntimeValue::Poll,
        StdType::Bound => RuntimeValue::Bound,
        StdType::Cow => RuntimeValue::Cow,
        StdType::HashMap => RuntimeValue::HashMap,
        StdType::HashSet => RuntimeValue::HashSet,
        StdType::BTreeMap => RuntimeValue::BTreeMap,
        StdType::BTreeSet => RuntimeValue::BTreeSet,
        StdType::VecDeque => RuntimeValue::VecDeque,
        StdType::BinaryHeap => RuntimeValue::BinaryHeap,
        StdType::Range => RuntimeValue::Range,
        StdType::RangeInclusive => RuntimeValue::RangeInclusive,
        StdType::RangeFrom => RuntimeValue::RangeFrom,
        StdType::RangeTo => RuntimeValue::RangeTo,
        StdType::RangeToInclusive => RuntimeValue::RangeToInclusive,
        StdType::Rc => RuntimeValue::Rc,
        StdType::Cell => RuntimeValue::Cell,
        StdType::Atomic => RuntimeValue::Atomic,
        StdType::RefCell => RuntimeValue::RefCell,
        StdType::Ref => RuntimeValue::BorrowRef,
        StdType::RefMut => RuntimeValue::BorrowRefMut,
        StdType::Mutex => RuntimeValue::Mutex,
        StdType::MutexGuard => RuntimeValue::MutexGuard,
        StdType::PeekMut => RuntimeValue::PeekMut,
        StdType::RwLock => RuntimeValue::RwLock,
        StdType::RwLockReadGuard => RuntimeValue::RwLockReadGuard,
        StdType::RwLockWriteGuard => RuntimeValue::RwLockWriteGuard,
        StdType::ManuallyDrop => RuntimeValue::ManuallyDrop,
        StdType::String
        | StdType::Vec
        | StdType::SliceIter
        | StdType::SliceIterMut
        | StdType::OptionIter
        | StdType::Box
        | StdType::Weak
        | StdType::Duration
        | StdType::PoisonError
        | StdType::TryLockError
        | StdType::IpAddr
        | StdType::Ipv4Addr
        | StdType::Ipv6Addr
        | StdType::Stdout
        | StdType::StdoutLock
        | StdType::Stderr
        | StdType::StderrLock
        | StdType::Instant
        | StdType::SystemTime
        | StdType::SystemTimeError
        | StdType::DefaultHasher
        | StdType::RandomState
        | StdType::BuildHasherDefault
        | StdType::MaybeUninit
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
        | StdType::TryFromCharError
        | StdType::ParseFloatError
        | StdType::ParseBoolError
        | StdType::ParseCharError
        | StdType::FpCategory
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
        | StdType::Peekable
        | StdType::Iterator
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
        | StdType::AtomicOrdering
        | StdType::IoError
        | StdType::IoErrorKind
        | StdType::AccessError
        | StdType::PanicHookInfo
        | StdType::PanicLocation => return None,
    })
}
