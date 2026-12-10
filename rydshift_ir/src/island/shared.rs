//! Allocations the program shares with an island: an `Rc` or an `Arc` whose value crosses as
//! bytes, which a shared reference lends for the call and is the program's again after it.

use std::collections::BTreeSet;

use crate::adt::Fields;
use crate::std_item::StdType;
use crate::symbol::SymbolId;
use crate::types::Type;

/// Whether a value of `ty` may hold an `Rc` or an `Arc` through any of its parts, a struct or
/// an enum through the fields `fields_of` gives of it.
pub fn holds_shared<'fields>(
    ty: &Type,
    fields_of: &impl Fn(SymbolId) -> Option<&'fields Fields>,
) -> bool {
    holds_within(ty, fields_of, &mut BTreeSet::new())
}

fn holds_within<'fields>(
    ty: &Type,
    fields_of: &impl Fn(SymbolId) -> Option<&'fields Fields>,
    walked: &mut BTreeSet<SymbolId>,
) -> bool {
    match ty {
        Type::Std(StdType::Rc, _) => true,
        Type::Std(_, arguments) | Type::Tuple(arguments) => arguments
            .iter()
            .any(|argument| holds_within(argument, fields_of, walked)),
        Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => {
            holds_within(pointee, fields_of, walked)
        }
        Type::Slice(element) | Type::Array { element, .. } => {
            holds_within(element, fields_of, walked)
        }
        Type::Adt(symbol, arguments, _) => {
            if arguments
                .iter()
                .any(|argument| holds_within(argument, fields_of, walked))
            {
                return true;
            }
            // A type being walked already is walked where it was first met.
            if !walked.insert(*symbol) {
                return false;
            }
            fields_of(*symbol).is_some_and(|fields| {
                fields.variants.iter().any(|variant| {
                    variant
                        .fields
                        .iter()
                        .any(|field| holds_within(&field.ty, fields_of, walked))
                })
            })
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_) => false,
    }
}
