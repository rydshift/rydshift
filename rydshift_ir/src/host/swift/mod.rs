//! Apple's bindings: the items a crate declares with `#[rydshift_tool::apple(..)]`, which Swift
//! code calls as Swift calls them. Names are Swift's: a type by its module and the names in it
//! (`Foundation.NSString`), a member by its base name, its labels apart.

pub mod conformance;
pub mod isolation;

use super::CallbackKind;
use crate::strategies;
use crate::symbol::SymbolId;
use crate::types::Type;

strategies! {
    /// One of Apple's platforms, which a build is for.
    #[derive(Default)]
    pub ApplePlatform {
        #[default]
        Macos => "macos";
        Ios => "ios";
        Catalyst => "maccatalyst";
    }
}

impl ApplePlatform {
    /// What a diagnostic calls the platform.
    pub const fn described(self) -> &'static str {
        match self {
            Self::Macos => "macOS",
            Self::Ios => "iOS",
            Self::Catalyst => "Mac Catalyst",
        }
    }

    /// What Swift's `#available` and an attribute name the platform by.
    pub const fn swift_name(self) -> &'static str {
        match self {
            Self::Macos => "macOS",
            Self::Ios => "iOS",
            Self::Catalyst => "macCatalyst",
        }
    }

    /// The oldest version of it the runtime supports, which a build is for unless it says.
    pub const fn baseline(self) -> Version {
        match self {
            Self::Macos => Version {
                major: 15,
                minor: 0,
            },
            Self::Ios | Self::Catalyst => Version {
                major: 18,
                minor: 0,
            },
        }
    }

    /// Whether the platform has the framework `module`: AppKit is the Mac's own, and UIKit is
    /// iOS's, which Mac Catalyst runs on the Mac.
    pub fn has(self, module: &str) -> bool {
        match (self, module) {
            (Self::Ios | Self::Catalyst, "AppKit") | (Self::Macos, "UIKit") => false,
            (Self::Macos | Self::Ios | Self::Catalyst, _) => true,
        }
    }
}

/// A version of one of Apple's platforms: `26.0`.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug,
)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
}

impl Version {
    /// `26` or `26.0`.
    pub fn parse(text: &str) -> Option<Version> {
        let (major, minor) = text.split_once('.').unwrap_or((text, "0"));
        Some(Version {
            major: major.parse().ok()?,
            minor: minor.parse().ok()?,
        })
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}.{}", self.major, self.minor)
    }
}

/// Since when one platform has something.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Since {
    /// Since before the oldest version the runtime supports.
    Always,
    Version(Version),
    /// The platform does not have it.
    Never,
}

/// Since when each of Apple's platforms has something: a type, a member, or what a token proves.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Availability {
    pub macos: Since,
    pub ios: Since,
    pub catalyst: Since,
}

impl Availability {
    /// What every platform has always had.
    pub const ALWAYS: Availability = Availability {
        macos: Since::Always,
        ios: Since::Always,
        catalyst: Since::Always,
    };

    pub const fn on(self, platform: ApplePlatform) -> Since {
        match platform {
            ApplePlatform::Macos => self.macos,
            ApplePlatform::Ios => self.ios,
            ApplePlatform::Catalyst => self.catalyst,
        }
    }

    /// `macOS 26.0, iOS 26.0`, as an attribute writes it: each platform named has it since its
    /// version, and each not named does not have it.
    pub fn parse(text: &str) -> Option<Availability> {
        let mut availability = Availability {
            macos: Since::Never,
            ios: Since::Never,
            catalyst: Since::Never,
        };
        for part in text.split(',') {
            let (name, version) = part.trim().split_once(' ')?;
            let platform = ApplePlatform::ALL
                .iter()
                .copied()
                .find(|platform| platform.swift_name() == name)?;
            let since = Since::Version(Version::parse(version.trim())?);
            let slot = match platform {
                ApplePlatform::Macos => &mut availability.macos,
                ApplePlatform::Ios => &mut availability.ios,
                ApplePlatform::Catalyst => &mut availability.catalyst,
            };
            if *slot != Since::Never {
                return None;
            }
            *slot = since;
        }
        Some(availability)
    }

