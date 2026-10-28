//! Apple's bindings: the items a crate declares with `#[rydshift_tool::apple(..)]`, which Swift
//! code calls as Swift calls them. Names are Swift's: a type by its module and the names in it
//! (`Foundation.NSString`), a member by its base name, its labels apart.

use crate::symbol::SymbolId;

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
    },
    /// A structure or an enum of a framework: a value is a copy.
    Structure(SwiftPath),
    /// What a binding that throws throws: `any Swift.Error`.
    Error,
    /// The runtime's proof that the program runs on one of Apple's platforms, which a binding
    /// that reaches the platform through nothing else takes.
    Platform,
    /// The runtime's proof that the code holding it runs on the main thread.
    MainThread,
}

impl SwiftHostType {
    /// The module the type is declared in, which a file naming it imports: a framework's, or
    /// none for one the runtime declares.
    pub fn framework(&self) -> Option<&str> {
        match self {
            Self::Class { path, .. } | Self::Structure(path) => Some(&path.module),
            Self::Error | Self::Platform | Self::MainThread => None,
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
}

/// What a detection proves.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Detection {
    /// That the program runs on one of Apple's platforms, which a translation always does.
    Platform,
    /// That the code runs on the main thread: `Thread.isMainThread`.
    MainThread,
}

/// How a value crosses between its Rust representation and Swift's. As an operand it is
/// converted to Swift's; as an output, from it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum Conversion {
    /// The representation is Swift's own: a handle, `bool`, an integer or a float as wide as
    /// Swift's type of it.
    Same,
    /// `()`: Swift's `Void`.
    Unit,
    /// `usize` as Swift's `Int`, which a framework counts in: a count past `Int.max` handed to
    /// the platform, or a negative one it gives, panics.
    Count,
    /// Text: `&str` or `String`, Swift's `String`, copied each way.
    Text,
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
    /// `Result<T, Error>` of a binding that throws: what it gives, or what it threw.
    Throws(Box<Conversion>),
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
