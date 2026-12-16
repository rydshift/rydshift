//! What some constructors of the standard library hold: a multicast scope, a float's category,
//! an `io::ErrorKind` and `proc_macro`'s delimiters and spacings, each by its variant's name.

/// The scope of a multicast address: a variant of `net::Ipv6MulticastScope`, each its scope's
/// four bits.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MulticastScope {
    Reserved0,
    InterfaceLocal,
    LinkLocal,
    RealmLocal,
    AdminLocal,
    SiteLocal,
    Unassigned6,
    Unassigned7,
    OrganizationLocal,
    Unassigned9,
    UnassignedA,
    UnassignedB,
    UnassignedC,
    UnassignedD,
    Global,
    ReservedF,
}

impl MulticastScope {
    const ALL: [Self; 16] = [
        Self::Reserved0,
        Self::InterfaceLocal,
        Self::LinkLocal,
        Self::RealmLocal,
        Self::AdminLocal,
        Self::SiteLocal,
        Self::Unassigned6,
        Self::Unassigned7,
        Self::OrganizationLocal,
        Self::Unassigned9,
        Self::UnassignedA,
        Self::UnassignedB,
        Self::UnassignedC,
        Self::UnassignedD,
        Self::Global,
        Self::ReservedF,
    ];

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|scope| scope.name() == name)
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Reserved0 => "Reserved0",
            Self::InterfaceLocal => "InterfaceLocal",
            Self::LinkLocal => "LinkLocal",
            Self::RealmLocal => "RealmLocal",
            Self::AdminLocal => "AdminLocal",
            Self::SiteLocal => "SiteLocal",
            Self::Unassigned6 => "Unassigned6",
            Self::Unassigned7 => "Unassigned7",
            Self::OrganizationLocal => "OrganizationLocal",
            Self::Unassigned9 => "Unassigned9",
            Self::UnassignedA => "UnassignedA",
            Self::UnassignedB => "UnassignedB",
            Self::UnassignedC => "UnassignedC",
            Self::UnassignedD => "UnassignedD",
            Self::Global => "Global",
            Self::ReservedF => "ReservedF",
        }
    }

    /// Its discriminant, the scope's four bits.
    pub const fn discriminant(self) -> u8 {
        match self {
            Self::Reserved0 => 0x0,
            Self::InterfaceLocal => 0x1,
            Self::LinkLocal => 0x2,
            Self::RealmLocal => 0x3,
            Self::AdminLocal => 0x4,
            Self::SiteLocal => 0x5,
            Self::Unassigned6 => 0x6,
            Self::Unassigned7 => 0x7,
            Self::OrganizationLocal => 0x8,
            Self::Unassigned9 => 0x9,
            Self::UnassignedA => 0xA,
            Self::UnassignedB => 0xB,
            Self::UnassignedC => 0xC,
            Self::UnassignedD => 0xD,
            Self::Global => 0xE,
            Self::ReservedF => 0xF,
        }
    }
}

/// How a floating-point value is classified.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FpCategory {
    Nan,
    Infinite,
    Zero,
    Subnormal,
    Normal,
}

impl FpCategory {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "Nan" => Self::Nan,
            "Infinite" => Self::Infinite,
            "Zero" => Self::Zero,
            "Subnormal" => Self::Subnormal,
            "Normal" => Self::Normal,
            _ => return None,
        })
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Nan => "Nan",
            Self::Infinite => "Infinite",
            Self::Zero => "Zero",
            Self::Subnormal => "Subnormal",
            Self::Normal => "Normal",
        }
    }
}

/// Why text is no integer: a variant of `num::IntErrorKind`, in the order Rust declares them,
/// which its derived `Hash` writes.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum IntErrorKind {
    Empty,
    InvalidDigit,
    PosOverflow,
    NegOverflow,
    Zero,
    NotAPowerOfTwo,
}

impl IntErrorKind {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "Empty" => Self::Empty,
            "InvalidDigit" => Self::InvalidDigit,
            "PosOverflow" => Self::PosOverflow,
            "NegOverflow" => Self::NegOverflow,
            "Zero" => Self::Zero,
            "NotAPowerOfTwo" => Self::NotAPowerOfTwo,
            _ => return None,
        })
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Empty => "Empty",
            Self::InvalidDigit => "InvalidDigit",
            Self::PosOverflow => "PosOverflow",
            Self::NegOverflow => "NegOverflow",
            Self::Zero => "Zero",
            Self::NotAPowerOfTwo => "NotAPowerOfTwo",
        }
    }
}

/// A stable kind of I/O error.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum IoErrorKind {
    NotFound,
    PermissionDenied,
    ConnectionRefused,
    ConnectionReset,
    HostUnreachable,
    NetworkUnreachable,
    ConnectionAborted,
    NotConnected,
    AddrInUse,
    AddrNotAvailable,
    NetworkDown,
    BrokenPipe,
    AlreadyExists,
    WouldBlock,
    NotADirectory,
    IsADirectory,
    DirectoryNotEmpty,
    ReadOnlyFilesystem,
    StaleNetworkFileHandle,
    InvalidInput,
    InvalidData,
    TimedOut,
    WriteZero,
    StorageFull,
    NotSeekable,
    QuotaExceeded,
    FileTooLarge,
    ResourceBusy,
    ExecutableFileBusy,
    Deadlock,
    CrossesDevices,
    TooManyLinks,
    InvalidFilename,
    ArgumentListTooLong,
    Interrupted,
    Unsupported,
    UnexpectedEof,
    OutOfMemory,
    Other,
}

