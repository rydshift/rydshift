//! The constructors of the standard library's types that the IR builds and matches by name.

use super::format::Align;
use super::std_item::c_str::CStrType;
use super::std_item::collection::CollectionKind;
use super::std_item::env::EnvType;
use super::std_item::fs::FsType;
use super::std_item::path::PathType;
use super::std_item::proc_macro::ProcMacroType;
use super::std_item::process::ProcessType;
use super::std_item::{EntryVariant, StdType};

pub mod kinds;

use kinds::{Delimiter, FpCategory, IntErrorKind, IoErrorKind, MulticastScope, Spacing};

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum StdConstructor {
    OptionNone,
    OptionSome,
    ResultOk,
    ResultErr,
    OrderingLess,
    OrderingEqual,
    OrderingGreater,
    /// A variant of `fmt::Alignment`.
    Alignment(Align),
    AssertEq,
    AssertNe,
    AssertMatch,
    Reverse,
    /// `num::Wrapping(value)`.
    Wrapping,
    /// `num::Saturating(value)`.
    Saturating,
    AssertUnwindSafe,
    /// `mpsc::SendError(value)`, what a send to a closed channel gives back.
    SendError,
    /// `process::Output { status, stdout, stderr }`, its fields in that order, or
    /// `process::Child { stdin, stdout, stderr, .. }`, which only a pattern names.
    Process(ProcessType),
    RangeFull,
    PhantomData,
    /// `fmt::Error`.
    FmtError,
    /// A variant of a standard enum the runtime holds as a tagged object.
    Tagged(TaggedVariant),
    /// `Entry::Occupied` of a map's entry: the entry itself, which holds a pair.
    EntryOccupied(CollectionKind),
    /// `Entry::Vacant`: the entry itself, which holds the key it was made with.
    EntryVacant(CollectionKind),
    /// A variant of `sync::atomic::Ordering`.
    AtomicOrdering(MemoryOrdering),
    /// A variant of `io::ErrorKind`, held by its name.
    IoErrorKind(IoErrorKind),
    /// A variant of `num::FpCategory`, held by its name.
    FpCategory(FpCategory),
    /// A variant of `num::IntErrorKind`, held by its name.
    IntErrorKind(IntErrorKind),
    /// A variant of `net::Ipv6MulticastScope`, held by its discriminant.
    MulticastScope(MulticastScope),
    /// A variant of `proc_macro::Delimiter` and of `proc_macro::Spacing`, held by its name.
    Delimiter(Delimiter),
    Spacing(Spacing),
}

/// How an atomic access is ordered among the others: a variant of `sync::atomic::Ordering`.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MemoryOrdering {
    Relaxed,
    Release,
    Acquire,
    AcqRel,
    SeqCst,
}

