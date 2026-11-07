//! Whether a program can read a `String`'s capacity: through `String::capacity`, or through the
//! capacity of the byte vector a string hands its buffer to. A back end that cannot carry a
//! string's capacity at no cost carries it only for a program that can.

use crate::Module;
use crate::call::{CallItem, StdTraitMethodName, TraitMethodId};
use crate::expression::{Expression, ExpressionKind};
use crate::std_item::collection::CollectionKind;
use crate::std_item::collection_method::CollectionOperation;
use crate::std_item::library::LibraryFunction;
use crate::std_item::string::StringFunction;
use crate::std_item::vec::VecFunction;
use crate::std_item::{StdItem, StdType};
use crate::types::{IntType, Type};
use crate::walk::module_expressions;

/// What the build sets for the sessions of the package's crates when it analyses them again
/// because one of them reads a string's capacity that another could not see, and what a test
/// sets to build a program as one that reads it.
pub const STRING_CAPACITY_ENV: &str = "RYDSHIFT_STRING_CAPACITY";

/// Whether a program reads a `String`'s capacity.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum StringCapacity {
    #[default]
    Unobserved,
    Observed,
}

impl StringCapacity {
    /// What a program of crates deciding `self` and `other` decides.
    pub const fn with(self, other: Self) -> Self {
        match (self, other) {
            (Self::Unobserved, Self::Unobserved) => Self::Unobserved,
            (Self::Observed, _) | (_, Self::Observed) => Self::Observed,
        }
    }
}

/// What the code of some crates reads of the capacities a string's can reach.
#[derive(Clone, Copy, Default, Debug)]
pub struct CapacityReads {
    /// A call of `String::capacity`.
    string: bool,
    /// A string turned into the vector of its bytes, which keeps its buffer.
    string_buffer: bool,
    /// A call of the capacity of a vector, a deque or a heap.
    buffers: bool,
}

impl CapacityReads {
    /// What the code of `modules` reads.
    pub fn of<'module>(modules: impl IntoIterator<Item = &'module mut Module>) -> Self {
        let mut reads = Self::default();
        for module in modules {
            module_expressions(module, &mut |expression| reads.note(expression));
        }
        reads
    }

    /// Whether a string's capacity can be read: a byte vector's capacity can be one only where a
    /// string hands a vector its buffer.
    pub const fn string_capacity(self) -> StringCapacity {
        if self.string || (self.string_buffer && self.buffers) {
            StringCapacity::Observed
        } else {
            StringCapacity::Unobserved
        }
    }

    fn note(&mut self, expression: &Expression) {
        let ExpressionKind::Call { call, arguments } = &expression.kind else {
            return;
        };
        match &call.item {
            CallItem::Std(StdItem::String(StringFunction::Capacity)) => self.string = true,
            CallItem::Std(StdItem::Library(LibraryFunction::StringIntoBytes)) => {
                self.string_buffer = true;
            }
            CallItem::Std(StdItem::Vec(VecFunction::Capacity)) => {
                self.buffers |= arguments.first().is_some_and(|buffer| of_bytes(&buffer.ty));
            }
            CallItem::Std(StdItem::CollectionMethod(collection))
                if collection.operation == CollectionOperation::Capacity
                    && matches!(
                        collection.kind,
                        CollectionKind::VecDeque | CollectionKind::BinaryHeap
                    ) =>
            {
                self.buffers |= arguments.first().is_some_and(|buffer| of_bytes(&buffer.ty));
            }
            CallItem::TraitMethod {
                method: TraitMethodId::Std(method),
                ..
            } if matches!(
                method.method,
                StdTraitMethodName::From | StdTraitMethodName::Into
            ) && arguments
                .first()
                .is_some_and(|argument| owned_string(&argument.ty))
                && matches!(expression.ty, Type::Std(StdType::Vec, _)) =>
            {
                self.string_buffer = true;
            }
            CallItem::Std(_)
            | CallItem::Function(_)
            | CallItem::TraitMethod { .. }
            | CallItem::Host(_) => {}
        }
    }
}

/// Whether `ty`, a vector, a deque or a heap however borrowed, may hold a string's buffer: its
/// elements are bytes, or a type it is generic over.
fn of_bytes(ty: &Type) -> bool {
    let Type::Std(_, parts) = ty.peel_references() else {
        return false;
    };
    matches!(
        parts.first(),
        Some(Type::Int(IntType::U8) | Type::Parameter(_) | Type::Projection { .. })
    )
}

fn owned_string(ty: &Type) -> bool {
    matches!(ty, Type::Std(StdType::String, _))
}
