//! The codecs of the standard library's values a worker's message carries beside its collections
//! (`island/values.ts`): locks, errors, times, addresses and the rest.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::atomic::AtomicMethod;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type, Tys};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::atomic::AtomicMember;
use super::super::runtime::island::IslandMember;
use super::carried::Value;
use super::wire::{Crossing, untyped};

/// The variants of `io::ErrorKind`, as the runtime's `ErrorKind` names them.
const ERROR_KINDS: [&str; 39] = [
    "NotFound",
    "PermissionDenied",
    "ConnectionRefused",
    "ConnectionReset",
    "HostUnreachable",
    "NetworkUnreachable",
    "ConnectionAborted",
    "NotConnected",
    "AddrInUse",
    "AddrNotAvailable",
    "NetworkDown",
    "BrokenPipe",
    "AlreadyExists",
    "WouldBlock",
    "NotADirectory",
    "IsADirectory",
    "DirectoryNotEmpty",
    "ReadOnlyFilesystem",
    "StaleNetworkFileHandle",
    "InvalidInput",
    "InvalidData",
    "TimedOut",
    "WriteZero",
    "StorageFull",
    "NotSeekable",
    "QuotaExceeded",
    "FileTooLarge",
    "ResourceBusy",
    "ExecutableFileBusy",
    "Deadlock",
    "CrossesDevices",
    "TooManyLinks",
    "InvalidFilename",
    "ArgumentListTooLong",
    "Interrupted",
    "Unsupported",
    "UnexpectedEof",
    "OutOfMemory",
    "Other",
];

