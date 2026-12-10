//! Fixed records and mutable indexing.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::proc_macro::ProcMacroType;
use rydshift_ir::symbol::{CallerLocation, SpanId};
use rydshift_ir::types::{Ty, Type, Tys};

use super::super::super::TsCodegen;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::methods::FutureMethod;
use super::super::super::runtime::records::RecordParameter;
use super::super::super::runtime::trait_records::{TraitMethod, TraitRecordMember};
use super::super::super::runtime::vec::VecMethod;
use crate::decisions::{StringHolding, TsProgram};

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn fixed_trait_record(
        &self,
        member: TraitRecordMember,
        ty: &Type,
    ) -> Option<JsExpression<'a>> {
        if matches!(ty.peel_references(), Type::Std(StdType::PhantomData, _)) {
            return self.phantom_record(member);
        }
        // Boxed text is the text, a string no change is made in, so its clone is the string.
        if member == TraitRecordMember::Clone
            && matches!(ty.peel_references(), Type::Std(StdType::Box, held) if held.first() == Some(&Type::Str))
        {
            return Some(self.runtime_member(RuntimeValue::Str, member.as_str()));
        }
        // A `NonZero` has the records of the integer it holds but for its parse, which refuses
        // a zero.
        if member == TraitRecordMember::FromStr
            && matches!(ty.peel_references(), Type::Std(StdType::NonZero, _))
        {
            return self.non_zero_from_str_record(ty);
        }
        if member == TraitRecordMember::Future
            && let Type::Std(StdType::Future, arguments) = ty.peel_references()
        {
            return self.future_record(arguments);
        }
        if let Some(held) = ProcMacroType::of(ty.peel_references())
            && let Some(record) = self.proc_macro_type_record(member, held)
        {
            return Some(record);
        }
        // A function pointer is equal to another by the address `ptr::fn_addr_eq` reads.
        if member == TraitRecordMember::PartialEq
            && matches!(ty.peel_references(), Type::Function { .. })
        {
            return Some(self.runtime_member(RuntimeValue::Mem, "FunctionPartialEq"));
        }
        if matches!(ty.peel_references(), Type::Std(StdType::Discriminant, _)) {
            return Some(self.runtime_member(RuntimeValue::Discriminant, member.as_str()));
        }
        if matches!(ty.peel_references(), Type::Std(StdType::IoErrorKind, _)) {
            // Its formatting, comparisons, hash and copy are its own, typed as its kinds.
            let own = [
                (TraitRecordMember::Clone, "ErrorKindClone"),
                (TraitRecordMember::Copy, "ErrorKindClone"),
                (TraitRecordMember::PartialEq, "ErrorKindPartialEq"),
                (TraitRecordMember::Debug, "ErrorKindDebug"),
                (TraitRecordMember::Display, "ErrorKindDisplay"),
                (TraitRecordMember::Hash, "ErrorKindHash"),
                (TraitRecordMember::PartialOrd, "ErrorKindPartialOrd"),
                (TraitRecordMember::Ord, "ErrorKindOrd"),
            ]
            .into_iter()
            .find_map(|(owned, name)| (owned == member).then_some(name));
            return Some(match own {
                Some(own) => self.runtime_member(RuntimeValue::Io, own),
                None => self.runtime_member(RuntimeValue::Str, member.as_str()),
            });
        }
        // The other enums held by their variant's name write it as their derived `Debug` does,
        // and compare and copy as the name does.
        if held_by_name(ty.peel_references()) {
            return Some(if member == TraitRecordMember::Debug {
                self.runtime_member(RuntimeValue::Fmt, "DebugVariantName")
            } else if member == TraitRecordMember::Copy {
                self.runtime_member(RuntimeValue::Str, TraitRecordMember::Clone.as_str())
            } else {
                self.runtime_member(RuntimeValue::Str, member.as_str())
            });
        }
        Some(self.runtime_member(fixed_namespace(ty, self.program)?, member.as_str()))
    }

    /// The record of `member` for `ty` where each part of it has a fixed one: a tuple's and an
    /// option's built of their parts', as the standard library's impls are.
    pub(crate) fn composed_trait_record(
        &self,
        member: TraitRecordMember,
        ty: &Type,
    ) -> Option<JsExpression<'a>> {
        if let Some(fixed) = self.fixed_trait_record(member, ty) {
            return Some(fixed);
        }
        match ty {
            Type::Tuple(parts) => {
                let records = parts
                    .iter()
                    .map(|part| self.composed_trait_record(member, part))
                    .collect::<Option<Vec<_>>>()?;
                // The record is of the tuple it is given, which its parts' cannot name.
                Some(self.js.call_typed(
                    self.runtime_member(RuntimeValue::Tuple, member.as_str()),
                    vec![self.compile_type(ty)],
                    [self.js.array(records)],
                ))
            }
            Type::Std(StdType::Option, arguments) => {
                let [held] = arguments.as_slice() else {
                    return None;
                };
                Some(self.js.call(
                    self.runtime_member(RuntimeValue::Option, member.as_str()),
                    [self.composed_trait_record(member, held)?],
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
            | Type::RawPointer { .. }
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Host(_) => None,
        }
    }

    fn future_record(&self, arguments: &[Type]) -> Option<JsExpression<'a>> {
        let output = arguments.first()?;
        let future = Type::Std(StdType::Future, Tys::new(vec![output.clone()]));
        let future_ref = Type::Reference {
            mutable: true,
            pointee: Ty::new(future.clone()),
        };
        let context_ref = Type::Reference {
            mutable: true,
            pointee: Ty::new(Type::Std(StdType::Context, Tys::new(Vec::new()))),
        };
        let value = RecordParameter::Value.as_str();
        let context = RecordParameter::Right.as_str();
        let poll = self.js.call(
            self.js.member(
                self.runtime_member(RuntimeValue::Future, FutureMethod::Record.as_str()),
                TraitMethod::Poll.as_str(),
            ),
            [
                self.js.ident(value),
                self.js
                    .call(self.runtime(RuntimeValue::Deref), [self.js.ident(context)]),
                self.js.ident(&self.location_param().name),
            ],
        );
        Some(self.js.object([(
            TraitMethod::Poll.as_str().to_string(),
            self.js.arrow_expr(
                vec![
                    JsParam {
                        name: value.to_string(),
                        ty: Some(self.js.ty_union(vec![
                            self.compile_type(&future),
                            self.compile_type(&future_ref),
                        ])),
                        optional: false,
                    },
                    JsParam {
                        name: context.to_string(),
                        ty: Some(self.compile_type(&context_ref)),
                        optional: false,
                    },
                    // Where the poll is called, which a `#[track_caller]` async body reports.
                    self.location_param(),
                ],
                poll,
            ),
        )]))
    }

    fn phantom_record(&self, member: TraitRecordMember) -> Option<JsExpression<'a>> {
        let js = &self.js;
        let parameter = |name: &str| JsParam {
            name: name.to_string(),
            ty: Some(js.ty_unknown()),
            optional: false,
        };
        let (method, params, value) = match member {
            TraitRecordMember::Clone => {
                (TraitMethod::Clone, vec![parameter("value")], js.undefined())
            }
            TraitRecordMember::PartialEq => (
                TraitMethod::Eq,
                vec![parameter("left"), parameter("right")],
                js.bool(true),
            ),
            TraitRecordMember::PartialOrd => (
                TraitMethod::PartialCmp,
                vec![parameter("left"), parameter("right")],
                js.string("Equal"),
            ),
            TraitRecordMember::Ord => (
                TraitMethod::Cmp,
                vec![parameter("left"), parameter("right")],
                js.string("Equal"),
            ),
            TraitRecordMember::Hash => (
                TraitMethod::Hash,
                vec![parameter("value"), parameter("state")],
                js.undefined(),
            ),
            TraitRecordMember::Default => (TraitMethod::Default, Vec::new(), js.undefined()),
            TraitRecordMember::Add
            | TraitRecordMember::CowAdd
            | TraitRecordMember::CowAddCow
            | TraitRecordMember::Any
            | TraitRecordMember::FmtWrite
            | TraitRecordMember::IoWrite
            | TraitRecordMember::IoRead
            | TraitRecordMember::BufRead
            | TraitRecordMember::Seek
            | TraitRecordMember::AsRef
            | TraitRecordMember::Borrow
            | TraitRecordMember::AsMut
            | TraitRecordMember::BorrowMut
            | TraitRecordMember::ToString
            | TraitRecordMember::BuildHasher
            | TraitRecordMember::Hasher
            | TraitRecordMember::Sub
            | TraitRecordMember::Div
            | TraitRecordMember::BitAnd
            | TraitRecordMember::BitOr
            | TraitRecordMember::BitXor
            | TraitRecordMember::Shl
            | TraitRecordMember::Shr
            | TraitRecordMember::Not
            | TraitRecordMember::Binary
            | TraitRecordMember::Copy
            | TraitRecordMember::PartialEqIdentity
            | TraitRecordMember::PartialEqAdaptive
            | TraitRecordMember::Debug
            | TraitRecordMember::Deref
            | TraitRecordMember::DerefMut
            | TraitRecordMember::Display
            | TraitRecordMember::Error
            | TraitRecordMember::FromStr
            | TraitRecordMember::Future
            | TraitRecordMember::Index
            | TraitRecordMember::IndexMut
            | TraitRecordMember::SliceIndex
            | TraitRecordMember::Mul
            | TraitRecordMember::Neg
            | TraitRecordMember::Octal
            | TraitRecordMember::Rem
            | TraitRecordMember::LowerExp
            | TraitRecordMember::LowerHex
            | TraitRecordMember::UpperExp
            | TraitRecordMember::UpperHex
            | TraitRecordMember::Pointer
            | TraitRecordMember::Termination
            | TraitRecordMember::IntoIterator
            | TraitRecordMember::From
            | TraitRecordMember::TryFrom
            | TraitRecordMember::Into
            | TraitRecordMember::TryInto
            | TraitRecordMember::FromIterator
            | TraitRecordMember::Try
            | TraitRecordMember::FromResidual
            | TraitRecordMember::Residual
            | TraitRecordMember::ToOwned
            | TraitRecordMember::Sum
            | TraitRecordMember::Product
            | TraitRecordMember::Extend
            | TraitRecordMember::RangeBounds => return None,
        };
        Some(js.object([(method.as_str().to_string(), js.arrow_expr(params, value))]))
    }

    pub(crate) fn mutable_index_reference(
        &self,
        mutable: Option<&Proof>,
        base: &Expression,
        index: &Expression,
        caller: Option<CallerLocation>,
        span: SpanId,
    ) -> JsExpression<'a> {
        if let Some(proof) = mutable {
            match proof.source {
                ProofSource::Local(_)
                | ProofSource::EnclosingBound { .. }
                | ProofSource::AssociatedTypeBound { .. } => {
                    if let Some(record) = self.trait_record(proof, span) {
                        let mut operands = self.operands(&[base, index]);
                        operands.extend(self.handed_caller(caller, span));
                        return self.js.call(
                            self.js.member(record, TraitMethod::IndexMut.as_str()),
                            operands,
                        );
                    }
                }
                ProofSource::Vtable { .. } => {
                    return self.rejected(span, "rydshift: vtable trait proof is not generated");
                }
                ProofSource::Standard
                | ProofSource::Builtin
                | ProofSource::TypeName(_)
                | ProofSource::HandedTypeName(_)
                | ProofSource::TypeIdentity(_)
                | ProofSource::Platform
                | ProofSource::OpaqueZip
                | ProofSource::HandedTypeIdentity(_) => {}
            }
        }
        let (method, location) = if self.unchecked() {
            (VecMethod::IndexMutUnchecked, None)
        } else {
            (VecMethod::IndexMut, self.handed_caller(caller, span))
        };
        self.js.call(
            self.runtime_member(RuntimeValue::Vec, method.as_str()),
            [
                self.compile_place(base),
                self.runtime_index(self.compile_expr(index), &index.ty),
            ]
            .into_iter()
            .chain(location),
        )
    }
}

