//! A trait object of a trait of the crate's is an existential of its `Object_<Trait>` protocol.
//! `Dyn_<Trait>` holds witness-generic `Boxed`, `Placed` and `Lent` conformers, which dispatch
//! directly through the impl witness and keep only the value and its drop glue. The object
//! protocol refines those of the trait's supertraits, so Swift performs an upcast itself.
//! A trait object of a trait of the standard library's is the runtime's (`standard.rs`). A struct
//! of the crate's whose last field holds a trait object is made again around it (`fields.rs`).

mod any;
pub(crate) mod calls;
mod counted;
mod declaration;
pub(crate) mod errors;
mod fields;
mod iterators;
mod layout;
mod made;
mod shape;
mod standard;
mod standard_kinds;
mod upcast;

pub(crate) use made::ObjectMetadata;

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::item::Trait;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{TraitObject, Type};

use self::shape::Formatted;
use self::standard_kinds::Standard;
use super::Placed;
use crate::SwiftCodegen;
use crate::runtime::{Reading, Runtime};
use crate::swift::Type as SwiftType;

/// The impl of a trait for a trait object of it, declared in the object's struct.
const WITNESS: &str = "Witness";

/// The name of the witness of the supertrait whose path is `path`, for the object of a trait it
/// is a supertrait of, in that object's namespace.
fn supertrait_witness_name(path: &[String]) -> String {
    format!("{WITNESS}_{}", path.join("_"))
}

