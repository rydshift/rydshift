//! Whether a program can read a `String`'s capacity: through `String::capacity`, or through the
//! capacity of the byte vector, or the `OsString` or `PathBuf`, a string hands its buffer to, or
//! where the bytes of a buffer a string hands on or is made of lie, or through the address of
//! text, which lies in the string's buffer. A back end that cannot carry a
//! string's capacity at no cost carries it only for a program that can.

use std::collections::HashSet;

use crate::Module;
use crate::call::std_methods::StdTraitMethodName;
use crate::call::{CallItem, Proof, TraitId, TraitMethodId};
use crate::expression::{Expression, ExpressionKind};
use crate::item::{Code, Function, Item};
use crate::std_item::c_str::CStrFunction;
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
    /// A raw pointer to, or `{:p}` of, a value of a generic type, which may be text.
    generic_addresses: bool,
    /// A raw pointer to, or `{:p}` of, a byte: where the bytes of a buffer a string hands on, or
    /// is made of, lie, which is where its text does.
    byte_addresses: bool,
    /// Text handed to generic code: `str` as a type argument, or what an impl of a bound lends.
    generic_text: bool,
}

impl CapacityReads {
    /// What the code of `modules` reads.
    pub fn of<'module>(modules: impl IntoIterator<Item = &'module mut Module>) -> Self {
        let mut reads = Self::default();
        for module in modules {
            reads.text_addresses |= module.items.iter().any(places_lent_text);
            reads.generic_text |= module.items.iter().any(gives_text);
            module_expressions(module, &mut |expression| reads.note(expression));
        }
        reads
    }

    /// What the code of `item` reads.
    pub fn of_item(item: &mut Item) -> Self {
        let mut reads = Self {
            text_addresses: places_lent_text(item),
            generic_text: gives_text(item),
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
            generic_addresses: self.generic_addresses || other.generic_addresses,
            byte_addresses: self.byte_addresses || other.byte_addresses,
            generic_text: self.generic_text || other.generic_text,
        }
    }

    /// Whether a string's capacity can be read: a byte vector's capacity, or where its bytes lie,
    /// can be one only where a string hands a vector its buffer or is made of one. Text lies in the
    /// buffer of the string it is of, which is moved where the string grows past its capacity.
    pub const fn string_capacity(self) -> StringCapacity {
        if self.string
            || (self.string_buffer && (self.buffers || self.byte_addresses))
            || self.text_addresses
            || (self.generic_addresses && self.generic_text)
        {
            StringCapacity::Observed
        } else {
            StringCapacity::Unobserved
        }
    }

    /// The address of a value of `ty` is read.
    fn addressed(&mut self, ty: &Type) {
        match ty {
            Type::Str => self.text_addresses = true,
            Type::Parameter(_) | Type::Projection { .. } => self.generic_addresses = true,
            Type::Int(IntType::U8) => self.byte_addresses = true,
            _ => {}
        }
    }

    fn note(&mut self, expression: &Expression) {
        if let Type::RawPointer { pointee, .. } = &expression.ty {
            self.addressed(pointee);
        }
        let ExpressionKind::Call { call, arguments } = &expression.kind else {
            return;
        };
        if call.proofs.iter().any(points_at_text) {
            self.text_addresses = true;
        }
        if matches!(
            call.item,
            CallItem::Std(StdItem::Fmt(FmtFunction::ArgumentNew(FmtTrait::Pointer)))
        ) && let Some(argument) = arguments.first()
        {
            self.addressed(argument.ty.peel_references());
        }
        if call.type_arguments.contains(&Type::Str) || call.proofs.iter().any(lends_text) {
            self.generic_text = true;
        }
        // A conversion of a string into a vector handed to generic code converts as a call does.
        if call.proofs.iter().any(hands_string_buffer) {
            self.string_buffer = true;
        }
        match &call.item {
            CallItem::Std(StdItem::String(StringFunction::Capacity)) => self.string = true,
            // A string that hands its buffer on, or is made of a vector's.
            CallItem::Std(
                StdItem::Library(
                    LibraryFunction::StringIntoBytes
                    | LibraryFunction::StringFromUtf8
                    | LibraryFunction::StringFromUtf8Unchecked,
                )
                | StdItem::Path(PathFunction::OsStringIntoString | PathFunction::PathBufIntoString)
                | StdItem::CStr(CStrFunction::CStringIntoString),
            ) => {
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

/// Whether `item` is an impl that fixes an associated type at text, which generic code reaches
/// through its bound.
fn gives_text(item: &Item) -> bool {
    matches!(item, Item::Impl(implementation)
        if implementation.associated_types.iter().any(|given| given.ty == Type::Str))
}

/// Whether `proof`, or a proof it holds, is of a trait whose impl lends generic code text.
fn lends_text(proof: &Proof) -> bool {
    any_proof(proof, &mut HashSet::new(), &|proof| {
        let trait_ref = &proof.trait_ref;
        let holds_text = match trait_ref.self_ty.peel_references() {
            Type::Str | Type::Std(StdType::String, _) => true,
            Type::Std(_, parts) => parts
                .iter()
                .any(|part| *part.peel_references() == Type::Str),
            _ => false,
        };
        matches!(
            trait_ref.trait_id,
            TraitId::Std(
                StdTrait::Deref
                    | StdTrait::DerefMut
                    | StdTrait::Index
                    | StdTrait::IndexMut
                    | StdTrait::View(_)
            )
        ) && (holds_text || trait_ref.types().any(|argument| *argument == Type::Str))
    })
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
    any_proof(proof, &mut HashSet::new(), &|proof| {
        let trait_ref = &proof.trait_ref;
        (trait_ref.trait_id == TraitId::Std(StdTrait::From)
            && takes_buffer(&trait_ref.self_ty)
            && trait_ref.types().next().is_some_and(owned_string))
            || (trait_ref.trait_id == TraitId::Std(StdTrait::Into)
                && owned_string(&trait_ref.self_ty)
                && trait_ref.types().next().is_some_and(takes_buffer))
    })
}

/// Whether `asked` holds of `proof` or of a proof it holds, past the proofs `met` holds the places
/// of: a proof met again inside the proofs of other bounds is the same proof, asked once.
fn any_proof(proof: &Proof, met: &mut HashSet<usize>, asked: &dyn Fn(&Proof) -> bool) -> bool {
    met.insert(proof.place())
        && (asked(proof)
            || proof
                .nested
                .iter()
                .chain(&proof.supertraits)
                .any(|held| any_proof(held, met, asked)))
}

#[cfg(test)]
mod tests {
    use super::{CapacityReads, StringCapacity};
    use crate::call::Call;
    use crate::expression::{Expression, ExpressionKind};
    use crate::generics::{GenericParamId, ParamOwner};
    use crate::std_item::item::StdItem;
    use crate::std_item::library::LibraryFunction;
    use crate::std_item::mem::MemFunction;
    use crate::symbol::{CrateKey, SpanId, SymbolId};
    use crate::types::{IntType, Ty, Type};

    fn parameter() -> Type {
        Type::Parameter(GenericParamId {
            index: 0,
            name: "Held".to_owned(),
            is_self: false,
            owner: ParamOwner::Item(SymbolId {
                krate: CrateKey(0),
                index: 0,
            }),
        })
    }

    /// A call at `type_arguments` that gives a raw pointer to `pointee`.
    fn pointer_call(pointee: Type, type_arguments: Vec<Type>) -> Expression {
        Expression {
            kind: ExpressionKind::Call {
                call: Call {
                    type_arguments,
                    ..Call::std(StdItem::Mem(MemFunction::PointerAddress))
                },
                arguments: Vec::new(),
            },
            ty: Type::RawPointer {
                mutable: false,
                pointee: Ty::new(pointee),
            },
            span: SpanId {
                krate: CrateKey(0),
                index: 0,
            },
        }
    }

    fn observed(expressions: &[Expression]) -> StringCapacity {
        let mut reads = CapacityReads::default();
        for expression in expressions {
            reads.note(expression);
        }
        reads.string_capacity()
    }

    #[test]
    fn a_generic_pointer_reads_text_where_generic_code_is_handed_it() {
        let made = pointer_call(parameter(), Vec::new());
        let handed = pointer_call(Type::Bool, vec![Type::Str]);
        assert_eq!(observed(&[made, handed]), StringCapacity::Observed);
    }

    #[test]
    fn a_generic_pointer_alone_reads_no_text() {
        let made = pointer_call(parameter(), vec![Type::Bool]);
        assert_eq!(observed(&[made]), StringCapacity::Unobserved);
    }

    /// A call of the library's `function` of no arguments.
    fn library_call(function: LibraryFunction) -> Expression {
        Expression {
            kind: ExpressionKind::Call {
                call: Call::std(StdItem::Library(function)),
                arguments: Vec::new(),
            },
            ty: Type::Unit,
            span: SpanId {
                krate: CrateKey(0),
                index: 0,
            },
        }
    }

    #[test]
    fn where_bytes_lie_reads_a_string_made_of_their_buffer() {
        let made = library_call(LibraryFunction::StringFromUtf8);
        let read = pointer_call(Type::Int(IntType::U8), Vec::new());
        assert_eq!(observed(&[made, read]), StringCapacity::Observed);
    }

    #[test]
    fn where_bytes_lie_alone_reads_no_string() {
        let read = pointer_call(Type::Int(IntType::U8), Vec::new());
        assert_eq!(observed(&[read]), StringCapacity::Unobserved);
        let handed = library_call(LibraryFunction::StringIntoBytes);
        assert_eq!(observed(&[handed]), StringCapacity::Unobserved);
    }

    #[test]
    fn text_handed_to_generic_code_that_makes_no_pointer_is_not_placed() {
        let handed = pointer_call(Type::Bool, vec![Type::Str]);
        assert_eq!(observed(&[handed]), StringCapacity::Unobserved);
    }
}
