//! Rust's types as Swift writes them.

mod copied;
pub(crate) use copied::holds_remade;
pub(crate) mod iterators;
mod passed;
mod plain;
mod threads;
mod written;

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParam, GenericParamId, GenericParamKind};
use rydshift_ir::host::HostType;
use rydshift_ir::host::swift::SwiftHostType;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, FloatType, IntType, StdAssociatedType, Type};

use crate::SwiftCodegen;
use crate::runtime::{Runtime, owning_of};
use crate::swift::{Argument, Expression as SwiftExpression, Statement, Type as SwiftType};

/// The Swift type of an integer type.
pub(crate) fn integer(ty: IntType) -> SwiftType {
    let name = match ty {
        IntType::I8 => "Int8",
        IntType::I16 => "Int16",
        IntType::I32 => "Int32",
        IntType::I64 => "Int64",
        IntType::I128 => "Int128",
        IntType::Isize => "Int",
        IntType::U8 => "UInt8",
        IntType::U16 => "UInt16",
        IntType::U32 => "UInt32",
        IntType::U64 => "UInt64",
        IntType::U128 => "UInt128",
        IntType::Usize => "UInt",
    };
    SwiftType::named("Swift", &[name])
}

pub(crate) fn float(ty: FloatType) -> SwiftType {
    match ty {
        FloatType::F32 => SwiftType::named("Swift", &["Float"]),
        FloatType::F64 => SwiftType::named("Swift", &["Double"]),
    }
}

/// The Swift name of a type parameter: the one Rust gives it where Swift reads it as a name, and
/// one by its position otherwise. A trait's `Self` is the `Value` of its protocol.
pub(crate) fn parameter(id: &GenericParamId) -> String {
    if id.is_self {
        return "Value".to_owned();
    }
    let mut characters = id.name.chars();
    let identifier = characters
        .next()
        .is_some_and(|first| first.is_alphabetic() || first == '_')
        && characters.all(|character| character.is_alphanumeric() || character == '_');
    if identifier {
        id.name.clone()
    } else {
        format!("T{}", id.index)
    }
}

/// `ty`, a type written with the parameters `params`, at `arguments`.
pub(crate) fn substituted(ty: &Type, params: &[GenericParam], arguments: &[Type]) -> Type {
    // Arguments are of type parameters only: a const parameter is none of Swift's.
    ty.with_parameters(&|parameter| {
        params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .position(|param| param.id == *parameter)
            .and_then(|position| arguments.get(position))
            .cloned()
    })
}

/// Whether `ty` is an `AssertUnwindSafe` of a function or a closure. Swift holds the wrapper as
/// an `Owning` generic at the callable's arguments and result because Swift 6.4 cannot compile
/// the typed-throwing function type itself as a generic argument of the ordinary wrapper.
pub(crate) fn erased_assertion(ty: &Type) -> bool {
    matches!(ty, Type::Std(StdType::AssertUnwindSafe, held)
        if held.first().is_some_and(|held| matches!(held, Type::Function { .. })))
}

/// The integer a `Wrapping` or a `Saturating` holds, as which Swift holds it.
pub(crate) fn wrapped_integer(ty: &Type) -> Option<&Type> {
    if let Type::Std(StdType::Wrapping | StdType::Saturating, held) = ty {
        held.first()
    } else {
        None
    }
}

impl SwiftCodegen<'_> {
    /// The Swift name of `id` in the current declaration.
    pub(crate) fn parameter_name(&self, id: &GenericParamId) -> String {
        self.renamed
            .borrow()
            .iter()
            .find(|(renamed, _)| renamed == id)
            .map(|(_, name)| name.clone())
            .unwrap_or_else(|| parameter(id))
    }

    /// The field of `value`, an `AssertUnwindSafe` of `ty`, read as its Rust held type.
    pub(crate) fn asserted_field(&self, value: SwiftExpression, ty: &Type) -> SwiftExpression {
        if let Type::Std(StdType::AssertUnwindSafe, arguments) = ty.peel_references()
            && let Some(held) = arguments.first()
            && erased_assertion(ty.peel_references())
        {
            if self.is_owning(held) {
                value
            } else {
                value.member("function")
            }
        } else {
            value.member("_0")
        }
    }

    /// The field of `value`, a mutable place of an `AssertUnwindSafe` of `ty`.
    pub(crate) fn asserted_field_place(
        &self,
        value: SwiftExpression,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Type::Std(StdType::AssertUnwindSafe, arguments) = ty.peel_references() else {
            return self.unsupported(Some(span), "a mutable asserted field of another type");
        };
        let Some(held) = arguments.first() else {
            return self.unsupported(Some(span), "a mutable asserted field of nothing");
        };
        if !erased_assertion(ty.peel_references()) {
            return Some(
                Runtime::AssertUnwindSafe
                    .value()
                    .member("lent")
                    .call(vec![value]),
            );
        }
        if self.is_owning(held) {
            return Some(value);
        }
        let held_type = self.swift_type(held, Some(span))?;
        let written = "written".to_owned();
        Some(Runtime::MutRef.value().call_with(vec![
            Argument {
                label: Some("get".to_owned()),
                value: SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: None,
                    output: held_type.clone(),
                    body: vec![Statement::Return(Some(
                        value.clone().member("value").member("function"),
                    ))],
                },
            },
            Argument {
                label: Some("set".to_owned()),
                value: SwiftExpression::Closure {
                    params: vec![(written.clone(), held_type)],
                    throws: None,
                    output: SwiftType::unit(),
                    body: vec![Statement::Assign {
                        target: value.member("value"),
                        value: owning_of(SwiftExpression::Name(written)),
                    }],
                },
            },
        ]))
    }
}

