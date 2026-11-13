//! The Swift type each of Rust's types is written as.

use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;
use rydshift_ir::call::TraitId;
use rydshift_ir::host::HostType;
use rydshift_ir::std_item::env::EnvType;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::fs::FsType;
use rydshift_ir::std_item::iterator_type::{Lender, StdIterator};
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::std_item::{EntryVariant, StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::plain::{Holds, plain};
use super::threads::threaded;
use super::{float, integer, parameter, runtime_future_output, stepped, yielded};
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType};

impl SwiftCodegen<'_> {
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
            // A mutable borrow of a slice is a window of the storage it borrows.
            Type::Reference {
                mutable: true,
                pointee,
            } if let Type::Slice(element) = &**pointee => {
                Runtime::MutSlice.ty(vec![self.swift_type(element, span)?])
            }
            Type::Reference {
                mutable: true,
                pointee,
            } if let Some(Type::Slice(element)) = self.pinned_projection(pointee) => {
                Runtime::MutSlice.ty(vec![self.swift_type(&element, span)?])
            }
            Type::Reference {
                mutable: true,
                pointee,
            } if let Some(lent) = self.lent_projection_type(pointee) => lent,
            Type::Reference {
                mutable: true,
                pointee,
            } if super::mutable_reference_is_object(pointee) => self.swift_type(pointee, span)?,
            Type::Reference {
                mutable: true,
                pointee,
            } => Runtime::MutRef.ty(vec![self.swift_type(pointee, span)?]),
            Type::Adt(symbol, arguments, _) => {
                let Some(path) = self.context.index.type_path(self.context.krate, ty) else {
                    self.error_at(
                        span,
                        "rydshift: a type of the crate's the Swift back end cannot name",
                    );
                    return None;
                };
                let Some(adt) = self.context.index.adt(*symbol) else {
                    self.error_at(
                        span,
                        "rydshift: a type of the crate's the Swift back end cannot find",
                    );
                    return None;
                };
                let type_count = adt.type_argument_count();
                let mut swift_arguments = Vec::new();
                for (param, argument) in crate::generics::type_params(&adt.generics)
                    .zip(arguments.iter().take(type_count))
                {
                    if !crate::generics::callables::erased_by(param, adt.generics.bounds.iter()) {
                        swift_arguments.push(self.swift_type(argument, span)?);
                    }
                }
                for argument in arguments.iter().skip(type_count) {
                    swift_arguments.push(self.swift_type(argument, span)?);
                }
                SwiftType::Named {
                    path,
                    arguments: swift_arguments,
                }
            }
            Type::Parameter(id) => {
                let try_fold = self.try_fold.borrow().clone();
                if let Some((result, accumulated)) = try_fold
                    && result == *id
                {
                    return Some(Runtime::Flow.ty(vec![
                        self.swift_type(&accumulated, span)?,
                        SwiftType::Named {
                            path: vec![parameter(id)],
                            arguments: Vec::new(),
                        },
                    ]));
                }
                // A parameter bound by a trait a closure meets is the function type it spells.
                let erased = self
                    .erased
                    .borrow()
                    .iter()
                    .find(|erased| erased.param == *id)
                    .cloned();
                match erased {
                    Some(erased) => self.erased_type(&erased, span)?,
                    None => SwiftType::Named {
                        path: vec![self.parameter_name(id)],
                        arguments: Vec::new(),
                    },
                }
            }
            Type::Std(StdType::Option, arguments) => SwiftType::Named {
                path: vec!["Swift".to_owned(), "Optional".to_owned()],
                arguments: self.swift_types(arguments, span)?,
            },
            Type::Std(StdType::Result | StdType::ControlFlow, arguments) => {
                Runtime::RustResult.ty(self.swift_types(arguments, span)?)
            }
            // A future is the runtime's, of what it gives; a pin is what it pins, which Swift
            // never moves.
            Type::Std(StdType::Future, arguments) => {
                Runtime::Future.ty(self.swift_types(arguments.get(..1).unwrap_or_default(), span)?)
            }
            Type::Std(StdType::Poll, arguments) => {
                Runtime::Poll.ty(self.swift_types(arguments.get(..1).unwrap_or_default(), span)?)
            }
            Type::Std(StdType::Context, _) => Runtime::Context.ty(Vec::new()),
            Type::Std(StdType::Waker, _) => Runtime::Waker.ty(Vec::new()),
            Type::Std(StdType::Pin, arguments) => match arguments.first() {
                Some(pinned) => self.swift_type(pinned, span)?,
                None => {
                    self.error_at(span, "rydshift: a resolved `Pin` has no pinned type");
                    return None;
                }
            },
            Type::Std(StdType::Formatter, _) => Runtime::Formatter.ty(Vec::new()),
            Type::Std(StdType::String, _) => Runtime::RustString.ty(Vec::new()),
            // Operating-system text and a path are the runtime's vector of their bytes, and what a
            // path is made of the runtime's enums and struct.
            Type::Std(StdType::Path(path), _) => match path {
                PathType::OsStr
                | PathType::OsString
                | PathType::Path
                | PathType::PathBuf
                | PathType::Display => Runtime::Vec.ty(vec![integer(IntType::U8)]),
                PathType::Component => Runtime::PathComponent.ty(Vec::new()),
                PathType::Prefix => Runtime::PathPrefix.ty(Vec::new()),
                PathType::PrefixComponent => Runtime::PrefixComponent.ty(Vec::new()),
                PathType::StripPrefixError => Runtime::StripPrefixError.ty(Vec::new()),
                PathType::NormalizeError => Runtime::NormalizeError.ty(Vec::new()),
            },
            Type::Std(StdType::Fs(fs), _) => match fs {
                FsType::File => Runtime::FsFile.ty(Vec::new()),
                FsType::OpenOptions => Runtime::FsOpenOptions.ty(Vec::new()),
                FsType::Metadata => Runtime::FsMetadata.ty(Vec::new()),
                FsType::FileType => Runtime::FsFileType.ty(Vec::new()),
                FsType::Permissions => Runtime::FsPermissions.ty(Vec::new()),
                FsType::DirEntry => Runtime::FsDirEntry.ty(Vec::new()),
                FsType::DirBuilder => Runtime::FsDirBuilder.ty(Vec::new()),
                FsType::FileTimes => Runtime::FsFileTimes.ty(Vec::new()),
                FsType::TryLockError => Runtime::FsTryLockError.ty(Vec::new()),
            },
            Type::Std(StdType::Env(env), _) => match env {
                EnvType::VarError => Runtime::VarError.ty(Vec::new()),
                EnvType::JoinPathsError => Runtime::JoinPathsError.ty(Vec::new()),
            },
            // A buffer of vectored io is the slice of bytes it views.
            Type::Std(standard @ (StdType::IoSlice | StdType::IoSliceMut), _) => self.swift_type(
                &Type::Reference {
                    mutable: *standard == StdType::IoSliceMut,
                    pointee: Box::new(Type::Slice(Box::new(Type::Int(IntType::U8)))),
                },
                span,
            )?,
            Type::Std(StdType::Vec, arguments) => Runtime::Vec.ty(arguments
                .iter()
                .take(1)
                .map(|argument| self.swift_type(argument, span))
                .collect::<Option<_>>()?),
            // A box of a function is the runtime's `Owning`, an object as a box is: Swift does not
            // compile a closure that throws `Panic` held in a value of a generic class.
            Type::Std(StdType::Box, arguments)
                if let Some(held) = arguments
                    .first()
                    .filter(|held| self.callable_signature(held).is_some()) =>
            {
                self.callable_wrapper_type(Runtime::Owning, held, span)?
            }
            // A box's second parameter is its allocator, which only an unstable feature names.
            Type::Std(StdType::Box, arguments) => Runtime::Box.ty(arguments
                .iter()
                .take(1)
                .map(|argument| self.swift_type(argument, span))
                .collect::<Option<_>>()?),
            Type::Std(StdType::IoErrorKind | StdType::FpCategory, _) => {
                SwiftType::named("Swift", &["String"])
            }
            Type::Std(StdType::Assume, _) => SwiftType::Tuple(
                std::iter::repeat_n(SwiftType::named("Swift", &["Bool"]), 4).collect(),
            ),
            // A type of the runtime's of the same name, generic at what it holds or at nothing.
            Type::Std(std_type, arguments) if let Some((runtime, holds)) = plain(*std_type) => {
                runtime.ty(match holds {
                    Holds::Arguments => self.swift_types(arguments, span)?,
                    Holds::First => {
                        self.swift_types(arguments.get(..1).unwrap_or_default(), span)?
                    }
                    Holds::Nothing => Vec::new(),
                })
            }
            Type::Std(
                StdType::BTreeEntry(
                    EntryVariant::Entry | EntryVariant::Occupied | EntryVariant::Vacant,
                ),
                arguments,
            ) => Runtime::BTreeEntry.ty(self.swift_types(arguments, span)?),
            // A `NonZero`, a `Wrapping` or a `Saturating` is the integer it holds.
            Type::Std(StdType::NonZero | StdType::Wrapping | StdType::Saturating, held) => {
                match held.first() {
                    Some(integer) => self.swift_type(integer, span)?,
                    None => {
                        self.error_at(
                            span,
                            "rydshift: a resolved integer wrapper has no integer type",
                        );
                        return None;
                    }
                }
            }
            // A `MaybeUninit` holds its value once one is written into it.
            Type::Std(StdType::MaybeUninit, held) => match held.first() {
                Some(inner) => SwiftType::Named {
                    path: vec!["Swift".to_owned(), "Optional".to_owned()],
                    arguments: vec![self.swift_type(inner, span)?],
                },
                None => {
                    self.error_at(span, "rydshift: a resolved `MaybeUninit` has no value type");
                    return None;
                }
            },
            // A `ManuallyDrop` is the value it holds, which nothing drops unless the program does,
            // and an `UnsafeCell` the value it holds, which only an island changes in place.
            Type::Std(StdType::ManuallyDrop | StdType::UnsafeCell, held) => match held.first() {
                Some(inner) => self.swift_type(inner, span)?,
                None => {
                    self.error_at(
                        span,
                        "rydshift: a resolved `ManuallyDrop` has no value type",
                    );
                    return None;
                }
            },
            Type::Std(StdType::ExitCode, _) => Runtime::ExitCode.ty(Vec::new()),
            Type::Std(StdType::Alignment, _) => Runtime::Alignment.ty(Vec::new()),
            Type::Std(StdType::Utf8Error, _) => Runtime::Utf8Error.ty(Vec::new()),
            Type::Std(StdType::FromUtf8Error, _) => Runtime::FromUtf8Error.ty(Vec::new()),
            Type::Std(StdType::Discriminant, _) => Runtime::Discriminant.ty(Vec::new()),
            Type::Std(StdType::Reverse, arguments) => {
                Runtime::Reverse.ty(self.swift_types(arguments, span)?)
            }
            Type::Std(StdType::AssertUnwindSafe, arguments)
                if crate::types::erased_assertion(ty)
                    && let Some(held) = arguments.first() =>
            {
                self.callable_wrapper_type(Runtime::Owning, held, span)?
            }
            Type::Std(StdType::AssertUnwindSafe, arguments) => {
                Runtime::AssertUnwindSafe.ty(self.swift_types(arguments, span)?)
            }
            Type::Std(StdType::DebugStruct, _) => Runtime::DebugStruct.ty(Vec::new()),
            Type::Std(StdType::DebugTuple, _) => Runtime::DebugTuple.ty(Vec::new()),
            Type::Std(StdType::DebugList | StdType::DebugSet, _) => {
                Runtime::DebugList.ty(Vec::new())
            }
            Type::Std(StdType::DebugMap, _) => Runtime::DebugMap.ty(Vec::new()),
            Type::Std(StdType::Bound, arguments) => {
                Runtime::Bound.ty(self.swift_types(arguments, span)?)
            }
            Type::Std(StdType::RangeView, arguments) => {
                Runtime::RangeView.ty(self.swift_types(arguments, span)?)
            }
            // A marker of a type holds nothing of it.
            Type::Std(StdType::PhantomData, _) => Runtime::PhantomData.ty(Vec::new()),
            // A `Cow` borrows what its first argument is, and owns what its second is.
            Type::Std(StdType::Cow, arguments) => match arguments.as_slice() {
                [borrowed, owned] => Runtime::Cow.ty(vec![
                    self.swift_type(
                        &Type::Reference {
                            mutable: false,
                            pointee: Box::new(borrowed.clone()),
                        },
                        span,
                    )?,
                    self.swift_type(owned, span)?,
                ]),
                _ => {
                    self.error_at(
                        span,
                        "rydshift: a `Cow` without the type that owns what it borrows",
                    );
                    return None;
                }
            },
            Type::Std(
                StdType::HashEntry(
                    EntryVariant::Entry | EntryVariant::Occupied | EntryVariant::Vacant,
                ),
                arguments,
            ) => Runtime::HashEntry.ty(self.swift_types(arguments, span)?),
            Type::TraitObject(object)
                if object.trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Debug)) =>
            {
                Runtime::DynDebug.ty(Vec::new())
            }
            // A `dyn Future` is the runtime's future of what it gives.
            Type::TraitObject(_) if let Some(output) = runtime_future_output(ty) => {
                Runtime::Future.ty(vec![self.swift_type(output, span)?])
            }
            Type::Array { element, .. } => SwiftType::Named {
                path: vec!["Swift".to_owned(), "Array".to_owned()],
                arguments: vec![self.swift_type(element, span)?],
            },
            Type::Std(StdType::FmtArguments, _) => Runtime::Arguments.ty(Vec::new()),
            // A failed comparison's kind is the comparison, as its message writes it.
            Type::Std(StdType::AssertKind, _) => SwiftType::named("Swift", &["StaticString"]),
            // A range of integers or `char`s is the runtime's iterator, and of anything else a
            // value. A range written in generic code is the value form because its type cannot
            // be stepped without the concrete type's `Step` implementation.
            Type::Std(StdType::Range, arguments)
                if let [bound] = arguments.as_slice()
                    && stepped(bound) =>
            {
                Runtime::RustRange.ty(vec![self.swift_type(bound, span)?])
            }
            Type::Std(StdType::RangeFrom, arguments)
                if let [bound] = arguments.as_slice()
                    && stepped(bound) =>
            {
                Runtime::RustRangeFrom.ty(vec![self.swift_type(bound, span)?])
            }
            Type::Std(StdType::RangeInclusive, arguments)
                if let [bound] = arguments.as_slice()
                    && stepped(bound) =>
            {
                Runtime::RustRangeInclusive.ty(vec![self.swift_type(bound, span)?])
            }
            Type::Std(StdType::Range, arguments) => {
                Runtime::ValueRange.ty(self.swift_types(arguments, span)?)
            }
            Type::Std(StdType::RangeInclusive, arguments) => {
                Runtime::ValueRangeInclusive.ty(self.swift_types(arguments, span)?)
            }
            Type::Std(StdType::RangeFrom, arguments) => {
                Runtime::ValueRangeFrom.ty(self.swift_types(arguments, span)?)
            }
            Type::Std(StdType::RangeTo, arguments) => {
                Runtime::RustRangeTo.ty(self.swift_types(arguments, span)?)
            }
            Type::Std(StdType::RangeToInclusive, arguments) => {
                Runtime::RustRangeToInclusive.ty(self.swift_types(arguments, span)?)
            }
            Type::Std(StdType::RangeFull, _) => Runtime::RustRangeFull.ty(Vec::new()),
            // `ToUppercase` and `ToLowercase` are Rust's `array::IntoIter` of the `char`s.
            Type::Std(StdType::CharToLowercase | StdType::CharToUppercase, _) => {
                Runtime::Elements.ty(vec![self.swift_type(&Type::Char, span)?])
            }
            // A `char`'s escape and a string's are classes of their own, which write what they
            // have left.
            Type::Std(StdType::Iterated(StdIterator::Borrowing(Lender::CharEscapeDebug)), _) => {
                Runtime::CharEscapeDebug.ty(Vec::new())
            }
            Type::Std(StdType::Iterated(StdIterator::StrEscapeDebug), _) => {
                Runtime::StrEscapeDebug.ty(Vec::new())
            }
            Type::Std(
                StdType::Iterated(StdIterator::CharEscapeDefault | StdIterator::CharEscapeUnicode),
                _,
            ) => Runtime::CharEscape.ty(Vec::new()),
            Type::Std(
                StdType::Iterated(StdIterator::StrEscapeDefault | StdIterator::StrEscapeUnicode),
                _,
            ) => Runtime::StrEscape.ty(Vec::new()),
            Type::Std(StdType::Iterated(StdIterator::EscapeAscii), _) => {
                Runtime::EscapeAscii.ty(Vec::new())
            }
            Type::Std(StdType::SliceIter | StdType::SliceIterMut | StdType::Bytes, _)
                if let Some(item) = yielded(ty) =>
            {
                Runtime::Elements.ty(vec![self.swift_type(&item, span)?])
            }
            Type::Std(StdType::Chars, _) => Runtime::Chars.ty(Vec::new()),
            Type::Std(StdType::CharIndices, _) => Runtime::CharIndices.ty(Vec::new()),
            Type::Std(StdType::OptionIter, _) if let Some(item) = yielded(ty) => {
                Runtime::Elements.ty(vec![self.swift_type(&item, span)?])
            }
            Type::Std(StdType::Peekable, arguments) => {
                let Some(item) = arguments.first() else {
                    self.error_at(span, "rydshift: a `Peekable` without the type of its items");
                    return None;
                };
                Runtime::Peekable.ty(vec![self.swift_type(item, span)?])
            }
            Type::Std(StdType::Iterated(kind), arguments)
                if let Some(iterator) = self.precise_iterator_type(*kind, arguments, span) =>
            {
                iterator
            }
            Type::Std(..) if let Some(item) = yielded(ty) => {
                Runtime::Iter.ty(vec![self.swift_type(&item, span)?])
            }
            Type::Std(StdType::FmtArgument, _) => Runtime::Argument.ty(Vec::new()),
            // A thread's, what threads wait on and hand each other, and the panic hook's.
            Type::Std(std_type, arguments) if let Some(runtime) = threaded(*std_type) => {
                runtime.ty(self.swift_types(arguments.get(..1).unwrap_or_default(), span)?)
            }
            // A projection a type's declaration or inherent impl holds is its parameter.
            Type::Projection { .. } if let Some(held) = self.held_projection(ty) => held,
            // What the runtime's future gives is known where the future is.
            Type::Projection {
                trait_ref,
                associated: AssociatedTypeId::Std(StdAssociatedType::Output),
            } if trait_ref.trait_id == TraitId::Std(StdTrait::Future)
                && let Some(output) = runtime_future_output(&trait_ref.self_ty) =>
            {
                self.swift_type(output, span)?
            }
            // An associated type of a bound is its witness's, which declares it.
            Type::Projection {
                trait_ref,
                associated,
            } => self.projection_type(trait_ref, associated, span)?,
            // A shared borrow of a slice is a view of what it borrows.
            Type::Slice(element) => SwiftType::Named {
                path: vec!["Swift".to_owned(), "ArraySlice".to_owned()],
                arguments: vec![self.swift_type(element, span)?],
            },
            // A `#[track_caller]` closure takes the location each call hands it, last.
            Type::Function {
                params,
                output,
                captures,
                cloning,
                caller,
            } if self.owning_closure(captures, *cloning) => {
                let mut parts = self.swift_types(params, span)?;
                if caller.tracks() {
                    parts.push(Runtime::Location.ty(Vec::new()));
                    parts.push(Runtime::Location.ty(Vec::new()));
                }
                parts.push(self.swift_type(output, span)?);
                Runtime::Owning.ty(parts)
            }
            Type::Function {
                params,
                output,
                caller,
                ..
            } => {
                let mut function = self.function_type(params, output, span)?;
                if caller.tracks()
                    && let SwiftType::Function { params, .. } = &mut function
                {
                    params.push(Runtime::Location.ty(Vec::new()));
                    params.push(Runtime::Location.ty(Vec::new()));
                }
                function
            }
            Type::TraitObject(object) => self.trait_object_type(object, span)?,
            // Every other standard type is an iterator or a type of the threads' above, which
            // each is once the driver resolves its type arguments.
            Type::Std(_, _) => {
                self.error_at(
                    span,
                    "rydshift: a standard type resolved without the type arguments it is written of",
                );
                return None;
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
}
