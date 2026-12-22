//! A trait object of a trait of the crate's is an existential of its `Object_<Trait>` protocol.
//! `Dyn_<Trait>` holds witness-generic `Boxed`, `Placed` and `Lent` conformers, which dispatch
//! directly through the impl witness and keep only the value and its drop glue. The object
//! protocol refines those of the trait's supertraits, so Swift performs an upcast itself.
//! A trait object of a trait of the standard library's is the runtime's (`standard.rs`). A struct
//! of the crate's whose last field holds a trait object is made again around it, and a shared
//! pointer, a cell or a lock of one is a view of the one it was made of (`within/`).

mod any;
mod callables;
pub(crate) mod calls;
mod declaration;
pub(crate) mod errors;
mod holding;
mod iterators;
mod layout;
pub(crate) mod made;
mod made_value;
mod payloads;
mod proved;
mod shape;
mod standard;
mod standard_kinds;
mod standard_upcasts;
mod supertrait_proofs;
pub(crate) mod upcast;
mod viewed;
mod viewed_traits;
mod vtable_witness;
pub(crate) mod within;

pub(crate) use declaration::crossed::{
    Bounded, CrossedKey, CrossedObject, CrossingWay, ORIGINAL, Slot, SlotKind, original_name,
};
pub(crate) use made::ObjectMetadata;
pub(crate) use shape::{Inherited, fixing};

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::item::Trait;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{TraitObject, Type};

use self::standard_kinds::Standard;
use super::Placed;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::runtime::dyn_witness::DynWitness;
use crate::swift::Type as SwiftType;

/// The impl of a trait for a trait object of it, declared in the object's struct.
const WITNESS: &str = "Witness";

/// Whether an object of the standard library's trait `std_trait` is the runtime's that says where
/// the value it was made of lies.
pub(crate) fn placed_standard_object(std_trait: rydshift_ir::std_item::StdTrait) -> bool {
    Standard::of(std_trait).is_some_and(Standard::placed)
}

/// The impl of `Error` for a trait object of a trait it is a supertrait of, in the object's
/// namespace, which `DynError`'s is named as too.
const ERROR_WITNESS: &str = "Error";

/// The impl of `Any` for a trait object of a trait it is a supertrait of, in the object's
/// namespace, generic at the witness of the identity of the object's type.
const ANY_WITNESS: &str = "AnyVtable";

/// The view of a trait object as the iterator it steps, in the object's namespace, where its
/// trait has `Iterator` as a supertrait: the runtime's `IteratingObject` of it is its `Iterator`.
const ITERATOR_VIEW: &str = "IteratorView";

/// What an object of a trait that stands on `Error` gives a `dyn Error` made of it to downcast
/// by: the identity of its value's type, and how it holds the value.
const ERROR_HELD: &str = "errorHeld";
/// The identity of the type of the value a trait object of the crate's was made of.
const IDENTITY_FIELD: &str = "identity";

/// A method of `Error` that an object protocol requires where `Error` is a supertrait of its
/// trait, which gives it of the error the object was made of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ErrorMethod {
    Source,
    Description,
    Cause,
}

impl ErrorMethod {
    pub(crate) const ALL: [Self; 3] = [Self::Source, Self::Description, Self::Cause];

    /// The name of the requirement.
    pub(crate) const fn requirement(self) -> &'static str {
        match self {
            Self::Source => "Error_source",
            Self::Description => "Error_description",
            Self::Cause => "Error_cause",
        }
    }

    /// The name of the method, of `DynError` and of a witness of `Error`.
    pub(crate) const fn method(self) -> &'static str {
        match self {
            Self::Source => "source",
            Self::Description => "description",
            Self::Cause => "cause",
        }
    }

    /// What it gives: an `Option<&dyn Error>`, or the `&str` of a description.
    pub(crate) fn output(self) -> SwiftType {
        match self {
            Self::Source | Self::Cause => SwiftType::Named {
                path: vec!["Swift".to_owned(), "Optional".to_owned()],
                arguments: vec![Runtime::Dyn(DynWitness::Error).ty(Vec::new())],
            },
            Self::Description => Runtime::Str.ty(Vec::new()),
        }
    }
}

/// The name of the witness of the supertrait whose path is `path`, for the object of a trait it
/// is a supertrait of, in that object's namespace.
fn supertrait_witness_name(path: &[String]) -> String {
    format!("{WITNESS}_{}", path.join("_"))
}

impl<'ir> SwiftCodegen<'ir> {
    /// What the requirements of the object protocol of the trait `symbol` are named for: the
    /// trait's path from the Swift module of the crate that declares it, which no other supertrait
    /// of an object's shares.
    fn object_trait_name(&self, symbol: SymbolId) -> Option<String> {
        let path = self
            .context
            .index
            .declared_path(self.context.krate, symbol)?;
        Some(path.join("_"))
    }