impl<'ir> SwiftCodegen<'ir> {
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
        Some((namespace.to_vec(), format!("Object_{name}")))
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
            arguments.push(self.swift_type(ty, span)?);
        }
        Some(arguments)
    }

    fn object_witness_arguments(
        &self,
        shape: &shape::ObjectShape<'_>,
        object: &TraitObject,
        span: SpanId,
    ) -> Option<Vec<SwiftType>> {
        let mut arguments = self.object_arguments(shape, object, Some(span))?;
        for associated in &shape.associated {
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
            arguments.push(self.drop_glue_type(ty, span)?);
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

    /// The witness of an impl for a trait object that `proof` proves by the object's vtable: the
    /// object's `Witness` for its own trait, and its `Display` or `Debug` for a supertrait of
    /// `std::fmt`'s it has itself.
    pub(crate) fn object_witness(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let (ProofSource::Vtable { supertraits }, Type::TraitObject(object)) =
            (&proof.source, &proof.trait_ref.self_ty)
        else {
            self.error(
                span,
                "rydshift: a vtable proof handed as a witness is not of a trait object",
            );
            return None;
        };
        match (proof.trait_ref.trait_id, object.trait_id) {
            // A supertrait's is the witness of it the object's namespace declares.
            (TraitId::User(symbol), TraitId::User(owner)) if !supertraits.is_empty() => {
                let shape = self.object_shape_at(owner, Some(span))?;
                if !shape.complete {
                    return self.unsupported(
                        Some(span),
                        "the impl of a supertrait for a trait object whose vtable does not hold all of it",
                    );
                }
                let Some(path) = self.context.index.path(self.context.krate, symbol) else {
                    self.error(
                        span,
                        "rydshift: a supertrait the Swift back end cannot name",
                    );
                    return None;
                };
                Some(self.object_namespace_type(owner, Some(span))?.member(
                    &supertrait_witness_name(&path),
                    self.object_witness_arguments(&shape, object, span)?,
                ))
            }
            (TraitId::User(symbol), TraitId::User(_) | TraitId::Std(_)) => {
                let shape = self.object_shape_at(symbol, Some(span))?;
                if !supertraits.is_empty() || !shape.complete {
                    return self.unsupported(
                        Some(span),
                        "the impl of a trait for a trait object whose vtable does not hold all of it",
                    );
                }
                Some(self.object_namespace_type(symbol, Some(span))?.member(
                    WITNESS,
                    self.object_witness_arguments(&shape, object, span)?,
                ))
            }
            // A `dyn Error` is its own `Error`.
            (TraitId::Std(StdTrait::Error), TraitId::Std(StdTrait::Error))
                if supertraits.is_empty() =>
            {
                Some(Runtime::DynError.ty(Vec::new()).member("Error", Vec::new()))
            }
            // A `dyn io::Write` dispatches through the closures captured from its concrete witness.
            (TraitId::Std(StdTrait::IoWrite), TraitId::Std(StdTrait::IoWrite))
                if supertraits.is_empty() =>
            {
                Some(
                    Runtime::DynIoWrite
                        .ty(Vec::new())
                        .member("Write", Vec::new()),
                )
            }
            // A `dyn io::Read`, `dyn io::BufRead` and `dyn io::Seek` read through the closures
            // captured from the concrete reader's witnesses; a `dyn BufRead` reads as its `Read`
            // supertrait too.
            (TraitId::Std(StdTrait::IoRead), TraitId::Std(StdTrait::IoRead))
                if supertraits.is_empty() =>
            {
                Some(
                    Runtime::Reading(Reading::DynIoRead)
                        .ty(Vec::new())
                        .member("Read", Vec::new()),
                )
            }
            (
                TraitId::Std(StdTrait::IoRead | StdTrait::BufRead),
                TraitId::Std(StdTrait::BufRead),
            ) => {
                let member = if proof.trait_ref.trait_id == TraitId::Std(StdTrait::IoRead) {
                    "Read"
                } else {
                    "BufRead"
                };
                Some(
                    Runtime::Reading(Reading::DynBufRead)
                        .ty(Vec::new())
                        .member(member, Vec::new()),
                )
            }
            (TraitId::Std(StdTrait::Seek), TraitId::Std(StdTrait::Seek))
                if supertraits.is_empty() =>
            {
                Some(
                    Runtime::Reading(Reading::DynSeek)
                        .ty(Vec::new())
                        .member("Seek", Vec::new()),
                )
            }
            // A view's object views through the concrete type's witness, and a `dyn BorrowMut`
            // borrows as its `Borrow` supertrait too; a `dyn ToString` writes through its own.
            (TraitId::Std(StdTrait::View(view)), TraitId::Std(StdTrait::View(owner)))
                if view == owner && supertraits.is_empty() =>
            {
                let standard = Standard::View(owner);
                Some(
                    self.standard_object_type(standard, object, Some(span))?
                        .member(view_witness(view), Vec::new()),
                )
            }
            (
                TraitId::Std(StdTrait::View(ViewTrait::Borrow)),
                TraitId::Std(StdTrait::View(ViewTrait::BorrowMut)),
            ) => Some(
                self.standard_object_type(
                    Standard::View(ViewTrait::BorrowMut),
                    object,
                    Some(span),
                )?
                .member(view_witness(ViewTrait::Borrow), Vec::new()),
            ),
            (TraitId::Std(StdTrait::ToString), TraitId::Std(StdTrait::ToString))
                if supertraits.is_empty() =>
            {
                Some(
                    Runtime::DynToString
                        .ty(Vec::new())
                        .member("ToString", Vec::new()),
                )
            }
            // A compound assignment's object assigns through its own witness of its operator.
            (TraitId::Std(StdTrait::Assign(op)), TraitId::Std(StdTrait::Assign(owner)))
                if op == owner =>
            {
                let Some(name) = crate::witnesses::operators::assign_name(op) else {
                    self.error(span, "rydshift: a compound assignment's object of an operator that assigns nothing");
                    return None;
                };
                Some(
                    self.standard_object_type(Standard::Assign(op), object, Some(span))?
                        .member(&name, Vec::new()),
                )
            }
            // A comparison's, a dereference's or an index's object is its own impl of its trait
            // and of the supertrait it stands on.
            (TraitId::Std(asked), TraitId::Std(owner))
                if let Some(standard) = Standard::of(owner)
                    && let Some(member) = standard.own_witness(asked) =>
            {
                Some(
                    self.standard_object_type(standard, object, Some(span))?
                        .member(member, Vec::new()),
                )
            }
            // A `dyn fmt::Write` dispatches through the closures captured from its concrete witness.
            (TraitId::Std(StdTrait::FmtWrite), TraitId::Std(StdTrait::FmtWrite))
                if supertraits.is_empty() =>
            {
                Some(
                    Runtime::DynFmtWrite
                        .ty(Vec::new())
                        .member("Write", Vec::new()),
                )
            }
            // A `dyn Hasher` dispatches through the closures captured from its concrete witness.
            (TraitId::Std(StdTrait::Hasher), TraitId::Std(StdTrait::Hasher))
                if supertraits.is_empty() =>
            {
                Some(
                    Runtime::DynHasher
                        .ty(Vec::new())
                        .member("Hasher", Vec::new()),
                )
            }
            (TraitId::Std(StdTrait::Fmt(format)), TraitId::Std(StdTrait::Fmt(owner)))
                if format == owner && supertraits.is_empty() =>
            {
                let standard = Standard::of(StdTrait::Fmt(owner))?;
                Some(
                    standard
                        .runtime()
                        .ty(Vec::new())
                        .member(Standard::format_witness(format), Vec::new()),
                )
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
                if supertraits.last() != Some(&formatted.trait_id())
                    || !shape.formats.contains(&formatted)
                {
                    return self.unsupported(
                        Some(span),
                        "the formatting of a trait object by a supertrait of its trait's supertraits",
                    );
                }
                Some(self.object_namespace_type(owner, Some(span))?.member(
                    formatted.witness(),
                    self.object_arguments(&shape, object, Some(span))?,
                ))
            }
            (TraitId::Std(_), TraitId::User(_) | TraitId::Std(_)) => {
                self.unsupported(Some(span), "an impl a generic item is handed")
            }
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

/// The trait object behind the boxes, pins, `ManuallyDrop`s, counted pointers, cells, locks and
/// references of `ty`.
pub(crate) fn object_behind(ty: &Type) -> Option<&TraitObject> {
    match ty {
        Type::TraitObject(object) => Some(object),
        Type::Reference { pointee, .. } => object_behind(pointee),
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

/// The name of the witness of `view` an object of the runtime's holds.
const fn view_witness(view: ViewTrait) -> &'static str {
    match view {
        ViewTrait::AsRef => "AsRef",
        ViewTrait::Borrow => "Borrow",
        ViewTrait::AsMut => "AsMut",
        ViewTrait::BorrowMut => "BorrowMut",
    }
}