impl<'a> TsCodegen<'_, 'a> {
    /// The codec of `ty`, the standard library's value `value` at `arguments`, in a message.
    pub(super) fn value_wire(
        &self,
        value: Value,
        ty: &Type,
        arguments: &[Type],
        proofs: &[Proof],
        span: SpanId,
    ) -> JsExpression<'a> {
        let crossing = Crossing::Message(proofs);
        let part = |index: usize| match arguments.get(index) {
            Some(argument) => self.crossing_wire(argument, crossing, span),
            None => self.uncrossed(span, crossing, "a standard type without its type arguments"),
        };
        let member = |member: IslandMember, parts: Vec<JsExpression<'a>>| {
            self.js.call(self.island_member(member), parts)
        };
        let constant = |member: IslandMember| self.island_member(member);
        let integer = |integer: IntType| self.crossing_wire(&Type::Int(integer), crossing, span);
        match value {
            Value::Mutex => member(IslandMember::Mutex, vec![part(0)]),
            Value::RwLock => member(IslandMember::RwLock, vec![part(0)]),
            Value::PoisonError => member(IslandMember::PoisonError, vec![part(0)]),
            Value::TryLockError => member(IslandMember::TryLockError, vec![part(0)]),
            Value::Poll => member(IslandMember::Poll, vec![part(0)]),
            Value::AssertUnwindSafe => member(IslandMember::AssertUnwindSafe, vec![part(0)]),
            Value::MaybeUninit => member(IslandMember::MaybeUninit, vec![part(0)]),
            Value::Atomic => match arguments.first() {
                Some(held) => member(IslandMember::Atomic, vec![part(0), self.atomic_maker(held)]),
                None => self.uncrossed(span, crossing, "an atomic of no type"),
            },
            Value::Instant => constant(IslandMember::Instant),
            Value::SystemTime => constant(IslandMember::SystemTime),
            Value::SystemTimeError => constant(IslandMember::SystemTimeError),
            Value::DefaultHasher => constant(IslandMember::DefaultHasher),
            Value::BorrowError => constant(IslandMember::BorrowError),
            Value::BorrowMutError => constant(IslandMember::BorrowMutError),
            Value::AccessError => constant(IslandMember::AccessError),
            Value::TryFromCharError => constant(IslandMember::TryFromCharError),
            Value::CharTryFromError => constant(IslandMember::CharTryFromError),
            Value::TryFromSliceError => constant(IslandMember::TryFromSliceError),
            Value::Discriminant => constant(IslandMember::Discriminant),
            Value::ParseBoolError => constant(IslandMember::ParseBoolError),
            Value::ParseIntError => constant(IslandMember::ParseIntError),
            Value::TryFromIntError => constant(IslandMember::TryFromIntError),
            Value::ParseFloatError => constant(IslandMember::ParseFloatError),
            Value::ParseCharError => constant(IslandMember::ParseCharError),
            Value::DecodeUtf16Error => constant(IslandMember::DecodeUtf16Error),
            Value::Utf8Chunk => constant(IslandMember::Utf8Chunk),
            Value::PathBytes => constant(IslandMember::OsBytes),
            Value::PathComponent => constant(IslandMember::PathComponent),
            Value::PathPrefix => constant(IslandMember::PathPrefix),
            Value::PrefixComponent => constant(IslandMember::PrefixComponent),
            Value::StripPrefixError => constant(IslandMember::StripPrefixError),
            Value::VarError => constant(IslandMember::VarError),
            Value::JoinPathsError => constant(IslandMember::JoinPathsError),
            Value::CBytes => constant(IslandMember::CBytes),
            Value::NulError => constant(IslandMember::NulError),
            Value::FromVecWithNulError => constant(IslandMember::FromVecWithNulError),
            Value::IntoStringError => constant(IslandMember::IntoStringError),
            Value::FromBytesWithNulError => constant(IslandMember::FromBytesWithNulError),
            Value::FromBytesUntilNulError => constant(IslandMember::FromBytesUntilNulError),
            Value::FsOpenOptions => constant(IslandMember::FsOpenOptions),
            Value::FsMetadata => constant(IslandMember::FsMetadata),
            Value::FsFileType => constant(IslandMember::FsFileType),
            Value::FsPermissions => constant(IslandMember::FsPermissions),
            Value::FsDirEntry => constant(IslandMember::FsDirEntry),
            Value::FsDirBuilder => constant(IslandMember::FsDirBuilder),
            Value::FsFileTimes => constant(IslandMember::FsFileTimes),
            Value::NormalizeError => constant(IslandMember::NormalizeError),
            Value::Utf8Error => constant(IslandMember::Utf8Error),
            Value::FromUtf8Error => constant(IslandMember::FromUtf8Error),
            Value::IpAddr => constant(IslandMember::IpAddr),
            Value::Ipv4Addr => constant(IslandMember::Ipv4Addr),
            Value::Ipv6Addr => constant(IslandMember::Ipv6Addr),
            Value::SocketAddr => constant(IslandMember::SocketAddr),
            Value::SocketAddrV4 => constant(IslandMember::SocketAddrV4),
            Value::SocketAddrV6 => constant(IslandMember::SocketAddrV6),
            Value::AddrParseError => constant(IslandMember::AddrParseError),
            Value::TryReserveError => constant(IslandMember::TryReserveError),
            Value::CaseMapping => constant(IslandMember::CaseMapping),
            Value::Assume => constant(IslandMember::Assume),
            Value::Location => constant(IslandMember::Location),
            Value::Layout => constant(IslandMember::Layout),
            Value::Stream => constant(IslandMember::Unit),
            Value::SeekFrom => constant(IslandMember::SeekFrom),
            Value::IoEmpty => constant(IslandMember::IoEmpty),
            Value::IoRepeat => constant(IslandMember::IoRepeat),
            Value::IoSink => constant(IslandMember::IoSink),
            Value::Text => constant(IslandMember::Text),
            Value::ExitCode => integer(IntType::I32),
            Value::MulticastScope => integer(IntType::U8),
            Value::AssertKind => self.named_wire(ty, &["Eq", "Ne", "Match"]),
            Value::Alignment => self.named_wire(ty, &["Left", "Right", "Center"]),
            Value::AtomicOrdering => {
                self.named_wire(ty, &["Relaxed", "Release", "Acquire", "AcqRel", "SeqCst"])
            }
            Value::IoErrorKind => self.named_wire(ty, &ERROR_KINDS),
            Value::IoError => self.js.call(
                self.island_member(IslandMember::IoError),
                [self.named_wire(
                    &Type::Std(StdType::IoErrorKind, Tys::new(Vec::new())),
                    &ERROR_KINDS,
                )],
            ),
        }
    }

    /// `Island.names<T>([..])`: a value held as the name of its variant.
    fn named_wire(&self, ty: &Type, variants: &[&str]) -> JsExpression<'a> {
        let names = self
            .js
            .array(variants.iter().map(|variant| self.js.string(variant)));
        self.js.call_typed(
            self.island_member(IslandMember::Names),
            vec![self.compile_type(ty)],
            [names],
        )
    }

    /// `(value) => Atomic.new(value, <integer>)`: an atomic of `held` made as the program makes
    /// one.
    fn atomic_maker(&self, held: &Type) -> JsExpression<'a> {
        let value = self.names.borrow_mut().fresh("value");
        // An atomic holds an integer or a `bool`: what else it could hold is a pointer, which
        // crosses in no message.
        let made = if let Type::Int(integer) = held {
            self.js.call(
                self.runtime_member(
                    RuntimeValue::Atomic,
                    AtomicMember::of(AtomicMethod::New).as_str(),
                ),
                [
                    self.js.ident(&value),
                    self.runtime(RuntimeValue::of_int(*integer, self.program.integers)),
                ],
            )
        } else {
            self.js.call(
                self.runtime_member(RuntimeValue::Atomic, AtomicMember::NewBool.as_str()),
                [self.js.ident(&value)],
            )
        };
        self.js.arrow_expr(vec![untyped(&value)], made)
    }
}