/// Whether a value of `ty` is an object of the runtime's that the program changes in place, so
/// that a mutable reference to one is the object itself.
pub(crate) fn changed_in_place(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Std(
            StdType::Box
                | StdType::Formatter
                | StdType::String
                | StdType::Vec
                | StdType::HashMap
                | StdType::HashSet
                | StdType::VecDeque
                | StdType::BTreeMap
                | StdType::BTreeSet
                | StdType::BinaryHeap
                | StdType::PeekMut
                | StdType::Future
                | StdType::Context
                | StdType::Waker
                | StdType::Rc
                | StdType::Cell
                | StdType::RefCell
                | StdType::Mutex
                | StdType::RwLock
                | StdType::Atomic
                | StdType::DebugStruct
                | StdType::DebugTuple
                | StdType::DebugList
                | StdType::DebugSet
                | StdType::DebugMap,
            _
        )
    ) || yielded(ty).is_some()
        // A pin is what it pins, which an object of the runtime's is in place.
        || matches!(ty, Type::Std(StdType::Pin, pinned) if pinned.first().is_some_and(changed_in_place))
        // What Swift awaits and a `dyn Future` are the runtime's future.
        || runtime_future_output(ty).is_some()
}

/// Whether `ty` is a span or a point of time, a value of the runtime's whose operators are its
/// witnesses' methods.
pub(crate) fn timed(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Std(
            StdType::Duration | StdType::Instant | StdType::SystemTime,
            _
        )
    )
}

/// Whether a range of `ty` is the runtime's, which steps through its values: an integer or a
/// `char`, which the runtime's `RustStep` is.
pub(super) fn stepped(ty: &Type) -> bool {
    matches!(ty, Type::Int(_) | Type::Char)
}

/// What `ty` yields, where it is an iterator of the standard library's: an adapter, a source, a
/// slice's or a string's, or a range of integers, which is its own.
pub(crate) fn yielded(ty: &Type) -> Option<Type> {
    // A `dyn Iterator` is the runtime's iterator of its items.
    if let Type::TraitObject(object) = ty {
        return object.iterator_item().cloned();
    }
    let Type::Std(std_type, arguments) = ty else {
        return None;
    };
    let first = arguments.first();
    match std_type {
        StdType::Iterated(_) | StdType::Iterator | StdType::Peekable => first.cloned(),
        StdType::SliceIter => first.map(|element| Type::Reference {
            mutable: false,
            pointee: Box::new(element.clone()),
        }),
        StdType::SliceIterMut => first.map(|element| Type::Reference {
            mutable: true,
            pointee: Box::new(element.clone()),
        }),
        StdType::Chars | StdType::CharToLowercase | StdType::CharToUppercase => Some(Type::Char),
        StdType::CharIndices => Some(Type::Tuple(vec![Type::Int(IntType::Usize), Type::Char])),
        StdType::Bytes => Some(Type::Int(IntType::U8)),
        StdType::Lines | StdType::StrSplit | StdType::SplitWhitespace => Some(Type::Reference {
            mutable: false,
            pointee: Box::new(Type::Str),
        }),
        StdType::Windows | StdType::Chunks => first.map(|element| Type::Reference {
            mutable: false,
            pointee: Box::new(Type::Slice(Box::new(element.clone()))),
        }),
        StdType::OptionIter => first.map(|payload| Type::Reference {
            mutable: false,
            pointee: Box::new(payload.clone()),
        }),
        StdType::VecSplice => first.cloned(),
        StdType::Range | StdType::RangeInclusive | StdType::RangeFrom => {
            first.filter(|bound| stepped(bound)).cloned()
        }
        // A map's iterators borrow or give up its keys and values, which a borrow of is the
        // value it borrows.
        StdType::HashMapIter | StdType::HashMapIntoIter | StdType::BTreeMapRange => {
            Some(Type::Tuple(arguments.iter().take(2).cloned().collect()))
        }
        StdType::MapKeys | StdType::MapIntoKeys => first.cloned(),
        StdType::MapValues | StdType::MapIntoValues => arguments.get(1).cloned(),
        StdType::Option
        | StdType::Result
        | StdType::ControlFlow
        | StdType::String
        | StdType::Vec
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
        | StdType::Cell
        | StdType::RefCell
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
        | StdType::BorrowError
        | StdType::BorrowMutError
        | StdType::Utf8Error
        | StdType::FromUtf8Error
        | StdType::TryFromIntError
        | StdType::TryFromCharError
        | StdType::CharTryFromError
        | StdType::Duration
        | StdType::ParseFloatError
        | StdType::ParseBoolError
        | StdType::ParseCharError
        | StdType::FpCategory
        | StdType::Ordering
        | StdType::Alignment
        | StdType::AssertKind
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
        | StdType::FmtError
        | StdType::Formatter
        | StdType::Layout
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
        | StdType::PeekMut
        | StdType::Reverse
        | StdType::Wrapping
        | StdType::Saturating
        | StdType::AssertUnwindSafe
        | StdType::HashEntry(_)
        | StdType::BTreeEntry(_)
        | StdType::RangeTo
        | StdType::RangeToInclusive
        | StdType::TypeId
        | StdType::Discriminant
        | StdType::NonZero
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
        | StdType::Atomic
        | StdType::AtomicOrdering
        | StdType::IoErrorKind
        | StdType::IoError
        | StdType::AccessError
        | StdType::PanicHookInfo
        | StdType::PanicLocation => None,
    }
}

