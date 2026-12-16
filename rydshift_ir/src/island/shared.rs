//! What a value that crosses to an island may hold that the program still holds after the call:
//! an `Rc`, an `Arc` or a weak reference to what either holds, one allocation both sides share, a
//! cell both sides reach, and a mutable reference, whose place the island's changes are read back
//! into.

use std::collections::BTreeSet;

use crate::adt::Fields;
use crate::std_item::StdType;
use crate::symbol::SymbolId;
use crate::types::Type;

/// Whether a value of `ty` may hold a shared allocation or a cell through any of its parts, a struct or
/// an enum through the fields `fields_of` gives of it.
pub fn holds_shared<'fields>(
    ty: &Type,
    fields_of: &impl Fn(SymbolId) -> Option<&'fields Fields>,
) -> bool {
    let shared = |part: &Type| {
        matches!(
            part,
            Type::Std(
                StdType::Rc
                    | StdType::Weak
                    | StdType::Cell
                    | StdType::RefCell
                    | StdType::OnceCell
                    | StdType::OnceLock
                    | StdType::Mutex
                    | StdType::RwLock
                    | StdType::Atomic,
                _
            )
        )
    };
    holds_within(ty, fields_of, &shared, &mut BTreeSet::new())
}

/// Whether a value of `ty` may hold a mutable reference through any of its parts, as
/// `holds_shared` walks them.
pub fn holds_mutable_reference<'fields>(
    ty: &Type,
    fields_of: &impl Fn(SymbolId) -> Option<&'fields Fields>,
) -> bool {
    let mutable = |part: &Type| matches!(part, Type::Reference { mutable: true, .. });
    holds_within(ty, fields_of, &mutable, &mut BTreeSet::new())
}

fn holds_within<'fields>(
    ty: &Type,
    fields_of: &impl Fn(SymbolId) -> Option<&'fields Fields>,
    wanted: &impl Fn(&Type) -> bool,
    walked: &mut BTreeSet<SymbolId>,
) -> bool {
    if wanted(ty) {
        return true;
    }
    match ty {
        Type::Std(_, arguments) | Type::Tuple(arguments) => arguments
            .iter()
            .any(|argument| holds_within(argument, fields_of, wanted, walked)),
        Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => {
            holds_within(pointee, fields_of, wanted, walked)
        }
        Type::Slice(element) | Type::Array { element, .. } => {
            holds_within(element, fields_of, wanted, walked)
        }
        Type::Adt(symbol, arguments, _) => {
            if arguments
                .iter()
                .any(|argument| holds_within(argument, fields_of, wanted, walked))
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
                        .any(|field| holds_within(&field.ty, fields_of, wanted, walked))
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