impl StdConstructor {
    pub fn parse(ty: StdType, variant: &str) -> Option<Self> {
        if ty == StdType::Option {
            return match variant {
                "None" => Some(Self::OptionNone),
                "Some" => Some(Self::OptionSome),
                _ => None,
            };
        }
        if ty == StdType::Result {
            return match variant {
                "Ok" => Some(Self::ResultOk),
                "Err" => Some(Self::ResultErr),
                _ => None,
            };
        }
        if ty == StdType::Ordering {
            return match variant {
                "Less" => Some(Self::OrderingLess),
                "Equal" => Some(Self::OrderingEqual),
                "Greater" => Some(Self::OrderingGreater),
                _ => None,
            };
        }
        if ty == StdType::AtomicOrdering {
            return match variant {
                "Relaxed" => Some(Self::AtomicOrdering(MemoryOrdering::Relaxed)),
                "Release" => Some(Self::AtomicOrdering(MemoryOrdering::Release)),
                "Acquire" => Some(Self::AtomicOrdering(MemoryOrdering::Acquire)),
                "AcqRel" => Some(Self::AtomicOrdering(MemoryOrdering::AcqRel)),
                "SeqCst" => Some(Self::AtomicOrdering(MemoryOrdering::SeqCst)),
                _ => None,
            };
        }
        if ty == StdType::IoErrorKind {
            return IoErrorKind::parse(variant).map(Self::IoErrorKind);
        }
        if ty == StdType::FpCategory {
            return FpCategory::parse(variant).map(Self::FpCategory);
        }
        if ty == StdType::IntErrorKind {
            return IntErrorKind::parse(variant).map(Self::IntErrorKind);
        }
        if ty == StdType::ProcMacro(ProcMacroType::Delimiter) {
            return Delimiter::parse(variant).map(Self::Delimiter);
        }
        if ty == StdType::ProcMacro(ProcMacroType::Spacing) {
            return Spacing::parse(variant).map(Self::Spacing);
        }
        if ty == StdType::Ipv6MulticastScope {
            return MulticastScope::parse(variant).map(Self::MulticastScope);
        }
        if ty == StdType::Alignment {
            return match variant {
                "Left" => Some(Self::Alignment(Align::Left)),
                "Right" => Some(Self::Alignment(Align::Right)),
                "Center" => Some(Self::Alignment(Align::Center)),
                _ => None,
            };
        }
        if ty == StdType::AssertKind {
            return match variant {
                "Eq" => Some(Self::AssertEq),
                "Ne" => Some(Self::AssertNe),
                "Match" => Some(Self::AssertMatch),
                _ => None,
            };
        }
        if ty == StdType::Reverse && variant == "Reverse" {
            return Some(Self::Reverse);
        }
        if ty == StdType::Wrapping && variant == "Wrapping" {
            return Some(Self::Wrapping);
        }
        if ty == StdType::Saturating && variant == "Saturating" {
            return Some(Self::Saturating);
        }
        if ty == StdType::AssertUnwindSafe && variant == "AssertUnwindSafe" {
            return Some(Self::AssertUnwindSafe);
        }
        if ty == StdType::SendError && variant == "SendError" {
            return Some(Self::SendError);
        }
        if let StdType::Process(held @ (ProcessType::Output | ProcessType::Child)) = ty {
            return Some(Self::Process(held));
        }
        if ty == StdType::RangeFull && variant == "RangeFull" {
            return Some(Self::RangeFull);
        }
        if ty == StdType::PhantomData && variant == "PhantomData" {
            return Some(Self::PhantomData);
        }
        if ty == StdType::FmtError && variant == "Error" {
            return Some(Self::FmtError);
        }
        let map = match ty {
            StdType::HashEntry(EntryVariant::Entry) => Some(CollectionKind::HashMap),
            StdType::BTreeEntry(EntryVariant::Entry) => Some(CollectionKind::BTreeMap),
            _ => None,
        };
        if let Some(map) = map {
            return match variant {
                "Occupied" => Some(Self::EntryOccupied(map)),
                "Vacant" => Some(Self::EntryVacant(map)),
                _ => None,
            };
        }
        if ty == StdType::Poll {
            return match variant {
                "Ready" => Some(Self::Tagged(TaggedVariant::PollReady)),
                "Pending" => Some(Self::Tagged(TaggedVariant::PollPending)),
                _ => None,
            };
        }
        if ty == StdType::ControlFlow {
            return match variant {
                "Continue" => Some(Self::ResultOk),
                "Break" => Some(Self::ResultErr),
                _ => None,
            };
        }
        if ty == StdType::Cow {
            return match variant {
                "Borrowed" => Some(Self::Tagged(TaggedVariant::CowBorrowed)),
                "Owned" => Some(Self::Tagged(TaggedVariant::CowOwned)),
                _ => None,
            };
        }
        if ty == StdType::Bound {
            return match variant {
                "Included" => Some(Self::Tagged(TaggedVariant::BoundIncluded)),
                "Excluded" => Some(Self::Tagged(TaggedVariant::BoundExcluded)),
                "Unbounded" => Some(Self::Tagged(TaggedVariant::BoundUnbounded)),
                _ => None,
            };
        }
        if ty == StdType::TryLockError {
            return match variant {
                "Poisoned" => Some(Self::Tagged(TaggedVariant::TryLockPoisoned)),
                "WouldBlock" => Some(Self::Tagged(TaggedVariant::TryLockWouldBlock)),
                _ => None,
            };
        }
        if ty == StdType::IpAddr {
            return match variant {
                "V4" => Some(Self::Tagged(TaggedVariant::IpV4)),
                "V6" => Some(Self::Tagged(TaggedVariant::IpV6)),
                _ => None,
            };
        }
        if ty == StdType::SocketAddr {
            return match variant {
                "V4" => Some(Self::Tagged(TaggedVariant::SocketV4)),
                "V6" => Some(Self::Tagged(TaggedVariant::SocketV6)),
                _ => None,
            };
        }
        if ty == StdType::Path(PathType::Component) {
            return match variant {
                "Prefix" => Some(Self::Tagged(TaggedVariant::ComponentPrefix)),
                "RootDir" => Some(Self::Tagged(TaggedVariant::ComponentRootDir)),
                "CurDir" => Some(Self::Tagged(TaggedVariant::ComponentCurDir)),
                "ParentDir" => Some(Self::Tagged(TaggedVariant::ComponentParentDir)),
                "Normal" => Some(Self::Tagged(TaggedVariant::ComponentNormal)),
                _ => None,
            };
        }
        if ty == StdType::Path(PathType::Prefix) {
            return match variant {
                "Verbatim" => Some(Self::Tagged(TaggedVariant::PrefixVerbatim)),
                "VerbatimUNC" => Some(Self::Tagged(TaggedVariant::PrefixVerbatimUnc)),
                "VerbatimDisk" => Some(Self::Tagged(TaggedVariant::PrefixVerbatimDisk)),
                "DeviceNS" => Some(Self::Tagged(TaggedVariant::PrefixDeviceNs)),
                "UNC" => Some(Self::Tagged(TaggedVariant::PrefixUnc)),
                "Disk" => Some(Self::Tagged(TaggedVariant::PrefixDisk)),
                _ => None,
            };
        }
        if ty == StdType::Env(EnvType::VarError) {
            return match variant {
                "NotPresent" => Some(Self::Tagged(TaggedVariant::VarErrorNotPresent)),
                "NotUnicode" => Some(Self::Tagged(TaggedVariant::VarErrorNotUnicode)),
                _ => None,
            };
        }
        if ty == StdType::CStr(CStrType::FromBytesWithNulError) {
            return match variant {
                "InteriorNul" => Some(Self::Tagged(TaggedVariant::FromBytesInteriorNul)),
                "NotNulTerminated" => Some(Self::Tagged(TaggedVariant::FromBytesNotNulTerminated)),
                _ => None,
            };
        }
        if ty == StdType::Fs(FsType::TryLockError) {
            return match variant {
                "Error" => Some(Self::Tagged(TaggedVariant::FsTryLockError)),
                "WouldBlock" => Some(Self::Tagged(TaggedVariant::FsTryLockWouldBlock)),
                _ => None,
            };
        }
        if ty == StdType::SeekFrom {
            return match variant {
                "Start" => Some(Self::Tagged(TaggedVariant::SeekStart)),
                "End" => Some(Self::Tagged(TaggedVariant::SeekEnd)),
                "Current" => Some(Self::Tagged(TaggedVariant::SeekCurrent)),
                _ => None,
            };
        }
        None
    }
}