    /// Whether what this proves is there wherever what `other` needs is, and since then.
    pub fn covers(self, other: Availability) -> bool {
        ApplePlatform::ALL
            .iter()
            .all(|platform| match (self.on(*platform), other.on(*platform)) {
                (_, Since::Always | Since::Never) => true,
                (_, Since::Version(needed)) if needed <= platform.baseline() => true,
                (Since::Version(proved), Since::Version(needed)) => proved >= needed,
                (Since::Always | Since::Never, Since::Version(_)) => false,
            })
    }

    /// Whether something with this availability is newer, on some platform, than the oldest
    /// version the runtime supports, so that only a proof of it reaches it.
    pub fn needs_proof(self) -> bool {
        ApplePlatform::ALL.iter().any(|platform| {
            matches!(self.on(*platform), Since::Version(version) if version > platform.baseline())
        })
    }
}

/// A type of a framework, by its module and its name in it: `Foundation.NSString`.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct SwiftPath {
    pub module: String,
    pub names: Vec<String>,
}

impl SwiftPath {
    /// `Module.Name`, as an attribute writes it: a module and one or more names.
    pub fn parse(text: &str) -> Option<SwiftPath> {
        let mut parts = text.split('.');
        let module = parts.next().filter(|part| is_identifier(part))?;
        let names: Vec<String> = parts.map(str::to_owned).collect();
        if names.is_empty() || !names.iter().all(|name| is_identifier(name)) {
            return None;
        }
        Some(SwiftPath {
            module: module.to_owned(),
            names,
        })
    }

    /// The path as Swift writes it.
    pub fn written(&self) -> String {
        std::iter::once(self.module.as_str())
            .chain(self.names.iter().map(String::as_str))
            .collect::<Vec<_>>()
            .join(".")
    }
}

/// Whether `text` is a Swift identifier of the names a framework declares.
pub fn is_identifier(text: &str) -> bool {
    let mut characters = text.chars();
    characters
        .next()
        .is_some_and(|first| first == '_' || first.is_ascii_alphabetic())
        && characters.all(|rest| rest == '_' || rest.is_ascii_alphanumeric())
}

/// Where code runs: on the main actor, as most of AppKit, UIKit and SwiftUI must, or on any
/// thread.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Isolation {
    Nonisolated,
    MainActor,
}

/// A type of Apple's platforms.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub enum SwiftHostType {
    /// A class of a framework: a value is a reference to one object.
    Class {
        path: SwiftPath,
        isolation: Isolation,
        availability: Availability,
    },
    /// A value of any class that conforms to a protocol of a framework: `any AppKit.NSWindowDelegate`,
    /// a reference to one object.
    Existential {
        path: SwiftPath,
        isolation: Isolation,
        availability: Availability,
    },
    /// A structure or an enum of a framework, at the type arguments of the struct that stands for
    /// it, one for each of its generic parameters: a value is a copy.
    Structure {
        path: SwiftPath,
        availability: Availability,
        arguments: Vec<Type>,
        /// For each argument, what a builder makes of it where its parameter is bounded by a
        /// protocol with builders: `VStack<(A, B)>` is `VStack<TupleView<(A, B)>>`.
        built: Vec<Option<conformance::BuilderTypes>>,
    },
    /// What a binding that throws throws: `any Swift.Error`.
    Error,
    /// The runtime's proof that the program runs on one of Apple's platforms, which a binding
    /// that reaches the platform through nothing else takes.
    Platform,
    /// The runtime's proof that the code holding it runs on the main thread.
    MainThread,
    /// The runtime's proof that what has this availability is there where the program runs.
    Available(Availability),
    /// A value of a type only the platform knows, which is each protocol here: `some View` of
    /// what SwiftUI gives, and of what Rust gives back as `impl View`.
    Opaque { protocols: Vec<SwiftPath> },
    /// What an operation Swift awaits gives, as a Rust future: the runtime's `Future` of it, which
    /// starts the operation as a task of the main actor's on its first poll and cancels it where it
    /// is dropped first.
    Pending { output: Type },
}

