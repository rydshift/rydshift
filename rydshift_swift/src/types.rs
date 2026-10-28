//! Rust's types as Swift writes them.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParam, GenericParamId};
use rydshift_ir::host::HostType;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::{EntryVariant, StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{FloatType, IntType, Type};

use crate::SwiftCodegen;
use crate::runtime::{Runtime, panic_type};
use crate::swift::Type as SwiftType;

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
    let each = |types: &[Type]| -> Vec<Type> {
        types
            .iter()
            .map(|part| substituted(part, params, arguments))
            .collect()
    };
    match ty {
        Type::Parameter(id) => params
            .iter()
            .position(|param| param.id == *id)
            .and_then(|position| arguments.get(position))
            .cloned()
            .unwrap_or_else(|| ty.clone()),
        Type::Reference { mutable, pointee } => Type::Reference {
            mutable: *mutable,
            pointee: Box::new(substituted(pointee, params, arguments)),
        },
        Type::Tuple(parts) => Type::Tuple(each(parts)),
        Type::Array { element, length } => Type::Array {
            element: Box::new(substituted(element, params, arguments)),
            length: length.clone(),
        },
        Type::Slice(element) => Type::Slice(Box::new(substituted(element, params, arguments))),
        Type::Adt(symbol, parts) => Type::Adt(*symbol, each(parts)),
        Type::Std(std_type, parts) => Type::Std(*std_type, each(parts)),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Projection { .. }
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_) => ty.clone(),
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
                | StdType::BinaryHeap,
            _
        )
    ) || yielded(ty).is_some()
}

/// Whether a range of `ty` is the runtime's, which steps through its values: an integer or a
/// `char`, which the runtime's `RustStep` is.
fn stepped(ty: &Type) -> bool {
    matches!(ty, Type::Int(_) | Type::Char)
}

/// What `ty` yields, where it is an iterator of the standard library's: an adapter, a source, a
/// slice's or a string's, or a range of integers, which is its own.
pub(crate) fn yielded(ty: &Type) -> Option<Type> {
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
        StdType::Range | StdType::RangeInclusive => first.filter(|bound| stepped(bound)).cloned(),
        // A map's iterators borrow or give up its keys and values, which a borrow of is the
        // value it borrows.
        StdType::HashMapIter | StdType::HashMapIntoIter | StdType::BTreeMapRange => {
            Some(Type::Tuple(arguments.iter().take(2).cloned().collect()))
        }
        StdType::MapKeys => first.cloned(),
        StdType::MapValues => arguments.get(1).cloned(),
        StdType::Option
        | StdType::Result
        | StdType::String
        | StdType::Vec
        | StdType::OptionIter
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
        | StdType::HashEntry(_)
        | StdType::BTreeEntry(_)
        | StdType::RangeTo
        | StdType::RangeToInclusive
        | StdType::TypeId
        | StdType::Discriminant => None,
    }
}

