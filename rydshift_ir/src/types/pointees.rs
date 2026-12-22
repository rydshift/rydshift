//! What the references a type is or holds refer to.

use crate::std_item::StdType;

use super::Type;

impl Type {
    /// What the shared references the type is or holds refer to, after `found`, as far as it
    /// nests: in references, pointers, tuples, arrays, slices, the arguments of the types it is
    /// made of and the elements a standard iterator of references lends.
    pub fn shared_pointees(&self, found: &mut Vec<Type>) {
        match self {
            Type::Reference {
                mutable: false,
                pointee,
            } => {
                found.push(pointee.as_ref().clone());
                pointee.shared_pointees(found);
            }
            Type::Reference {
                mutable: true,
                pointee,
            }
            | Type::RawPointer { pointee, .. } => pointee.shared_pointees(found),
            Type::Slice(element) | Type::Array { element, .. } => element.shared_pointees(found),
            // A slice's and an option's iterator name the element they lend each of, and a map's
            // its keys and values that it lends.
            Type::Std(StdType::SliceIter | StdType::OptionIter | StdType::MapKeys, parts) => {
                if let Some(element) = parts.first() {
                    found.push(element.clone());
                }
                for part in parts.iter() {
                    part.shared_pointees(found);
                }
            }
            Type::Std(StdType::MapValues, parts) => {
                if let Some(value) = parts.get(1) {
                    found.push(value.clone());
                }
                for part in parts.iter() {
                    part.shared_pointees(found);
                }
            }
            Type::Std(StdType::HashMapIter | StdType::BTreeMapRange, parts) => {
                found.extend(parts.iter().take(2).cloned());
                for part in parts.iter() {
                    part.shared_pointees(found);
                }
            }
            Type::Tuple(parts) | Type::Adt(_, parts, _) | Type::Std(_, parts) => {
                for part in parts.iter() {
                    part.shared_pointees(found);
                }
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Str
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => {}
        }
    }

    /// What the mutable references the type is or holds refer to, after `found`, as far as it
    /// nests: in references, pointers, tuples, arrays, slices, the arguments of the types it is
    /// made of and the elements a standard iterator of references lends.
    pub fn mutable_pointees(&self, found: &mut Vec<Type>) {
        match self {
            Type::Reference {
                mutable: true,
                pointee,
            } => {
                found.push(pointee.as_ref().clone());
                pointee.mutable_pointees(found);
            }
            Type::Reference {
                mutable: false,
                pointee,
            }
            | Type::RawPointer { pointee, .. } => pointee.mutable_pointees(found),
            Type::Slice(element) | Type::Array { element, .. } => element.mutable_pointees(found),
            // A slice's mutable iterator names the element it lends each of.
            Type::Std(StdType::SliceIterMut, parts) => {
                if let Some(element) = parts.first() {
                    found.push(element.clone());
                }
                for part in parts.iter() {
                    part.mutable_pointees(found);
                }
            }
            Type::Tuple(parts) | Type::Adt(_, parts, _) | Type::Std(_, parts) => {
                for part in parts.iter() {
                    part.mutable_pointees(found);
                }
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Str
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => {}
        }
    }
}
