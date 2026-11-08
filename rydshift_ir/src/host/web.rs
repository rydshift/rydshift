//! The web's bindings: the items a crate declares with `#[rydshift_tool::web(..)]`. A call names
//! the operation on the platform's object and how each value crosses between Rust's
//! representation and the platform's.

use super::{CallbackKind, TokenShape};
use crate::symbol::SymbolId;
use crate::types::Type;

/// A call of a web binding: the operation, how each operand is handed to the platform, and how
/// what the platform gives back becomes the Rust value the binding returns.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct WebCall {
    pub operation: WebOperation,
    /// One for each operand, the receiver first where the operation has one.
    pub operands: Vec<Conversion>,
    /// The last operand is a slice whose elements are handed as separate arguments.
    pub variadic: bool,
    pub output: Conversion,
}

/// What a binding does on the platform. Names are the platform's own: an interface, a member, a
/// global.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum WebOperation {
    /// `receiver.name(operands)`.
    Method(String),
    /// `receiver.name`.
    Getter(String),
    /// `receiver.name = operand`.
    Setter(String),
    /// `scope.Interface.name(operands)`: a static operation of the scope it runs in, the
    /// first operand.
    StaticMethod { interface: String, member: String },
    /// `scope.Interface.name`.
    StaticGetter { interface: String, member: String },
    /// `new scope.Interface(operands)`: an object of the scope's realm.
    Constructor(String),
    /// A global of the platform: `window`, absent where the platform has no such global.
    Global(String),
    /// A function of a namespace object of the scope: `scope.console.log(operands)`.
    Namespace { namespace: String, member: String },
    /// The receiver as an interface it inherits from: the same object.
    Upcast,
    /// Whether the receiver is an object of the interface: `Some` of it if so.
    InstanceOf(String),
    /// Whether two handles are the same object.
    Same,
    /// The handle again: a clone of a handle is the same object.
    Identity,
    /// Whether the scope has a feature: the token for it if so.
    Detect(Detection),
    /// What the runtime provides to stand between Rust and the platform.
    Runtime(RuntimeOperation),
}

/// How a feature is detected.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum Detection {
    /// A global of the platform: an interface or a namespace.
    Global(String),
    /// A member of an interface's objects: `"share" in Navigator.prototype`.
    Member { interface: String, member: String },
    /// A static member of an interface: `"supports" in CSS`.
    StaticMember { interface: String, member: String },
    /// A member of a dictionary operations read, or a value of an enumeration they take: each
    /// operation is called and stopped before it runs, and the feature is the scope's where
    /// every one of them reads it.
    Arguments(Vec<ArgumentProbe>),
}

/// A call that learns whether an operation reads a member of a dictionary it takes, or takes a
/// value of an enumeration. The platform converts every argument before an operation runs, and
/// reads a dictionary's members in order, inherited ones first and each dictionary's by name:
/// the call is stopped by what it reads after the probed place, so the operation never runs.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ArgumentProbe {
    pub call: ProbedCall,
    /// The arguments before the one probed.
    pub leading: Vec<ProbeValue>,
    /// The members down to the probed one, outermost first. Empty where the probed argument
    /// is the enumeration's value itself.
    pub route: Vec<ProbeLevel>,
    /// The enumeration's value probed, given for the last member. `None` probes the member.
    pub value: Option<String>,
    /// How many arguments follow, each handed what stops the call when it is converted.
    pub trailing: u32,
}

/// What a probe calls.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub enum ProbedCall {
    /// `new scope.Interface(..)`.
    Constructor { interface: String },
    /// `scope.Interface.member(..)`.
    Static { interface: String, member: String },
    /// `object.member(..)`, of the object detection is handed.
    Method { member: String },
}

/// A dictionary on a probe's route: the member it goes on through, and what the members read
/// before it hold. Every member read before it is named, so anything else read is after it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ProbeLevel {
    pub member: String,
    pub before: Vec<(String, ProbeValue)>,
}

/// A value a probe hands that every engine converts without running anything: what an argument
/// or a required member read before the probed place holds.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub enum ProbeValue {
    Undefined,
    Null,
    False,
    Zero,
    Text(String),
    /// An empty array.
    Sequence,
    /// A function that does nothing.
    Function,
    /// An object holding these members.
    Object(Vec<(String, ProbeValue)>),
}

/// What the runtime does for a binding that has no operation of its own on the platform.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RuntimeOperation {
    /// A function the platform can call, made from a Rust closure: the operand after the
    /// scope.
    Callback,
    /// A callback the closure behind it was dropped from: later calls panic.
    Revoke,
    /// Runs a future to its end on the scope's event loop.
    Spawn,
    /// Polls a future over a promise.
    PollPromise,
    /// What a thrown value is, as text: `name: message` of an error.
    Describe,
    /// A worker running a function of the crate: the scope, then the function.
    SpawnWorker,
    /// Posts a copy of a message from one side of a worker to the other.
    PostMessage,
    /// The message a message event of the other side of a worker carries.
    ReceiveMessage,
    /// What a side of a worker's messages are dispatched at.
    MessagePort,
    /// Stops a worker the program spawned.
    TerminateWorker,
}