    /// The namespace of the conformers of a trait object of `symbol`, and its name.
    fn object_name(&self, symbol: SymbolId, span: Option<SpanId>) -> Option<(Vec<String>, String)> {
        let path = self.context.index.path(self.context.krate, symbol);
        let Some((name, namespace)) = path.as_deref().and_then(<[String]>::split_last) else {
            self.error_at(span, "rydshift: a trait the Swift back end cannot name");
            return None;
        };
        Some((namespace.to_vec(), format!("Dyn_{name}")))
    }

    fn object_protocol_name(
        &self,
        symbol: SymbolId,
        span: Option<SpanId>,
    ) -> Option<(Vec<String>, String)> {
        let path = self.context.index.path(self.context.krate, symbol);
        let Some((name, namespace)) = path.as_deref().and_then(<[String]>::split_last) else {
            self.error_at(span, "rydshift: a trait the Swift back end cannot name");
            return None;
        };
        Some((namespace.to_vec(), object_protocol(name)))
    }

    /// The trait of the crate's, or of a crate it links, whose object protocol Swift writes at
    /// `path`.
    pub(crate) fn object_trait_at(&self, path: &[String]) -> Option<SymbolId> {
        let (protocol, namespace) = path.split_last()?;
        self.context
            .index
            .traits()
            .map(|trait_item| trait_item.symbol)
            .find(|symbol| {
                self.context
                    .index
                    .path(self.context.krate, *symbol)
                    .is_some_and(|named| {
                        named.split_last().is_some_and(|(name, at)| {
                            at == namespace && object_protocol(name) == *protocol
                        })
                    })
            })
    }

    /// The Swift type of `object`, a trait object of a trait of the crate's: an existential of
    /// the object protocol at the types it fixes.
    fn object_type_of(&self, object: &TraitObject, span: Option<SpanId>) -> Option<SwiftType> {
        let TraitId::User(symbol) = object.trait_id else {
            self.error_at(
                span,
                "rydshift: an object of a trait of the standard library's as one of the crate's",
            );
            return None;
        };
        let shape = self.object_shape_at(symbol, span)?;
        let arguments = self.object_arguments(&shape, object, span)?;
        let (mut path, name) = self.object_protocol_name(symbol, span)?;
        path.push(name);
        Some(SwiftType::Existential(Box::new(SwiftType::Named {
            path,
            arguments,
        })))
    }

    /// The Swift type of an object of the trait `symbol` whose members, in the order its protocol
    /// names them, are each written by `member`: what a side of a generic call holds it as.
    pub(crate) fn object_type_with(
        &self,
        object: &TraitObject,
        span: SpanId,
        member: impl Fn(&Type) -> Option<SwiftType>,
    ) -> Option<SwiftType> {
        let TraitId::User(symbol) = object.trait_id else {
            return self.object_type_of(object, Some(span));
        };
        let shape = self.object_shape_at(symbol, Some(span))?;
        let mut arguments = Vec::new();
        for associated in &shape.associated {
            let Some(fixed) = associated.fixed(object) else {
                self.error(
                    span,
                    "rydshift: a trait object crossing generic code that leaves a member of its trait open",
                );
                return None;
            };
            arguments.push(member(&fixed)?);
        }
        let (mut path, name) = self.object_protocol_name(symbol, Some(span))?;
        path.push(name);
        Some(SwiftType::Existential(Box::new(SwiftType::Named {
            path,
            arguments,
        })))
    }

    fn object_arguments(
        &self,
        shape: &shape::ObjectShape<'_>,
        object: &TraitObject,
        span: Option<SpanId>,
    ) -> Option<Vec<SwiftType>> {
        let mut arguments = Vec::new();
        for associated in &shape.associated {
            let Some(ty) = associated.fixed(object) else {
                self.error_at(
                    span,
                    "rydshift: a trait object leaves a vtable-associated type open",
                );
                return None;
            };
            arguments.push(self.swift_type(&ty, span)?);
        }
        Some(arguments)
    }

