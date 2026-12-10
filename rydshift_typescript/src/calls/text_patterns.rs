//! Which of Rust's `Pattern` impls a pattern of text is, which picks the runtime's searcher of it.

use rydshift_ir::std_item::StdType;
use rydshift_ir::types::Type;

/// Which of Rust's `Pattern` impls a pattern of type `ty` is: a `char`, text, an array of
/// `char`s or a borrow of one, a slice of them, or a closure.
pub(crate) fn pattern_form(ty: &Type) -> Option<&'static str> {
    match ty {
        Type::Char => Some("char"),
        Type::Array { element, .. } if **element == Type::Char => Some("array"),
        Type::Function { .. } => Some("predicate"),
        Type::Reference { pointee, .. } => match &**pointee {
            Type::Array { element, .. } if **element == Type::Char => Some("arrayRef"),
            Type::Slice(element) if **element == Type::Char => Some("slice"),
            Type::Function { .. } => Some("predicate"),
            Type::Str | Type::Std(StdType::String, _) | Type::Reference { .. } => Some("str"),
            Type::Unit
            | Type::RawPointer { .. }
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. } => None,
        },
        Type::Unit
        | Type::RawPointer { .. }
        | Type::Never
        | Type::Bool
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Parameter(_)
        | Type::Projection { .. } => None,
    }
}