impl SwiftHostType {
    /// The module the type is declared in, which a file naming it imports: a framework's, or
    /// none for one the runtime declares.
    pub fn framework(&self) -> Option<&str> {
        match self {
            Self::Class { path, .. }
            | Self::Existential { path, .. }
            | Self::Structure { path, .. } => Some(&path.module),
            Self::Error
            | Self::Platform
            | Self::MainThread
            | Self::Available(_)
            | Self::Opaque { .. }
            | Self::Pending { .. } => None,
        }
    }
}

/// A call of an Apple binding: the operation, what each of the binding's parameters is to it,
/// and how what it gives becomes the binding's value.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct SwiftCall {
    pub operation: SwiftOperation,
    /// One for each parameter of the binding, in its order.
    pub operands: Vec<Operand>,
    pub output: Conversion,
    pub isolation: Isolation,
    /// Since when each platform has the operation.
    pub availability: Availability,
    /// The module that declares the operation, where it is not the module of its type: Swift
    /// finds a member only where its file imports the module that declares it.
    pub module: Option<String>,
    pub completion: Completion,
}

/// How an operation gives what it gives.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Completion {
    /// The call gives it.
    Returned,
    /// Swift awaits it: the binding gives a `Pending` of it, whose first poll starts the call.
    Awaited,
}

/// What a parameter of a binding is to its operation.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum Operand {
    /// The value the operation is on.
    Receiver(Conversion),
    /// An argument, by the label Swift calls it with: `None` for `_`.
    Argument {
        label: Option<String>,
        conversion: Conversion,
    },
    /// A proof rustc checks the caller has, which nothing on the platform takes.
    Token,
    /// The value of the crate's that conforms to a protocol: what an adapter holds, and what a
    /// requirement is a method of.
    Conformer,
}

/// Whether an operation reads a property or a subscript, or writes it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Access {
    Get,
    Set,
}

/// What a binding does on the platform.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum SwiftOperation {
    /// `Owner(label: ..)`: a value of the type, or `nil` of a failable one.
    Initializer(SwiftPath),
    /// `receiver.name(label: ..)`.
    Method(String),
    /// `Owner.name(label: ..)`.
    StaticMethod { owner: SwiftPath, name: String },
    /// `Conformer.name(label: ..)`: a static method of a protocol a type conforms to itself, of
    /// the type the call is of, its first type argument.
    ConformerStatic(String),
    /// `Module.name(label: ..)`: a function of a module.
    Function { module: String, name: String },
    /// `receiver.name`, or `receiver.name = value`.
    Property { name: String, access: Access },
    /// `Owner.name`, or `Owner.name = value`.
    StaticProperty {
        owner: SwiftPath,
        name: String,
        access: Access,
    },
    /// `receiver[label: ..]`, or `receiver[label: ..] = value`.
    Subscript(Access),
    /// The receiver as a class it inherits from: the same object.
    Upcast(SwiftPath),
    /// The receiver as a class that inherits from its own: `Some` of the same object where it
    /// is of that class.
    Downcast(SwiftPath),
    /// Whether two handles are the same object: `===`.
    Identical,
    /// The handle again: a clone of a handle to an object is the same object, and a clone of a
    /// structure is a copy, as Swift copies it.
    Identity,
    /// Whether the code runs where a proof holds: the proof if so.
    Detect(Detection),
    /// An adapter of the value handed: an object conforming to the protocol at the path, which
    /// holds the value and calls its impl's methods for the requirements the impl writes. The
    /// call's proof selects the impl.
    Adapt(SwiftPath),
}

/// What a detection proves.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Detection {
    /// That the program runs on one of Apple's platforms, which a translation always does.
    Platform,
    /// That the code runs on the main thread: `Thread.isMainThread`.
    MainThread,
    /// That the platform the program runs on has what has this availability: `#available`.
    Available(Availability),
}