impl RuntimeOperation {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "callback" => Some(Self::Callback),
            "revoke" => Some(Self::Revoke),
            "spawn" => Some(Self::Spawn),
            "poll_promise" => Some(Self::PollPromise),
            "describe" => Some(Self::Describe),
            "spawn_worker" => Some(Self::SpawnWorker),
            "post_message" => Some(Self::PostMessage),
            "receive_message" => Some(Self::ReceiveMessage),
            "message_port" => Some(Self::MessagePort),
            "terminate_worker" => Some(Self::TerminateWorker),
            _ => None,
        }
    }
}

/// How a value crosses between its Rust representation and the platform's. As an operand it is
/// converted to the platform's; as an output, from it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum Conversion {
    /// The representation is the platform's own: a handle, a string, a boolean, a number of 32
    /// bits or fewer, a float.
    Same,
    /// A Rust `char`: a platform string containing exactly one Unicode scalar.
    Char,
    /// `()`: the platform's `undefined`.
    Unit,
    /// A 64-bit integer, which the platform holds as a number: exact up to 2^53, a panic past
    /// it.
    Wide { signed: bool },
    /// A 128-bit integer, which the platform holds as a `bigint`: one past the width a panic.
    Bigint { signed: bool },
    /// A tuple: an array of its parts on the platform, each converted as its type is.
    Tuple(Vec<Conversion>),
    /// `Option<T>`: `None` is the platform's `null`.
    Optional(Box<Conversion>),
    /// A sequence: `Vec<T>` or a slice, an array on the platform. One the platform gives is
    /// copied, so changing it changes nothing the platform holds.
    Sequence(Box<Conversion>),
    /// Bytes: `Vec<u8>` or `&[u8]`, a `Uint8Array` on the platform, which takes any buffer
    /// for them. Copied each way, as a sequence is.
    Bytes,
    /// A record: pairs of a string and a value, `Vec<(String, V)>` or `&[(&str, V)]`, an object
    /// of those keys on the platform, in its order.
    Record(Box<Conversion>),
    /// A string enumeration: each variant of the enum is one of the platform's strings.
    Enumeration {
        adt: SymbolId,
        /// Each variant's, in the enum's order.
        values: Vec<EnumerationValue>,
    },
    /// An operation's arguments, a struct of the crate whose fields are each argument in order:
    /// each field is handed as an argument of its own, which only a binding's last parameter
    /// is.
    Arguments {
        adt: SymbolId,
        fields: Vec<Conversion>,
    },
    /// A value only some engines take, beside the token that proves the scope takes it: a
    /// struct of the crate whose first field is the token and whose second is the value.
    Detected {
        adt: SymbolId,
        token: TokenShape,
        value: Box<Conversion>,
    },
    /// A dictionary: a struct whose fields are the platform object's members. A member a field
    /// holds `None` for is left out.
    Dictionary {
        adt: SymbolId,
        members: Vec<DictionaryMember>,
    },
    /// A conversion whose `value` refers back to this named root through `Recurse`.
    Recursive {
        adt: SymbolId,
        value: Box<Conversion>,
    },
    /// A reference to the enclosing `Recursive` conversion named by this type.
    Recurse(SymbolId),
    /// A union: each variant of the enum holds one of the types the platform's value may be.
    Union {
        adt: SymbolId,
        variants: Vec<UnionVariant>,
    },
    /// A closure the platform calls: how its arguments come to Rust and its result goes back.
    Callback {
        kind: CallbackKind,
        arguments: Vec<Conversion>,
        output: Box<Conversion>,
    },
    /// A binding that may throw: `Result<T, E>`, with `E` an enum of the exceptions it throws.
    Attempt {
        value: Box<Conversion>,
        exceptions: Exceptions,
    },
    /// A future over the platform's promise, which settles to `Result<T, E>` where it may
    /// reject and to `T` otherwise.
    Promise {
        value: Box<Conversion>,
        exceptions: Option<Exceptions>,
        given: PromiseGiven,
    },
    /// Whether the platform has a feature, as `Option` of its token: a struct of the crate
    /// whose fields are all `()`.
    Present { adt: SymbolId, fields: usize },
    /// A future of Rust's, handed to the runtime with the record that polls it.
    Future,
    /// A feature's token: what rustc checks the caller has, which nothing on the platform
    /// takes. It is not handed over.
    Token(TokenShape),
    /// The function of the crate a worker runs, written into a module of its own that the
    /// worker loads: not a value handed over.
    Entry(WorkerEntry),
}

/// The types of the messages a worker is sent and sends, each crossing as bytes. The function it
/// runs is the value handed, whose worker module the place it became that value wrote and
/// registered for it.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct WorkerEntry {
    /// What the program sends the worker.
    pub sent: Type,
    /// What the worker sends back.
    pub answered: Type,
}