/// What a Rust future of `ty` gives, where it is the runtime's future already: an async body's,
/// one of what Swift awaits, or a `dyn Future`, which is the runtime's future of what it gives.
pub(crate) fn runtime_future_output(ty: &Type) -> Option<&Type> {
    match ty {
        Type::Std(StdType::Future, arguments) => arguments.first(),
        Type::Host(host) => match host.as_ref() {
            HostType::Swift(SwiftHostType::Pending { output }) => Some(output),
            HostType::Swift(
                SwiftHostType::Class { .. }
                | SwiftHostType::Existential { .. }
                | SwiftHostType::Structure { .. }
                | SwiftHostType::Error
                | SwiftHostType::Platform
                | SwiftHostType::MainThread
                | SwiftHostType::Available(_)
                | SwiftHostType::Opaque { .. },
            )
            | HostType::Web(_) => None,
        },
        Type::TraitObject(object) if object.trait_id == TraitId::Std(StdTrait::Future) => object
            .associated
            .iter()
            .find(|(associated, _)| *associated == AssociatedTypeId::Std(StdAssociatedType::Output))
            .map(|(_, output)| output),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::Slice(_)
        | Type::Array { .. }
        | Type::Tuple(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::TraitObject(_)
        | Type::Function { .. } => None,
    }
}

/// Whether an object of the runtime's of `ty` takes another's contents in place (`replace`), as
/// an assignment through a `&mut` of it does. A pin is what it pins.
pub(crate) fn replaceable(ty: &Type) -> bool {
    if let Type::Std(StdType::Pin, pinned) = ty {
        return pinned.first().is_some_and(replaceable);
    }
    matches!(
        ty,
        Type::Std(
            StdType::Vec
                | StdType::Formatter
                | StdType::String
                | StdType::Box
                | StdType::HashMap
                | StdType::HashSet
                | StdType::VecDeque
                | StdType::BTreeMap
                | StdType::BTreeSet
                | StdType::BinaryHeap
                | StdType::PeekMut
                | StdType::Future
                | StdType::Context
                | StdType::Waker
                | StdType::Rc
                | StdType::Cell
                | StdType::RefCell
                | StdType::Mutex
                | StdType::RwLock
                | StdType::Atomic
                | StdType::DebugStruct
                | StdType::DebugTuple
                | StdType::DebugList
                | StdType::DebugSet
                | StdType::DebugMap,
            _
        )
    ) || yielded(ty).is_some()
        || runtime_future_output(ty).is_some()
}

/// Whether a mutable reference is the runtime object it refers to. Objects that cannot transfer
/// their complete state use `MutRef`, so assigning through the reference can replace the object;
/// nothing is assigned to a trait object, which is unsized.
pub(crate) fn mutable_reference_is_object(ty: &Type) -> bool {
    changed_in_place(ty) && (replaceable(ty) || matches!(ty, Type::TraitObject(_)))
}