    /// What the witness of `object`, whose vtable `proof` proves an impl by, is generic at: the
    /// types the object fixes but its trait does not, the glue of each it drops, and the impl of
    /// each bound of its associated types, which `proof` carries.
    fn object_witness_arguments(
        &self,
        shape: &shape::ObjectShape<'_>,
        object: &TraitObject,
        proof: &Proof,
        span: SpanId,
    ) -> Option<Vec<SwiftType>> {
        let open = || {
            shape
                .associated
                .iter()
                .filter(|associated| associated.bound.is_none())
        };
        let mut arguments = Vec::new();
        for associated in open() {
            let Some(ty) = associated.fixed(object) else {
                self.error(
                    span,
                    "rydshift: a trait object leaves a vtable-associated type open",
                );
                return None;
            };
            arguments.push(self.swift_type(&ty, Some(span))?);
        }
        for associated in open() {
            if !associated.needs_drop {
                continue;
            }
            let Some(ty) = associated.fixed(object) else {
                self.error(
                    span,
                    "rydshift: a trait object leaves a vtable-associated type open",
                );
                return None;
            };
            arguments.push(self.drop_glue_type(&ty, span)?);
        }
        for bound in self.object_associated_bounds(shape)? {
            if !self.witnessed(bound.bound) {
                continue;
            }
            let Some(bounded) = proof.nested.get(bound.proved) else {
                self.error(
                    span,
                    "rydshift: a trait object's vtable proof without the impl of a bound of its associated type",
                );
                return None;
            };
            arguments.push(self.witness_type(bounded, span)?);
            // The glue of each value the bound gives that the trait's protocol asks the witness
            // to drop: of what the impl the proof selects gives.
            for dropped in
                self.object_bound_drops(shape, &bound, &SwiftType::named("Witness", &[]), span)?
            {
                let selected =
                    self.proof_through_supertraits(bounded, &dropped.supertraits, span)?;
                let given = self.given_type(selected, dropped.associated, span)?;
                arguments.push(self.drop_glue_type(&given, span)?);
            }
        }
        for bound in self.parameter_bounds_at(shape, object, span)? {
            let proved = self.reached_proof(proof, &bound, span)?;
            arguments.push(self.witness_type(proved, span)?);
        }
        for maker in self.reached_makers(shape, object, span)? {
            arguments.push(self.made_witness(proof, &maker.made, span)?);
        }
        Some(arguments)
    }

    fn object_namespace_type(&self, symbol: SymbolId, span: Option<SpanId>) -> Option<SwiftType> {
        let (mut path, name) = self.object_name(symbol, span)?;
        path.push(name);
        Some(SwiftType::Named {
            path,
            arguments: Vec::new(),
        })
    }

    /// The Swift type of `object`, a trait object: the existential of a trait of the crate's, the
    /// runtime's iterator of an iterator trait's items, or the runtime's object of another trait
    /// of the standard library's.
    pub(crate) fn trait_object_type(
        &self,
        object: &TraitObject,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        match object.trait_id {
            TraitId::User(_) => self.object_type_of(object, span),
            TraitId::Std(_) if let Some(item) = object.iterator_item() => {
                Some(Runtime::Iter.ty(vec![self.swift_type(item, span)?]))
            }
            TraitId::Std(std_trait) => match Standard::of(std_trait) {
                Some(standard) => self.standard_object_type(standard, object, span),
                None => self.unsupported(span, "a trait object"),
            },
        }
    }

    /// The object protocol and its conformer namespace, where the Swift back end translates one.
    pub(crate) fn trait_object(&self, trait_item: &'ir Trait) -> Vec<Placed> {
        // A module that already failed has no file, and what failed would be reported again.
        if self.failed.get() {
            return Vec::new();
        }
        let Ok(shape) = self.object_shape(trait_item.symbol) else {
            return Vec::new();
        };
        self.object_declaration(&shape)
            .map(|declarations| declarations.into_iter().map(Placed::Member).collect())
            .unwrap_or_default()
    }
}

/// The name of the object protocol of the trait `name`.
fn object_protocol(name: &str) -> String {
    format!("Object_{name}")
}

/// The trait object behind the boxes, pins, `ManuallyDrop`s, counted pointers, cells, locks and
/// references of `ty`.
pub(crate) fn object_behind(ty: &Type) -> Option<&TraitObject> {
    match ty {
        Type::TraitObject(object) => Some(object),
        Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => {
            object_behind(pointee)
        }
        Type::Std(
            StdType::Box
            | StdType::Pin
            | StdType::ManuallyDrop
            | StdType::UnsafeCell
            | StdType::Rc
            | StdType::Weak
            | StdType::RefCell
            | StdType::Mutex
            | StdType::RwLock,
            held,
        ) => held.first().and_then(object_behind),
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

/// Whether an object of `object` keeps the layout of the value it was made of, which
/// `size_of_val` reads: one of a trait of the crate's, and the runtime's object of a trait of the
/// standard library's.
pub(crate) fn keeps_layout(object: &TraitObject) -> bool {
    match object.trait_id {
        TraitId::User(_) => true,
        TraitId::Std(std_trait) => Standard::of(std_trait).is_some(),
    }
}
