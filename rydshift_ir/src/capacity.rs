//! Whether a program can read a `String`'s capacity: through `String::capacity`, or through the
//! capacity of the byte vector, or the `OsString` or `PathBuf`, a string hands its buffer to, or
//! through the address of text, which lies in the string's buffer. A back end that cannot carry a
//! string's capacity at no cost carries it only for a program that can.

use std::collections::HashSet;

use crate::Module;
use crate::call::std_methods::StdTraitMethodName;
use crate::call::{CallItem, Proof, TraitId, TraitMethodId};
use crate::expression::{Expression, ExpressionKind};
use crate::item::{Code, Function, Item};
use crate::std_item::collection::CollectionKind;
use crate::std_item::collection_method::CollectionOperation;
use crate::std_item::fmt::{FmtFunction, FmtTrait};
use crate::std_item::item::StdItem;
use crate::std_item::library::LibraryFunction;
use crate::std_item::path::PathFunction;
use crate::std_item::string::StringFunction;
use crate::std_item::vec::VecFunction;
use crate::std_item::{StdTrait, StdType};
use crate::types::{IntType, Type};
use crate::walk::{item_expressions, module_expressions};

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
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Default, Debug)]
pub struct CapacityReads {
    /// A call of `String::capacity`.
    string: bool,
    /// A string turned into the vector of its bytes, which keeps its buffer.
    string_buffer: bool,
    /// A call of the capacity of a vector, a deque or a heap.
    buffers: bool,
    /// The address of text: `{:p}` of a `&str`, or a raw pointer to one, or the text an island
    /// function that reads addresses is lent, which crosses with where it lies.
    text_addresses: bool,
}

impl CapacityReads {
    /// What the code of `modules` reads.
    pub fn of<'module>(modules: impl IntoIterator<Item = &'module mut Module>) -> Self {
        let mut reads = Self::default();
        for module in modules {
            reads.text_addresses |= module.items.iter().any(places_lent_text);
            module_expressions(module, &mut |expression| reads.note(expression));
        }
        reads
    }

    /// What the code of `item` reads.
    pub fn of_item(item: &mut Item) -> Self {
        let mut reads = Self {
            text_addresses: places_lent_text(item),
            ..Self::default()
        };
        item_expressions(item, &mut |expression| reads.note(expression));
        reads
    }

    /// What the code of `self`'s crates and of `other`'s reads.
    pub const fn with(self, other: Self) -> Self {
        Self {
            string: self.string || other.string,
            string_buffer: self.string_buffer || other.string_buffer,
            buffers: self.buffers || other.buffers,
            text_addresses: self.text_addresses || other.text_addresses,
        }
    }

    /// Whether a string's capacity can be read: a byte vector's capacity can be one only where a
    /// string hands a vector its buffer. Text lies in the buffer of the string it is of, which is
    /// moved where the string grows past its capacity.
    pub const fn string_capacity(self) -> StringCapacity {
        if self.string || (self.string_buffer && self.buffers) || self.text_addresses {
            StringCapacity::Observed
        } else {
            StringCapacity::Unobserved
        }
    }

    fn note(&mut self, expression: &Expression) {
        if matches!(&expression.ty, Type::RawPointer { pointee, .. } if **pointee == Type::Str) {
            self.text_addresses = true;
        }
        let ExpressionKind::Call { call, arguments } = &expression.kind else {
            return;
        };
        if call.proofs.iter().any(points_at_text)
            || matches!(
                call.item,
                CallItem::Std(StdItem::Fmt(FmtFunction::ArgumentNew(FmtTrait::Pointer)))
            ) && arguments
                .first()
                .is_some_and(|argument| *argument.ty.peel_references() == Type::Str)
        {
            self.text_addresses = true;
        }
        // A conversion of a string into a vector handed to generic code converts as a call does.
        if call.proofs.iter().any(hands_string_buffer) {
            self.string_buffer = true;
        }
        match &call.item {
            CallItem::Std(StdItem::String(StringFunction::Capacity)) => self.string = true,
            CallItem::Std(StdItem::Library(LibraryFunction::StringIntoBytes)) => {
                self.string_buffer = true;
            }
            CallItem::Std(StdItem::Path(
                PathFunction::OsStringCapacity | PathFunction::PathBufCapacity,
            )) => self.buffers = true,
            CallItem::Std(StdItem::Vec(VecFunction::Capacity | VecFunction::SpareCapacityMut)) => {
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
                && takes_buffer(&expression.ty) =>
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

/// Whether `item` is, or has, an island function whose lent text crosses with where it lies.
fn places_lent_text(item: &Item) -> bool {
    let island = |function: &Function| matches!(&function.code, Code::Island(island) if island.places_lent_text());
    match item {
        Item::Function(function) => island(function),
        Item::Impl(implementation) => implementation.functions.iter().any(island),
        Item::Trait(trait_item) => trait_item
            .methods
            .iter()
            .filter_map(|method| method.default.as_ref())
            .any(island),
        Item::Adt(_) | Item::TypeAlias(_) | Item::Constant(_) => false,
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

/// Whether `ty` takes a string's buffer as its own: a vector, an `OsString` or a `PathBuf`.
fn takes_buffer(ty: &Type) -> bool {
    matches!(ty, Type::Std(StdType::Vec, _))
        || matches!(ty, Type::Std(StdType::Path(path), _) if path.owns())
}

/// Whether `proof` is of `fmt::Pointer` for a reference to text, which generic code writes the
/// address of.
fn points_at_text(proof: &Proof) -> bool {
    proof.trait_ref.trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Pointer))
        && *proof.trait_ref.self_ty.peel_references() == Type::Str
}

/// Whether `proof`, or a proof it holds, converts a `String` into a vector, an `OsString` or a
/// `PathBuf`, which keeps its buffer.
fn hands_string_buffer(proof: &Proof) -> bool {
    hands_buffer(proof, &mut HashSet::new())
}

/// `hands_string_buffer` past the proofs `met` holds the places of: a proof met again inside the
/// proofs of other bounds is the same proof, asked once.
fn hands_buffer(proof: &Proof, met: &mut HashSet<usize>) -> bool {
    if !met.insert(proof.place()) {
        return false;
    }
    let trait_ref = &proof.trait_ref;
    let converts = (trait_ref.trait_id == TraitId::Std(StdTrait::From)
        && takes_buffer(&trait_ref.self_ty)
        && trait_ref.types().next().is_some_and(owned_string))
        || (trait_ref.trait_id == TraitId::Std(StdTrait::Into)
            && owned_string(&trait_ref.self_ty)
            && trait_ref.types().next().is_some_and(takes_buffer));
    converts
        || proof
            .nested
            .iter()
            .chain(&proof.supertraits)
            .any(|held| hands_buffer(held, met))
}
