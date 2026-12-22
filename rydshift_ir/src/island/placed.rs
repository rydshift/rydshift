//! What an island function is lent where the program has it, which the program then keeps the
//! place of (`LentText`).

use super::home::{Island, LentText, Reached};
use crate::types::Type;

impl Island {
    /// Whether text it is lent may cross with where it lies in the program: an export of it
    /// reads addresses, and a parameter may hold text.
    pub fn places_lent_text(&self) -> bool {
        self.reads_addresses() && self.params.iter().any(|param| param.ty.may_hold_text())
    }

    /// Whether an export of it reads the addresses of what it is lent.
    pub fn reads_addresses(&self) -> bool {
        match &self.reached {
            Reached::Whole(export) | Reached::Proxies { export, .. } => {
                export.lent_text == LentText::Placed
            }
            Reached::Instances(instances) => instances
                .each
                .iter()
                .any(|instance| instance.export.lent_text == LentText::Placed),
        }
    }
}

impl Type {
    /// Whether a value of the type may hold text: it is or holds a `str`, or a struct or an enum,
    /// whose fields may.
    fn may_hold_text(&self) -> bool {
        match self {
            Type::Str | Type::Adt(..) => true,
            Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => {
                pointee.may_hold_text()
            }
            Type::Slice(element) | Type::Array { element, .. } => element.may_hold_text(),
            Type::Tuple(parts) | Type::Std(_, parts) => parts.iter().any(Type::may_hold_text),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => false,
        }
    }

    /// The slices references in the type refer to, which a function lent one of them reads where
    /// its elements lie.
    pub fn lent_slices(&self, found: &mut Vec<Type>) {
        match self {
            Type::Reference { pointee, .. } => {
                if matches!(**pointee, Type::Slice(_)) && !found.contains(pointee) {
                    found.push(pointee.as_ref().clone());
                }
                pointee.lent_slices(found);
            }
            Type::Slice(element) | Type::Array { element, .. } => element.lent_slices(found),
            Type::Tuple(parts) | Type::Std(_, parts) | Type::Adt(_, parts, _) => {
                for part in parts {
                    part.lent_slices(found);
                }
            }
            Type::RawPointer { .. }
            | Type::Str
            | Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => {}
        }
    }
}