/// Whether `ty` is an enum of the standard library's the runtime holds as its variant's name,
/// beside `io::ErrorKind`, whose formatting is its own.
pub(crate) fn held_by_name(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Std(
            StdType::FpCategory
                | StdType::ProcMacro(ProcMacroType::Delimiter | ProcMacroType::Spacing),
            _
        )
    )
}

/// The runtime namespace that holds the records of a type that takes none from its parts: a
/// primitive, text, or a standard type the runtime models as a class of its own.
pub(crate) fn fixed_namespace(ty: &Type, program: &TsProgram) -> Option<RuntimeValue> {
    if let Some(namespace) = super::paths::path_namespace(ty)
        .or_else(|| super::env::env_namespace(ty))
        .or_else(|| super::c_strs::c_str_namespace(ty))
    {
        return Some(namespace);
    }
    let holding = program.integers;
    Some(match ty.peel_references() {
        Type::Int(int) => RuntimeValue::of_int(*int, holding),
        // A `NonZero`, a `Wrapping` and a `Saturating` are the integer they hold, whose records
        // their impls are but for their operators.
        Type::Std(StdType::NonZero | StdType::Wrapping | StdType::Saturating, held)
            if let Some(Type::Int(int)) = held.first() =>
        {
            RuntimeValue::of_int(*int, holding)
        }
        Type::Float(float) => RuntimeValue::of_float(*float),
        Type::Bool => RuntimeValue::Bool,
        Type::Char => RuntimeValue::Char,
        Type::Std(StdType::String, _) if program.string_holding == StringHolding::Object => {
            RuntimeValue::RustString
        }
        Type::Str | Type::Std(StdType::String, _) => RuntimeValue::Str,
        // A `TypeId` is its hash written as hex digits, ordered, hashed and written as Rust's.
        Type::Std(StdType::TypeId, _) => RuntimeValue::TypeId,
        // An `UnsafeCell`'s `Debug` writes none of what it holds.
        Type::Std(StdType::UnsafeCell, _) => RuntimeValue::UnsafeCell,
        Type::Unit => RuntimeValue::Unit,
        Type::Std(StdType::Ordering, _) => RuntimeValue::Ordering,
        Type::Std(StdType::AtomicOrdering, _) => RuntimeValue::AtomicOrdering,
        Type::Std(StdType::RangeFull, _) => RuntimeValue::RangeFull,
        Type::Std(StdType::DefaultHasher, _) => RuntimeValue::DefaultHasher,
        Type::Std(StdType::RandomState, _) => RuntimeValue::RandomState,
        Type::Std(StdType::BuildHasherDefault, _) => RuntimeValue::BuildHasherDefault,
        Type::Std(StdType::ParseIntError, _) => RuntimeValue::ParseIntError,
        Type::Std(StdType::Utf8Error, _) => RuntimeValue::Utf8Error,
        Type::Std(StdType::BorrowError, _) => RuntimeValue::BorrowError,
        Type::Std(StdType::BorrowMutError, _) => RuntimeValue::BorrowMutError,
        Type::Std(StdType::FromUtf8Error, _) => RuntimeValue::FromUtf8Error,
        Type::Std(StdType::ParseFloatError, _) => RuntimeValue::ParseFloatError,
        Type::Std(StdType::ParseBoolError, _) => RuntimeValue::ParseBoolError,
        Type::Std(StdType::AccessError, _) => RuntimeValue::AccessError,
        Type::Std(StdType::SendError, _) => RuntimeValue::SendError,
        Type::Std(StdType::TrySendError, _) => RuntimeValue::TrySendError,
        Type::Std(StdType::RecvError, _) => RuntimeValue::RecvError,
        Type::Std(StdType::TryRecvError, _) => RuntimeValue::TryRecvError,
        Type::Std(StdType::RecvTimeoutError, _) => RuntimeValue::RecvTimeoutError,
        Type::Std(StdType::ParseCharError, _) => RuntimeValue::ParseCharError,
        Type::Std(StdType::DecodeUtf16Error, _) => RuntimeValue::DecodeUtf16Error,
        Type::Std(StdType::Utf8Chunk, _) => RuntimeValue::Utf8Chunk,
        Type::Never => RuntimeValue::Never,
        Type::Std(StdType::TryFromIntError, _) => RuntimeValue::TryFromIntError,
        Type::Std(StdType::TryFromCharError, _) => RuntimeValue::TryFromCharError,
        Type::Std(StdType::CharTryFromError, _) => RuntimeValue::CharTryFromError,
        Type::Std(StdType::TryFromSliceError, _) => RuntimeValue::TryFromSliceError,
        Type::Std(StdType::FmtError, _) => RuntimeValue::FmtError,
        Type::Std(StdType::PoisonError, _) => RuntimeValue::PoisonError,
        Type::Std(StdType::TryLockError, _) => RuntimeValue::TryLockError,
        Type::Std(StdType::Weak, _) => RuntimeValue::Weak,
        Type::Std(StdType::Duration, _) => RuntimeValue::Duration,
        Type::Std(StdType::Instant, _) => RuntimeValue::Instant,
        Type::Std(StdType::SystemTime, _) => RuntimeValue::SystemTime,
        Type::Std(StdType::SystemTimeError, _) => RuntimeValue::SystemTimeError,
        Type::Std(StdType::IoError, _) => RuntimeValue::Io,
        Type::Std(StdType::IoEmpty, _) => RuntimeValue::IoEmpty,
        Type::Std(StdType::IoSink, _) => RuntimeValue::IoSink,
        Type::Std(StdType::IoRepeat, _) => RuntimeValue::IoRepeat,
        Type::Std(StdType::SeekFrom, _) => RuntimeValue::SeekFrom,
        Type::Std(StdType::CharToLowercase, _) => RuntimeValue::ToLowercase,
        Type::Std(StdType::CharToUppercase, _) => RuntimeValue::ToUppercase,
        Type::Std(StdType::ExitCode, _) => RuntimeValue::ExitCode,
        Type::Std(StdType::FmtArguments, _) => RuntimeValue::Fmt,
        // A formatter's one impl is `fmt::Write`, which writes what it formats.
        Type::Std(StdType::Formatter, _) => RuntimeValue::Formatter,
        Type::Std(StdType::PanicLocation, _) => RuntimeValue::Location,
        Type::Std(StdType::Waker, _) => RuntimeValue::Waker,
        Type::Std(StdType::Context, _) => RuntimeValue::Context,
        Type::Std(StdType::IpAddr, _) => RuntimeValue::IpAddr,
        Type::Std(StdType::Ipv4Addr, _) => RuntimeValue::Ipv4Addr,
        Type::Std(StdType::Ipv6Addr, _) => RuntimeValue::Ipv6Addr,
        Type::Std(StdType::Ipv6MulticastScope, _) => RuntimeValue::Ipv6MulticastScope,
        Type::Std(StdType::SocketAddr, _) => RuntimeValue::SocketAddr,
        Type::Std(StdType::SocketAddrV4, _) => RuntimeValue::SocketAddrV4,
        Type::Std(StdType::SocketAddrV6, _) => RuntimeValue::SocketAddrV6,
        Type::Std(StdType::AddrParseError, _) => RuntimeValue::AddrParseError,
        Type::Std(StdType::TryReserveError, _) => RuntimeValue::TryReserveError,
        Type::Std(StdType::WriterPanicked, _) => RuntimeValue::WriterPanicked,
        Type::Std(StdType::Stdin, _) => RuntimeValue::Stdin,
        Type::Std(StdType::StdinLock, _) => RuntimeValue::StdinLock,
        // Its `Display` is the error's, whatever writer it holds.
        Type::Std(StdType::IntoInnerError, _) => RuntimeValue::IntoInnerError,
        Type::Std(StdType::BorrowedBuf, _) => RuntimeValue::BorrowedBuf,
        Type::Std(StdType::BorrowedCursor, _) => RuntimeValue::BorrowedCursor,
        Type::Std(StdType::Once, _) => RuntimeValue::Once,
        Type::Std(StdType::OnceState, _) => RuntimeValue::OnceState,
        Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Adt(..)
        | Type::Std(_, _)
        | Type::Parameter(_)
        | Type::Projection { .. } => return None,
    })
}
