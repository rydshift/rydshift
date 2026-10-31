//! A trait object of a trait of the crate's is a struct beside the trait's protocol,
//! `Dyn_<Trait>`: a closure for each method its vtable holds, which calls the method of the impl
//! the object was made with on the value it was made of, the object of each supertrait, made of
//! the same value, the `fmt` of each supertrait of `std::fmt`'s, and what drops that value where
//! the object owns it. Where the vtable holds every method, its `Witness` is the impl of the
//! trait for the trait object, and its `Display` or `Debug` that of each formatting supertrait.
//! A trait object of a trait of the standard library's is the runtime's (`standard.rs`). A struct
//! of the crate's whose last field holds a trait object is made again around it (`fields.rs`).

mod any;
mod calls;
mod counted;
mod declaration;
pub(crate) mod errors;
mod fields;
mod iterators;
mod made;
mod shape;
mod standard;

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::item::Trait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, TraitObject, Type};

use self::shape::Formatted;
use self::standard::Standard;
use super::Placed;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

/// The impl of a trait for a trait object of it, declared in the object's struct.
const WITNESS: &str = "Witness";

impl<'ir> SwiftCodegen<'ir> {
    /// The namespace the struct of a trait object of the trait `symbol` is in, its protocol's,
    /// and the struct's name.
    fn object_name(&self, symbol: SymbolId, span: Option<SpanId>) -> Option<(Vec<String>, String)> {
        let path = self.context.index.path(self.context.krate, symbol);
        let Some((name, namespace)) = path.as_deref().and_then(<[String]>::split_last) else {
            self.error_at(span, "rydshift: a trait the Swift back end cannot name");
            return None;
        };
        Some((namespace.to_vec(), format!("Dyn_{name}")))
    }

    /// The Swift type of a trait object of the trait `symbol` that fixes its associated types at
    /// `fixed`: the struct beside its protocol, at those types.
    fn object_type_of(
        &self,
        symbol: SymbolId,
        fixed: &[(AssociatedTypeId, Type)],
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        let shape = self.object_shape_at(symbol, span)?;
        let mut arguments = Vec::new();
        for associated in &shape.associated {
            let Some((_, ty)) = fixed.iter().find(|(id, _)| *id == associated.id) else {
                return self.unsupported(
                    span,
                    "a trait object that leaves an associated type of its trait open",
                );
            };
            arguments.push(self.swift_type(ty, span)?);
        }
        let (mut path, name) = self.object_name(symbol, span)?;
        path.push(name);
        Some(SwiftType::Named { path, arguments })
    }

    /// The Swift type of `object`, a trait object: the struct of a trait of the crate's, the
    /// runtime's iterator of an iterator trait's items, or the runtime's object of another trait
    /// of the standard library's.
    pub(crate) fn trait_object_type(
        &self,
        object: &TraitObject,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        match object.trait_id {
            TraitId::User(symbol) => self.object_type_of(symbol, &object.associated, span),
            TraitId::Std(_) if let Some(item) = object.iterator_item() => {
                Some(Runtime::Iter.ty(vec![self.swift_type(item, span)?]))
            }
            TraitId::Std(std_trait) => match Standard::of(std_trait) {
                Some(standard) => Some(standard.runtime().ty(Vec::new())),
                None => self.unsupported(span, "a trait object"),
            },
        }
    }

    /// The witness of an impl for a trait object that `proof` proves by the object's vtable: the
    /// object's `Witness` for its own trait, and its `Display` or `Debug` for a supertrait of
    /// `std::fmt`'s it has itself.
    pub(crate) fn object_witness(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let (ProofSource::Vtable { supertraits }, Type::TraitObject(object)) =
            (&proof.source, &proof.trait_ref.self_ty)
        else {
            return self.unsupported(Some(span), "an impl a generic item is handed");
        };
        match (proof.trait_ref.trait_id, object.trait_id) {
            (TraitId::User(symbol), TraitId::User(_) | TraitId::Std(_)) => {
                let shape = self.object_shape_at(symbol, Some(span))?;
                if !supertraits.is_empty() || !shape.complete {
                    return self.unsupported(
                        Some(span),
                        "the impl of a trait for a trait object whose vtable does not hold all of it",
                    );
                }
                Some(
                    self.trait_object_type(object, Some(span))?
                        .member(WITNESS, Vec::new()),
                )
            }
            // A `dyn Error` is its own `Error`.
            (TraitId::Std(StdTrait::Error), TraitId::Std(StdTrait::Error))
                if supertraits.is_empty() =>
            {
                Some(Runtime::DynError.ty(Vec::new()).member("Error", Vec::new()))
            }
            // An object of the runtime's is its own `Display` or `Debug`, where it has it.
            (TraitId::Std(_), TraitId::Std(owner))
                if let Some(formatted) = Formatted::of(proof.trait_ref.trait_id)
                    && let Some(standard) = Standard::of(owner)
                    && standard.formats().contains(&formatted) =>
            {
                Some(
                    standard
                        .runtime()
                        .ty(Vec::new())
                        .member(formatted.witness(), Vec::new()),
                )
            }
            (TraitId::Std(_), TraitId::User(owner))
                if let Some(formatted) = Formatted::of(proof.trait_ref.trait_id) =>
            {
                let shape = self.object_shape_at(owner, Some(span))?;
                if supertraits.as_slice() != [formatted.trait_id()]
                    || !shape.formats.contains(&formatted)
                {
                    return self.unsupported(
                        Some(span),
                        "the formatting of a trait object by a supertrait of its trait's supertraits",
                    );
                }
                Some(
                    self.trait_object_type(object, Some(span))?
                        .member(formatted.witness(), Vec::new()),
                )
            }
            (TraitId::Std(_), TraitId::User(_) | TraitId::Std(_)) => {
                self.unsupported(Some(span), "an impl a generic item is handed")
            }
        }
    }

    /// The struct a trait object of `trait_item` is, where the Swift back end translates one.
    pub(crate) fn trait_object(&self, trait_item: &'ir Trait) -> Vec<Placed> {
        // A module that already failed has no file, and what failed would be reported again.
        if self.failed.get() {
            return Vec::new();
        }
        let Ok(shape) = self.object_shape(trait_item.symbol) else {
            return Vec::new();
        };
        self.object_declaration(&shape)
            .map(|declaration| vec![Placed::Member(declaration)])
            .unwrap_or_default()
    }
}

/// The trait object behind the boxes, pins, counted pointers, cells and references of `ty`.
pub(crate) fn object_behind(ty: &Type) -> Option<&TraitObject> {
    match ty {
        Type::TraitObject(object) => Some(object),
        Type::Reference { pointee, .. } => object_behind(pointee),
        Type::Std(StdType::Box | StdType::Pin | StdType::Rc | StdType::RefCell, held) => {
            held.first().and_then(object_behind)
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
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Host(_) => None,
    }
}