impl SwiftCodegen<'_> {
    /// Whether `ty` is `Copy`, as far as the standard library tells what its iterators may
    /// read by position: a primitive, a shared reference, and a tuple, an array or an option
    /// of such, or a type of the crate's with an impl of `Copy`.
    pub(crate) fn is_copy(&self, ty: &Type) -> bool {
        match ty {
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { mutable: false, .. } => true,
            Type::Tuple(parts) => parts.iter().all(|part| self.is_copy(part)),
            Type::Array { element, .. } => self.is_copy(element),
            Type::Std(StdType::Option, parts) => parts.iter().all(|part| self.is_copy(part)),
            Type::Adt(symbol, _) => self
                .context
                .index
                .implements(*symbol, TraitId::Std(StdTrait::Copy)),
            Type::Str
            | Type::Reference { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => false,
        }
    }

    /// The Swift type of `ty`, or `None` once what it cannot write is reported at `span`.
    pub(crate) fn swift_type(&self, ty: &Type, span: Option<SpanId>) -> Option<SwiftType> {
        Some(match ty {
            Type::Unit => SwiftType::unit(),
            Type::Never => SwiftType::named("Swift", &["Never"]),
            Type::Bool => SwiftType::named("Swift", &["Bool"]),
            Type::Char => SwiftType::named("Swift", &["Unicode", "Scalar"]),
            Type::Str => Runtime::Str.ty(Vec::new()),
            Type::Int(int) => integer(*int),
            Type::Float(float_type) => float(*float_type),
            // A shared reference is the value it refers to: Rust keeps that from changing while
            // it is borrowed.
            Type::Reference {
                mutable: false,
                pointee,
            } => self.swift_type(pointee, span)?,
            Type::Tuple(parts) => match parts.as_slice() {
                [] => SwiftType::unit(),
                [part] => Runtime::Tuple1.ty(vec![self.swift_type(part, span)?]),
                parts => SwiftType::Tuple(
                    parts
                        .iter()
                        .map(|part| self.swift_type(part, span))
                        .collect::<Option<_>>()?,
                ),
            },
            Type::Reference {
                mutable: true,
                pointee,
            } if matches!(**pointee, Type::Slice(_)) => {
                return self.unsupported(span, "a mutable slice");
            }
            Type::Reference {
                mutable: true,
                pointee,
            } if changed_in_place(pointee) => self.swift_type(pointee, span)?,
            Type::Reference {
                mutable: true,
                pointee,
            } => Runtime::MutRef.ty(vec![self.swift_type(pointee, span)?]),
            Type::Adt(_, arguments) => {
                let Some(path) = self.context.index.type_path(self.context.krate, ty) else {
                    self.error_at(
                        span,
                        "rydshift: a type of the crate's the Swift back end cannot name",
                    );
                    return None;
                };
                SwiftType::Named {
                    path,
                    arguments: arguments
                        .iter()
                        .map(|argument| self.swift_type(argument, span))
                        .collect::<Option<_>>()?,
                }
            }
            Type::Parameter(id) => {
                // A parameter bound by a trait a closure meets is the function type it spells.
                let erased = self
                    .erased
                    .borrow()
                    .iter()
                    .find(|erased| erased.param == *id)
                    .cloned();
                match erased {
                    Some(erased) => self.function_type(&erased.params, &erased.output, span)?,
                    None => SwiftType::Named {
                        path: vec![parameter(id)],
                        arguments: Vec::new(),
                    },
                }
            }
            Type::Std(StdType::Option, arguments) => SwiftType::Named {
                path: vec!["Swift".to_owned(), "Optional".to_owned()],
                arguments: self.swift_types(arguments, span)?,
            },
            Type::Std(StdType::Result, arguments) => {
                Runtime::RustResult.ty(self.swift_types(arguments, span)?)
            }
            Type::Std(StdType::Formatter, _) => Runtime::Formatter.ty(Vec::new()),
            Type::Std(StdType::String, _) => Runtime::RustString.ty(Vec::new()),
            Type::Std(StdType::Vec, arguments) => Runtime::Vec.ty(arguments
                .iter()
                .take(1)
                .map(|argument| self.swift_type(argument, span))
                .collect::<Option<_>>()?),
            // A box of a function is the runtime's `Owning`, an object as a box is: Swift does not
            // compile a closure that throws `Panic` held in a value of a generic class.
            Type::Std(StdType::Box, arguments)
                if let Some(Type::Function { params, output, .. }) = arguments.first() =>
            {
                let mut parts = self.swift_types(params, span)?;
                parts.push(self.swift_type(output, span)?);
                Runtime::Owning.ty(parts)
            }
            // A box's second parameter is its allocator, which only an unstable feature names.
            Type::Std(StdType::Box, arguments) => Runtime::Box.ty(arguments
                .iter()
                .take(1)
                .map(|argument| self.swift_type(argument, span))
                .collect::<Option<_>>()?),
            Type::Std(StdType::FmtError, _) => Runtime::FmtError.ty(Vec::new()),
            Type::Std(StdType::TryFromIntError, _) => Runtime::TryFromIntError.ty(Vec::new()),
            Type::Std(StdType::ParseIntError, _) => Runtime::ParseIntError.ty(Vec::new()),
            Type::Std(StdType::ParseFloatError, _) => Runtime::ParseFloatError.ty(Vec::new()),
            Type::Std(StdType::ParseBoolError, _) => Runtime::ParseBoolError.ty(Vec::new()),
            Type::Std(StdType::ParseCharError, _) => Runtime::ParseCharError.ty(Vec::new()),
            Type::Std(StdType::CharTryFromError, _) => Runtime::CharTryFromError.ty(Vec::new()),
            Type::Std(StdType::Ordering, _) => Runtime::Ordering.ty(Vec::new()),
            Type::Std(StdType::DefaultHasher, _) => Runtime::DefaultHasher.ty(Vec::new()),
            Type::Std(StdType::RandomState, _) => Runtime::RandomState.ty(Vec::new()),
            Type::Std(StdType::BuildHasherDefault, arguments) => {
                Runtime::BuildHasherDefault.ty(self.swift_types(arguments, span)?)
            }
            Type::Std(StdType::HashMap, arguments) => {
                Runtime::HashMap.ty(self.swift_types(arguments, span)?)
            }
            Type::Std(StdType::HashSet, arguments) => {
                Runtime::HashSet.ty(self.swift_types(arguments, span)?)
            }
            Type::Std(StdType::VecDeque, arguments) => {
                Runtime::VecDeque.ty(self.swift_types(arguments, span)?)
            }
            Type::Std(StdType::BTreeMap, arguments) => {
                Runtime::BTreeMap.ty(self.swift_types(arguments, span)?)
            }
            Type::Std(StdType::BTreeSet, arguments) => {
                Runtime::BTreeSet.ty(self.swift_types(arguments, span)?)
            }
            Type::Std(StdType::BinaryHeap, arguments) => {
                Runtime::BinaryHeap.ty(self.swift_types(arguments, span)?)
            }
            Type::Std(StdType::BTreeEntry(EntryVariant::Entry), arguments) => {
                Runtime::BTreeEntry.ty(self.swift_types(arguments, span)?)
            }
            Type::Std(StdType::HashEntry(EntryVariant::Entry), arguments) => {
                Runtime::HashEntry.ty(self.swift_types(arguments, span)?)
            }
            Type::TraitObject(object)
                if object.trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Debug)) =>
            {
                Runtime::DynDebug.ty(Vec::new())
            }
            Type::Array { element, .. } => SwiftType::Named {
                path: vec!["Swift".to_owned(), "Array".to_owned()],
                arguments: vec![self.swift_type(element, span)?],
            },
            Type::Std(StdType::FmtArguments, _) => Runtime::Arguments.ty(Vec::new()),
            Type::Std(StdType::Range, arguments)
                if let [bound] = arguments.as_slice()
                    && stepped(bound) =>
            {
                Runtime::RustRange.ty(vec![self.swift_type(bound, span)?])
            }
            Type::Std(StdType::RangeInclusive, arguments)
                if let [bound] = arguments.as_slice()
                    && stepped(bound) =>
            {
                Runtime::RustRangeInclusive.ty(vec![self.swift_type(bound, span)?])
            }
            // `ToUppercase` and `ToLowercase` are Rust's `array::IntoIter` of the `char`s.
            Type::Std(StdType::CharToLowercase | StdType::CharToUppercase, _) => {
                Runtime::Elements.ty(vec![self.swift_type(&Type::Char, span)?])
            }
            Type::Std(StdType::Peekable, arguments) => {
                let Some(item) = arguments.first() else {
                    self.error_at(span, "rydshift: a `Peekable` without the type of its items");
                    return None;
                };
                Runtime::Peekable.ty(vec![self.swift_type(item, span)?])
            }
            Type::Std(..) if let Some(item) = yielded(ty) => {
                Runtime::Iter.ty(vec![self.swift_type(&item, span)?])
            }
            Type::Std(StdType::FmtArgument, _) => Runtime::Argument.ty(Vec::new()),
            Type::Projection { .. } => {
                return self.unsupported(span, "an associated type");
            }
            // A shared borrow of a slice is a view of what it borrows.
            Type::Slice(element) => SwiftType::Named {
                path: vec!["Swift".to_owned(), "ArraySlice".to_owned()],
                arguments: vec![self.swift_type(element, span)?],
            },
            Type::Function {
                params,
                output,
                captures,
                ..
            } if self.owns(captures) => {
                let mut parts = self.swift_types(params, span)?;
                parts.push(self.swift_type(output, span)?);
                Runtime::Owning.ty(parts)
            }
            Type::Function { params, output, .. } => self.function_type(params, output, span)?,
            Type::TraitObject(_) => return self.unsupported(span, "a trait object"),
            Type::Std(std_type, _) => {
                return self.unsupported(span, &format!("the standard library's `{std_type:?}`"));
            }
            Type::Host(host) => match &**host {
                HostType::Swift(host) => self.swift_host_type(host, span)?,
                HostType::Web(_) => {
                    self.unreached(span, host.platform());
                    return None;
                }
            },
        })
    }

    /// The Swift types of `types`, in their order.
    fn swift_types(&self, types: &[Type], span: Option<SpanId>) -> Option<Vec<SwiftType>> {
        types.iter().map(|ty| self.swift_type(ty, span)).collect()
    }

    /// The Swift type of a function of `params` giving `output`, which may panic.
    pub(crate) fn function_type(
        &self,
        params: &[Type],
        output: &Type,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        let mut swift_params = Vec::new();
        for param in params {
            swift_params.push(self.swift_type(param, span)?);
        }
        Some(SwiftType::Function {
            params: swift_params,
            throws: Some(Box::new(panic_type())),
            output: Box::new(self.swift_type(output, span)?),
        })
    }
}