/// A variant of a standard enum the runtime holds as an object tagged with the variant's name,
/// which holds what the variant holds at `0`.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TaggedVariant {
    PollReady,
    PollPending,
    BoundIncluded,
    BoundExcluded,
    BoundUnbounded,
    CowBorrowed,
    CowOwned,
    TryLockPoisoned,
    TryLockWouldBlock,
    IpV4,
    IpV6,
    SocketV4,
    SocketV6,
    SeekStart,
    SeekEnd,
    SeekCurrent,
    /// A variant of `path::Component`, and of `path::Prefix`, whose `UNC` and `VerbatimUNC`
    /// hold two values, at `0` and `1`.
    ComponentPrefix,
    ComponentRootDir,
    ComponentCurDir,
    ComponentParentDir,
    ComponentNormal,
    PrefixVerbatim,
    PrefixVerbatimUnc,
    PrefixVerbatimDisk,
    PrefixDeviceNs,
    PrefixUnc,
    PrefixDisk,
    /// A variant of `env::VarError`: no such variable, or the value that is not UTF-8.
    VarErrorNotPresent,
    VarErrorNotUnicode,
    /// A variant of `fs::TryLockError`: the `io::Error` a lock failed with, or a lock another
    /// holds.
    FsTryLockError,
    FsTryLockWouldBlock,
    /// A variant of `ffi::FromBytesWithNulError`: the position of an interior nul, or none at
    /// the end.
    FromBytesInteriorNul,
    FromBytesNotNulTerminated,
}