impl WorkerEntry {
    /// The function of the crate's a worker runs, which the module written for it imports, where
    /// `operand`, made the function pointer `pointer`, names one as a value and `pointer` is what
    /// a worker is spawned with.
    pub fn named(operand: &crate::expression::Expression, pointer: &Type) -> Option<SymbolId> {
        Self::messages(pointer)?;
        let crate::expression::ExpressionKind::Item(symbol) = &operand.kind else {
            return None;
        };
        Some(*symbol)
    }

    /// The types of the messages of a worker spawned with a function of the type `pointer`,
    /// where it is the type a worker is spawned with.
    pub fn messages(pointer: &Type) -> Option<&[Type]> {
        let Type::Function { params, .. } = pointer else {
            return None;
        };
        let [Type::Host(host)] = params.as_slice() else {
            return None;
        };
        let super::HostType::Web(WebType::Runtime {
            class: WebClass::WorkerScope,
            arguments,
        }) = host.as_ref()
        else {
            return None;
        };
        Some(arguments)
    }
}

/// Whether every engine gives the promise an operation's specification says it gives.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PromiseGiven {
    Always,
    /// Engines that predate the promise give nothing: the binding gives `Option` of its future.
    WhereShipped,
}

/// A variant of an enumeration: the platform's string, and the token it holds where only some
/// engines take the string.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct EnumerationValue {
    pub value: String,
    pub token: Option<TokenShape>,
}

/// A member of a dictionary: the struct's field and the platform's name for it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct DictionaryMember {
    pub field: usize,
    pub name: String,
    pub conversion: Conversion,
    /// The field is an `Option`, and `None` leaves the member out.
    pub optional: bool,
}

/// A variant of a union: how a value of the platform is told to be of it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct UnionVariant {
    /// A value any of these tests holds for is of this variant. A variant holds several where
    /// it is nullable or itself a union, whose members WebIDL flattens into the outer one.
    pub tests: Vec<UnionTest>,
    pub conversion: Conversion,
}

/// What WebIDL's conversion of an ECMAScript value to a union checks, declared in the order it
/// checks them.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum UnionTest {
    /// `undefined`, for an `undefined` member.
    Undefined,
    /// `null` or `undefined`, for a nullable member.
    Nullish,
    /// An object of an interface.
    InstanceOf(String),
    /// An `ArrayBuffer` or one of its views.
    Buffer,
    /// A callable object.
    Callable,
    /// An object with a `Symbol.iterator` method.
    Iterable,
    /// Any other object, for a dictionary or record.
    Object,
    /// A primitive, by what `typeof` gives for it.
    TypeOf(Primitive),
    /// Any value at all: the member is `any` or a promise, which WebIDL tells apart from
    /// nothing else.
    Any,
}

impl UnionTest {
    /// Whether a value can pass both tests, so a union holding both in different variants has
    /// members WebIDL calls indistinguishable. An object passes `Object` and the tests before
    /// it, but WebIDL checks those first.
    pub fn overlaps(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Any, _) | (_, Self::Any) => true,
            (Self::Undefined | Self::Nullish, Self::Undefined | Self::Nullish) => true,
            (first, second) => first == second,
        }
    }
}

/// A primitive of ECMAScript a union member may be, named as `typeof` names it.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug,
)]
pub enum Primitive {
    Bigint,
    Boolean,
    Number,
    String,
}

impl Primitive {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "bigint" => Some(Self::Bigint),
            "boolean" => Some(Self::Boolean),
            "number" => Some(Self::Number),
            "string" => Some(Self::String),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bigint => "bigint",
            Self::Boolean => "boolean",
            Self::Number => "number",
            Self::String => "string",
        }
    }
}

/// What a binding that may throw gives for what it throws. An exception none of it matches is
/// one the specification does not give the binding, and is a panic.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum Exceptions {
    /// One exception: a struct of the crate whose one field holds the platform's exception.
    One { adt: SymbolId, test: ExceptionTest },
    /// Several: an enum of the crate, each variant holding one.
    Several {
        adt: SymbolId,
        variants: Vec<ExceptionTest>,
    },
    /// Whatever is thrown, held as the platform gives it.
    Any,
}

/// How a thrown value is told to be an exception's.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum ExceptionTest {
    /// A `DOMException` by its name: `SyntaxError`.
    DomException(String),
    /// An object of an error constructor: `TypeError`.
    Error(String),
}

/// What a web type is on the platform.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub enum WebType {
    /// An object of an interface, by the platform's name for it: `Element`.
    Interface(String),
    /// Any value of the platform.
    Value,
    /// A function of the platform, which a callback is.
    Function,
    /// A class of the runtime's that stands for the platform, over Rust types: the future of a
    /// promise over what it settles to, a worker over the messages it is sent and sends.
    Runtime {
        class: WebClass,
        arguments: Vec<Type>,
    },
}

/// A class of the runtime's that a web type is.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WebClass {
    /// The platform's promise, as a future that settles to its argument.
    Promise,
    /// A worker the program spawned, sent its first argument and sending its second.
    Worker,
    /// A worker's own side: sent its first argument, sending its second.
    WorkerScope,
}