/// How a value crosses between its Rust representation and Swift's. As an operand it is
/// converted to Swift's; as an output, from it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum Conversion {
    /// The representation is Swift's own: a handle, `bool`, an integer or a float as wide as
    /// Swift's type of it.
    Same,
    /// A Rust `char` as Swift's `Character`, containing exactly one Unicode scalar.
    Char,
    /// `()`: Swift's `Void`.
    Unit,
    /// `usize` as Swift's `Int`, which a framework counts in: a count past `Int.max` handed to
    /// the platform, or a negative one it gives, panics.
    Count,
    /// Text: `&str` or `String`, Swift's `String`, copied each way.
    Text,
    /// `f64` as CoreGraphics' `CGFloat`, where Swift does not convert one itself: inside an
    /// optional or an array.
    Measure,
    /// `Option<T>`: Swift's optional.
    Optional(Box<Conversion>),
    /// `Vec<T>` or `&[T]`: a Swift array, copied each way.
    Sequence(Box<Conversion>),
    /// Bytes: `Vec<u8>` or `&[u8]`, Foundation's `Data`, copied each way.
    Data,
    /// A struct of the crate whose one field is the raw value of a type of Swift's.
    Raw {
        adt: SymbolId,
        platform: SwiftPath,
        kind: RawKind,
    },
    /// A fieldless enum of the crate, each variant a case of an enum of Swift's.
    Cases {
        adt: SymbolId,
        platform: SwiftPath,
        /// Each variant's case, in the enum's order.
        cases: Vec<String>,
    },
    /// A struct of the crate whose fields are the members of a structure of Swift's, made by
    /// its memberwise initializer.
    Record {
        adt: SymbolId,
        platform: SwiftPath,
        members: Vec<RecordMember>,
    },
    /// A tuple of two or more parts: Swift's tuple of what each part crosses as.
    Tuple(Vec<Conversion>),
    /// `Result<T, Error>` of a binding that throws: what it gives, or what it threw.
    Throws(Box<Conversion>),
    /// Content a result builder takes, of a type a protocol with builders bounds: handed as a
    /// closure that gives it as the builder makes it of Rust's tuples and `()`, once Rust made it.
    Built(conformance::BuilderTypes),
    /// A Rust future, of a type parameter `Future` bounds: handed as the runtime's future of what
    /// it gives, which drops it once it is ready.
    Future,
    /// A closure the platform calls, `Box<dyn FnMut(A) -> R>`: how each argument comes to Rust
    /// and what it gives goes back, and when the platform calls it.
    Callback {
        kind: CallbackKind,
        delivery: Delivery,
        arguments: Vec<Conversion>,
        output: Box<Conversion>,
    },
}

/// When the platform calls a closure a binding hands it, which Swift's type of the closure says.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Delivery {
    /// During the call, and not after: a closure that does not escape.
    During,
    /// Later, on the main thread the binding was called on: a closure that escapes and is not
    /// `Sendable`, which Swift calls where it was handed from.
    Main,
    /// Later, on whatever thread the platform likes: a `Sendable` closure, whose call hops to
    /// the main thread before Rust runs, in the order the platform made them.
    Hopped,
}

impl Delivery {
    /// The delivery an attribute names: `during`, `main` or `hopped`.
    pub fn parse(text: &str) -> Option<Delivery> {
        match text {
            "during" => Some(Delivery::During),
            "main" => Some(Delivery::Main),
            "hopped" => Some(Delivery::Hopped),
            _ => None,
        }
    }
}

/// How a raw value makes a value of the type it is of.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RawKind {
    /// A set of options, which every raw value makes.
    Options,
    /// An enum, which a raw value it has no case of makes nothing of: handing one over panics.
    Enumeration,
}

/// A member of a record: the struct's field and the structure's name for it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct RecordMember {
    pub field: usize,
    pub name: String,
    pub conversion: Conversion,
}

#[cfg(test)]
mod tests;