impl TaggedVariant {
    /// The name the runtime tags a value of the variant with.
    pub const fn tag(self) -> &'static str {
        match self {
            Self::PollReady => "Ready",
            Self::PollPending => "Pending",
            Self::BoundIncluded => "Included",
            Self::BoundExcluded => "Excluded",
            Self::BoundUnbounded => "Unbounded",
            Self::CowBorrowed => "Borrowed",
            Self::CowOwned => "Owned",
            Self::TryLockPoisoned => "Poisoned",
            Self::TryLockWouldBlock => "WouldBlock",
            Self::IpV4 => "V4",
            Self::IpV6 => "V6",
            Self::SocketV4 => "V4",
            Self::SocketV6 => "V6",
            Self::SeekStart => "Start",
            Self::SeekEnd => "End",
            Self::SeekCurrent => "Current",
            Self::ComponentPrefix => "Prefix",
            Self::ComponentRootDir => "RootDir",
            Self::ComponentCurDir => "CurDir",
            Self::ComponentParentDir => "ParentDir",
            Self::ComponentNormal => "Normal",
            Self::PrefixVerbatim => "Verbatim",
            Self::PrefixVerbatimUnc => "VerbatimUNC",
            Self::PrefixVerbatimDisk => "VerbatimDisk",
            Self::PrefixDeviceNs => "DeviceNS",
            Self::PrefixUnc => "UNC",
            Self::PrefixDisk => "Disk",
            Self::VarErrorNotPresent => "NotPresent",
            Self::VarErrorNotUnicode => "NotUnicode",
            Self::FsTryLockError => "Error",
            Self::FsTryLockWouldBlock => "WouldBlock",
            Self::FromBytesInteriorNul => "InteriorNul",
            Self::FromBytesNotNulTerminated => "NotNulTerminated",
        }
    }

    /// Whether the variant holds a value.
    pub const fn holds(self) -> bool {
        self.fields() > 0
    }

    /// How many values the variant holds, at `0` and on.
    pub const fn fields(self) -> usize {
        match self {
            Self::IpV4
            | Self::IpV6
            | Self::SocketV4
            | Self::SocketV6
            | Self::PollReady
            | Self::BoundIncluded
            | Self::BoundExcluded
            | Self::CowBorrowed
            | Self::CowOwned
            | Self::TryLockPoisoned
            | Self::SeekStart
            | Self::SeekEnd
            | Self::SeekCurrent
            | Self::ComponentPrefix
            | Self::ComponentNormal
            | Self::PrefixVerbatim
            | Self::PrefixVerbatimDisk
            | Self::PrefixDeviceNs
            | Self::PrefixDisk
            | Self::VarErrorNotUnicode
            | Self::FsTryLockError
            | Self::FromBytesInteriorNul => 1,
            Self::PrefixVerbatimUnc | Self::PrefixUnc => 2,
            Self::PollPending
            | Self::BoundUnbounded
            | Self::TryLockWouldBlock
            | Self::ComponentRootDir
            | Self::ComponentCurDir
            | Self::ComponentParentDir
            | Self::VarErrorNotPresent
            | Self::FsTryLockWouldBlock
            | Self::FromBytesNotNulTerminated => 0,
        }
    }

    /// The variants of `ty` that hold a value it drops, where its values are tagged: a `Cow`
    /// drops what it owns and not what it borrows.
    pub fn holding(ty: StdType) -> &'static [Self] {
        if ty == StdType::Poll {
            &[Self::PollReady]
        } else if ty == StdType::Bound {
            &[Self::BoundIncluded, Self::BoundExcluded]
        } else if ty == StdType::Cow {
            &[Self::CowOwned]
        } else {
            &[]
        }
    }

    /// Which of the type arguments of `ty` is the type of the value it drops: the owned type of
    /// a `Cow`, the first of any other.
    pub fn held_argument(ty: StdType) -> usize {
        usize::from(ty == StdType::Cow)
    }
}

#[cfg(test)]
mod tests {
    use super::{MemoryOrdering, StdConstructor, TaggedVariant};
    use crate::std_item::StdType;
    use crate::std_item::fs::FsType;

    #[test]
    fn an_atomic_ordering_is_known_by_its_variant() {
        assert_eq!(
            StdConstructor::parse(StdType::AtomicOrdering, "SeqCst"),
            Some(StdConstructor::AtomicOrdering(MemoryOrdering::SeqCst))
        );
        assert_eq!(StdConstructor::parse(StdType::Ordering, "Relaxed"), None);
        assert_eq!(StdConstructor::parse(StdType::AtomicOrdering, "Less"), None);
    }

    #[test]
    fn a_try_lock_error_is_known_by_its_variant() {
        assert_eq!(
            StdConstructor::parse(StdType::TryLockError, "Poisoned"),
            Some(StdConstructor::Tagged(TaggedVariant::TryLockPoisoned))
        );
        assert_eq!(
            StdConstructor::parse(StdType::TryLockError, "WouldBlock"),
            Some(StdConstructor::Tagged(TaggedVariant::TryLockWouldBlock))
        );
        assert_eq!(
            StdConstructor::parse(StdType::Fs(FsType::TryLockError), "WouldBlock"),
            Some(StdConstructor::Tagged(TaggedVariant::FsTryLockWouldBlock))
        );
        assert_eq!(
            StdConstructor::parse(StdType::Fs(FsType::TryLockError), "Poisoned"),
            None
        );
    }
}