impl IoErrorKind {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "NotFound" => Self::NotFound,
            "PermissionDenied" => Self::PermissionDenied,
            "ConnectionRefused" => Self::ConnectionRefused,
            "ConnectionReset" => Self::ConnectionReset,
            "HostUnreachable" => Self::HostUnreachable,
            "NetworkUnreachable" => Self::NetworkUnreachable,
            "ConnectionAborted" => Self::ConnectionAborted,
            "NotConnected" => Self::NotConnected,
            "AddrInUse" => Self::AddrInUse,
            "AddrNotAvailable" => Self::AddrNotAvailable,
            "NetworkDown" => Self::NetworkDown,
            "BrokenPipe" => Self::BrokenPipe,
            "AlreadyExists" => Self::AlreadyExists,
            "WouldBlock" => Self::WouldBlock,
            "NotADirectory" => Self::NotADirectory,
            "IsADirectory" => Self::IsADirectory,
            "DirectoryNotEmpty" => Self::DirectoryNotEmpty,
            "ReadOnlyFilesystem" => Self::ReadOnlyFilesystem,
            "StaleNetworkFileHandle" => Self::StaleNetworkFileHandle,
            "InvalidInput" => Self::InvalidInput,
            "InvalidData" => Self::InvalidData,
            "TimedOut" => Self::TimedOut,
            "WriteZero" => Self::WriteZero,
            "StorageFull" => Self::StorageFull,
            "NotSeekable" => Self::NotSeekable,
            "QuotaExceeded" => Self::QuotaExceeded,
            "FileTooLarge" => Self::FileTooLarge,
            "ResourceBusy" => Self::ResourceBusy,
            "ExecutableFileBusy" => Self::ExecutableFileBusy,
            "Deadlock" => Self::Deadlock,
            "CrossesDevices" => Self::CrossesDevices,
            "TooManyLinks" => Self::TooManyLinks,
            "InvalidFilename" => Self::InvalidFilename,
            "ArgumentListTooLong" => Self::ArgumentListTooLong,
            "Interrupted" => Self::Interrupted,
            "Unsupported" => Self::Unsupported,
            "UnexpectedEof" => Self::UnexpectedEof,
            "OutOfMemory" => Self::OutOfMemory,
            "Other" => Self::Other,
            _ => return None,
        })
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::NotFound => "NotFound",
            Self::PermissionDenied => "PermissionDenied",
            Self::ConnectionRefused => "ConnectionRefused",
            Self::ConnectionReset => "ConnectionReset",
            Self::HostUnreachable => "HostUnreachable",
            Self::NetworkUnreachable => "NetworkUnreachable",
            Self::ConnectionAborted => "ConnectionAborted",
            Self::NotConnected => "NotConnected",
            Self::AddrInUse => "AddrInUse",
            Self::AddrNotAvailable => "AddrNotAvailable",
            Self::NetworkDown => "NetworkDown",
            Self::BrokenPipe => "BrokenPipe",
            Self::AlreadyExists => "AlreadyExists",
            Self::WouldBlock => "WouldBlock",
            Self::NotADirectory => "NotADirectory",
            Self::IsADirectory => "IsADirectory",
            Self::DirectoryNotEmpty => "DirectoryNotEmpty",
            Self::ReadOnlyFilesystem => "ReadOnlyFilesystem",
            Self::StaleNetworkFileHandle => "StaleNetworkFileHandle",
            Self::InvalidInput => "InvalidInput",
            Self::InvalidData => "InvalidData",
            Self::TimedOut => "TimedOut",
            Self::WriteZero => "WriteZero",
            Self::StorageFull => "StorageFull",
            Self::NotSeekable => "NotSeekable",
            Self::QuotaExceeded => "QuotaExceeded",
            Self::FileTooLarge => "FileTooLarge",
            Self::ResourceBusy => "ResourceBusy",
            Self::ExecutableFileBusy => "ExecutableFileBusy",
            Self::Deadlock => "Deadlock",
            Self::CrossesDevices => "CrossesDevices",
            Self::TooManyLinks => "TooManyLinks",
            Self::InvalidFilename => "InvalidFilename",
            Self::ArgumentListTooLong => "ArgumentListTooLong",
            Self::Interrupted => "Interrupted",
            Self::Unsupported => "Unsupported",
            Self::UnexpectedEof => "UnexpectedEof",
            Self::OutOfMemory => "OutOfMemory",
            Self::Other => "Other",
        }
    }
}

/// A variant of `proc_macro::Delimiter`, held by its name.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Delimiter {
    Parenthesis,
    Brace,
    Bracket,
    None,
}

impl Delimiter {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "Parenthesis" => Self::Parenthesis,
            "Brace" => Self::Brace,
            "Bracket" => Self::Bracket,
            "None" => Self::None,
            _ => return Option::None,
        })
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Parenthesis => "Parenthesis",
            Self::Brace => "Brace",
            Self::Bracket => "Bracket",
            Self::None => "None",
        }
    }
}

/// A variant of `proc_macro::Spacing`, held by its name.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Spacing {
    Joint,
    Alone,
}

impl Spacing {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "Joint" => Self::Joint,
            "Alone" => Self::Alone,
            _ => return None,
        })
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Joint => "Joint",
            Self::Alone => "Alone",
        }
    }
}
