//! Rust's types as Swift writes them.

pub(crate) mod asserted;
mod copied;
pub(crate) use copied::holds_remade;
pub(crate) mod iterators;
pub(crate) mod passed;
pub(crate) mod plain;
pub(crate) mod substituted;
pub(crate) mod threads;
mod written;

pub(crate) use written::Addressing;

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::host::HostType;
use rydshift_ir::host::swift::SwiftHostType;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::{AssociatedTypeId, FloatType, IntType, StdAssociatedType, Type};

use crate::SwiftCodegen;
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
    // `Value` is what a witness names `Self`, which a parameter of the program's would shadow.
    if identifier && id.name != "Value" {
        id.name.clone()
    } else if identifier {
        format!("{}_{}", id.name, id.index)
    } else {
        format!("T{}", id.index)
    }
}

/// Whether `ty` is an `AssertUnwindSafe` of a function or a closure. Swift holds the wrapper as
/// an `Owning` generic at the callable's arguments and result because Swift 6.4 cannot compile
/// the typed-throwing function type itself as a generic argument of the ordinary wrapper.
pub(crate) fn erased_assertion(ty: &Type) -> bool {
    crate::generics::callables::asserted_function(ty).is_some()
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
                | StdType::LinkedList
                | StdType::BTreeMap
                | StdType::BTreeSet
                | StdType::BinaryHeap
                | StdType::PeekMut
                | StdType::Future
                | StdType::Context
                | StdType::ContextBuilder
                | StdType::Waker
                | StdType::LocalWaker
                | StdType::RawWaker
                | StdType::RawWakerVTable
                | StdType::Rc
                | StdType::Cell
                | StdType::RefCell
                | StdType::OnceCell
                | StdType::OnceLock
                | StdType::LazyCell
                | StdType::LazyLock
                | StdType::Cursor
                | StdType::IoTake
                | StdType::BufReader
                | StdType::BufWriter
                | StdType::LineWriter
                | StdType::IoChain
                | StdType::BorrowedBuf
                | StdType::BorrowedCursor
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
    ) || iterators::yielded(ty).is_some()
        // Operating-system text and a path are the runtime's vector of their bytes.
        || matches!(ty, Type::Std(StdType::Path(path), _) if path.is_text())
        // So is a C string.
        || matches!(ty, Type::Std(StdType::CStr(text), _) if text.is_text())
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
pub(crate) fn stepped(ty: &Type) -> bool {
    matches!(ty, Type::Int(_) | Type::Char)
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
        Type::TraitObject(object) if object.trait_id == TraitId::Std(StdTrait::Future) => {
            object.fixed_named(&AssociatedTypeId::Std(StdAssociatedType::Output))
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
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
                | StdType::LinkedList
                | StdType::BTreeMap
                | StdType::BTreeSet
                | StdType::BinaryHeap
                | StdType::PeekMut
                | StdType::Future
                | StdType::Context
                | StdType::ContextBuilder
                | StdType::Waker
                | StdType::LocalWaker
                | StdType::RawWaker
                | StdType::RawWakerVTable
                | StdType::Rc
                | StdType::Cell
                | StdType::RefCell
                | StdType::OnceCell
                | StdType::OnceLock
                | StdType::LazyCell
                | StdType::LazyLock
                | StdType::Cursor
                | StdType::IoTake
                | StdType::BufReader
                | StdType::BufWriter
                | StdType::LineWriter
                | StdType::IoChain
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
    ) || iterators::yielded(ty).is_some()
        || matches!(ty, Type::Std(StdType::Path(path), _) if path.is_text())
        || matches!(ty, Type::Std(StdType::CStr(text), _) if text.is_text())
        || runtime_future_output(ty).is_some()
}

/// Whether a mutable reference is the runtime object it refers to. Objects that cannot transfer
/// their complete state use `MutRef`, so assigning through the reference can replace the object;
/// nothing is assigned to a trait object, which is unsized.
pub(crate) fn mutable_reference_is_object(ty: &Type) -> bool {
    changed_in_place(ty) && (replaceable(ty) || matches!(ty, Type::TraitObject(_)))
}

/// Whether `reference`, a `&mut`, is the object it refers to rather than its `MutRef`.
pub(crate) fn lends_object(reference: &Type) -> bool {
    matches!(reference, Type::Reference { mutable: true, pointee } if mutable_reference_is_object(pointee))
}

/// Whether what `holder`, a `Cow` of a slice or of text, lends lies apart from it: where it
/// borrows it, or in the buffer of what it owns. Its witness reads no place of the `Cow`'s own.
pub(crate) fn lends_apart(holder: &Type) -> bool {
    matches!(holder, Type::Std(StdType::Cow, held)
        if matches!(held.first(), Some(Type::Slice(_) | Type::Str)))
}

/// Whether `ty` is a function pointer, which the runtime's `FnPointer` holds beside its address.
pub(crate) fn is_pointer(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Function {
            captures: rydshift_ir::types::Captures::Pointer,
            ..
        }
    )
}
