//! Where the places raw pointers are made of lie, for a back end that holds those places by
//! value and gives each pointer the address of storage it reserves for the variable the place is
//! a part of: which variables of a body need that storage, which reference locals a pointer is
//! made through (`roots.rs`), and which pointers the crate makes of places it cannot name, which
//! are refused where the crate reads the address of a pointer to what they point at.

mod roots;

pub use roots::{AddressedPlaces, PlaceRoot, place_root, referring_local, scoped_value};

use crate::backend::Diagnostics;
use crate::symbol::SpanId;
use crate::types::Type;

/// What a crate's pointers to places held by value are made of and read as.
#[derive(Default)]
pub struct Addresses {
    read: Vec<Type>,
    unplaced: Vec<(Type, SpanId)>,
}

impl Addresses {
    /// The address of a pointer to `pointee` is read.
    pub fn read(&mut self, pointee: &Type) {
        if !self.read.contains(pointee) {
            self.read.push(pointee.clone());
        }
    }

    /// A pointer to `pointee` is made at `span` of a place the back end cannot name.
    pub fn unplaced(&mut self, pointee: Type, span: SpanId) {
        self.unplaced.push((pointee, span));
    }

    /// Refuses, with `message`, each pointer made of a place the back end cannot name whose
    /// address the crate may read.
    pub fn check(&self, diagnostics: &dyn Diagnostics, message: &str) {
        for (made, span) in &self.unplaced {
            if self.read.iter().any(|read| meets(read, made)) {
                diagnostics.error(*span, message.to_owned());
            }
        }
    }
}

/// Whether a pointer to `made` may be one to `read`: the same type, an object of the same trait,
/// or either generic.
fn meets(read: &Type, made: &Type) -> bool {
    match (read, made) {
        (Type::TraitObject(read), Type::TraitObject(made)) => read.trait_id == made.trait_id,
        _ => read == made || read.mentions_parameters() || made.mentions_parameters(),
    }
}
