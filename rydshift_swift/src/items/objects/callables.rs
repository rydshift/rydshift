//! A trait object of a trait with a supertrait of the function traits: its vtable holds the
//! function the value it was made of is, the `Owning` a `dyn Fn…` is, which each conformer keeps
//! from where the object was made and the object protocol gives. A call of the object, an upcast
//! of it to the function's object and a borrow of it handed as a callable are that function.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::item::Trait;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{
    AssociatedTypeId, CallerTracking, Captures, Cloning, StdAssociatedType, TraitObject, Ty, Type,
    Tys,
};

use super::made::{Made, Pointer, unwritten};
use super::shape::{Inherited, ObjectShape, fixing, inherited_object};
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::generics::callables::callable;
use crate::runtime::Runtime;
use crate::runtime::owning::owning_of;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::mutable_reference_is_object;

/// A supertrait of the function traits a trait object's trait has.
pub(crate) struct ObjectCallable {
    /// The bound it is among the trait's bounds, which names what holds it.
    pub(crate) witness: String,
    pub(crate) kind: StdTrait,
    /// The function, of the trait's own types.
    pub(crate) function: Type,
}

/// The function `supertrait`, a bound of `trait_item` by a function trait, is: what it takes, the
/// tuple its argument is, and what it gives, which the trait binds the `Output` of `FnOnce` to.
pub(super) fn object_callable(
    trait_item: &Trait,
    supertrait: &TraitRef,
    witness: String,
) -> Option<ObjectCallable> {
    let TraitId::Std(kind) = supertrait.trait_id else {
        return None;
    };
    if !callable(supertrait.trait_id) {
        return None;
    }
    let params = match supertrait.types().next() {
        Some(Type::Tuple(params)) => params.clone(),
        Some(Type::Unit) | None => Tys::new(Vec::new()),
        Some(other) => Tys::new(vec![other.clone()]),
    };
    let output = trait_item
        .generics
        .projections
        .iter()
        .find(|equality| {
            matches!(&equality.projection, Type::Projection { trait_ref, associated }
                if *associated == AssociatedTypeId::Std(StdAssociatedType::Output)
                    && trait_ref.self_ty == supertrait.self_ty
                    && callable(trait_ref.trait_id))
        })
        .map_or(Type::Unit, |equality| equality.value.clone());
    Some(ObjectCallable {
        witness,
        kind,
        function: Type::Function {
            params,
            output: Ty::new(output),
            captures: Captures::Unknown,
            cloning: Cloning::Shares,
            caller: CallerTracking::Own,
        },
    })
}

/// The object protocol's requirement that gives the function of the supertrait the trait
/// `trait_name` has as its bound `witness`.
pub(super) fn callable_requirement(trait_name: &str, witness: &str) -> String {
    format!("{trait_name}_callable{witness}")
}

/// The field of each conformer that holds it.
pub(super) fn callable_field(trait_name: &str, witness: &str) -> String {
    format!("callable_{trait_name}_{witness}")
}

/// A function supertrait an object's trait has, directly or through supertraits of the crate's.
pub(super) struct ReachedCallable {
    pub(super) declaring: SymbolId,
    pub(super) trait_name: String,
    pub(super) witness: String,
    pub(super) kind: StdTrait,
    /// The function, at the types of the object it was reached from.
    pub(super) function: Type,
}

impl ReachedCallable {
    pub(super) fn requirement(&self) -> String {
        callable_requirement(&self.trait_name, &self.witness)
    }

    pub(super) fn field(&self) -> String {
        callable_field(&self.trait_name, &self.witness)
    }
}

impl SwiftCodegen<'_> {
    /// Each function supertrait `shape`'s trait has, directly or through supertraits of the
    /// crate's, at the types `object`, an object of the trait, fixes, once each.
    pub(super) fn reached_callables(
        &self,
        shape: &ObjectShape<'_>,
        object: &TraitObject,
        place: SpanId,
    ) -> Option<Vec<ReachedCallable>> {
        let mut reached = Vec::new();
        self.reach_callables(shape, object, place, &mut reached)?;
        Some(reached)
    }

    fn reach_callables(
        &self,
        shape: &ObjectShape<'_>,
        object: &TraitObject,
        place: SpanId,
        reached: &mut Vec<ReachedCallable>,
    ) -> Option<()> {
        let trait_name = self.object_trait_name(shape.symbol)?;
        for held in &shape.callables {
            if reached
                .iter()
                .any(|seen| seen.declaring == shape.symbol && seen.witness == held.witness)
            {
                continue;
            }
            reached.push(ReachedCallable {
                declaring: shape.symbol,
                trait_name: trait_name.clone(),
                witness: held.witness.clone(),
                kind: held.kind,
                function: fixing(&held.function, shape.symbol, &shape.associated, object),
            });
        }
        let trait_item = self.context.index.trait_item(shape.symbol)?;
        for supertrait in &shape.supertraits {
            let Inherited::User(symbol) = supertrait.inherited else {
                continue;
            };
            let inherited_shape = self.object_shape_at(symbol, Some(place))?;
            let inherited_trait = self.context.index.trait_item(symbol)?;
            let inherited = inherited_object(
                shape,
                object,
                &inherited_shape,
                &supertrait.trait_ref,
                &trait_item.generics.projections,
                &inherited_trait.generics.projections,
            );
            self.reach_callables(&inherited_shape, &inherited, place, reached)?;
        }
        Some(())
    }

    /// The function of an object of a trait of the crate's of `ty`, where its trait has a
    /// function supertrait: the first it reaches.
    pub(super) fn object_callable_of(&self, ty: &Type, place: SpanId) -> Option<ReachedCallable> {
        let Type::TraitObject(object) = object_held(ty)? else {
            return None;
        };
        let TraitId::User(symbol) = object.trait_id else {
            return None;
        };
        let shape = self.object_shape(symbol).ok()?;
        self.reached_callables(&shape, object, place)?
            .into_iter()
            .next()
    }
}

impl SwiftCodegen<'_> {
    /// Whether `ty` is a reference to or a box of an object whose trait has a function
    /// supertrait, which is called as the function it holds.
    pub(crate) fn holds_callable(&self, ty: &Type, place: SpanId) -> bool {
        self.object_callable_of(ty, place).is_some()
    }

    /// The type of the function an object of `ty` holds, behind the same pointer, where `ty` is
    /// a reference to or a box of an object whose trait has a function supertrait.
    pub(crate) fn function_behind_object(&self, ty: &Type, place: SpanId) -> Option<Type> {
        let function = self.object_callable_of(ty, place)?.function;
        fn behind(ty: &Type, function: Type) -> Type {
            match ty {
                Type::Reference { mutable, pointee } => Type::Reference {
                    mutable: *mutable,
                    pointee: Ty::new(behind(pointee, function)),
                },
                Type::Std(rydshift_ir::std_item::StdType::Box, held) => Type::Std(
                    rydshift_ir::std_item::StdType::Box,
                    Tys::new(
                        held.first()
                            .map(|inner| vec![behind(inner, function.clone())])
                            .unwrap_or_default(),
                    ),
                ),
                Type::Unit
                | Type::RawPointer { .. }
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
                | Type::TraitObject(_)
                | Type::Host(_) => function,
            }
        }
        Some(behind(ty, function))
    }
}

/// The trait object `ty` holds behind references and a box, where it holds one.
fn object_held(ty: &Type) -> Option<&Type> {
    match ty {
        Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => object_held(pointee),
        Type::Std(rydshift_ir::std_item::StdType::Box, held) => object_held(held.first()?),
        Type::TraitObject(_) => Some(ty),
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

impl Lowering<'_, '_> {
    /// The function each function supertrait of an object of `symbol`, `object`, is, of the value
    /// `made` holds: the `Owning` it is, or one of the function with nothing to drop, which hands
    /// a tracked one its locations.
    pub(super) fn object_callables(
        &mut self,
        symbol: SymbolId,
        made: &Made<'_>,
        object: &TraitObject,
        span: SpanId,
    ) -> Option<Vec<SwiftExpression>> {
        let shape = self.module.object_shape_at(symbol, Some(span))?;
        let reached = self.module.reached_callables(&shape, object, span)?;
        let mut functions = Vec::new();
        for callable in reached {
            // A box of a function is the function's `Owning`.
            if matches!(made.pointer, Pointer::Boxed) {
                functions.push(made.held.clone());
                continue;
            }
            let held = match made.pointer {
                Pointer::Mutable if !mutable_reference_is_object(made.concrete) => {
                    made.held.clone().member("value")
                }
                Pointer::Mutable | Pointer::Shared | Pointer::Boxed => made.held.clone(),
            };
            let borrowed = Type::Reference {
                mutable: false,
                pointee: Ty::new(made.concrete.clone()),
            };
            let function = if self.module.takes_locations(&borrowed) {
                let mut body = Vec::new();
                let located =
                    self.trait_object_callable(held, &borrowed, callable.kind, span, &mut body)?;
                body.push(Statement::Return(Some(owning_of(located))));
                SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: None,
                    output: self.ty(&callable.function, span)?,
                    body,
                }
                .call(Vec::new())
            } else if self.module.is_owning(made.concrete) {
                held
            } else {
                owning_of(held)
            };
            functions.push(function);
        }
        Some(functions)
    }

    /// The function of the object `value`, of `ty`, a reference to or a box of an object whose
    /// trait has a function supertrait, behind the same pointer as it.
    pub(crate) fn object_function(
        &mut self,
        value: SwiftExpression,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Some(callable) = self.module.object_callable_of(ty, span) else {
            self.module.error(
                span,
                "rydshift: a call of a trait object whose trait has no function supertrait",
            );
            return None;
        };
        let object = self.object_base(Some(ty), value, span)?;
        Some(object.member(&callable.requirement()).call(Vec::new()))
    }
}

impl Lowering<'_, '_> {
    /// What the conformer of an object made over `made`, a function value, holds of it, where
    /// the impl `proof` selects is one for every function, whose witness holds the function as
    /// generic code that takes it does: its `Owning`, handed locations, behind the pointer the
    /// object holds it by. `None` where the impl is of the value's own type.
    pub(super) fn object_function_value(
        &mut self,
        made: &Made<'_>,
        proof: &Proof,
        witness: &SwiftType,
        span: SpanId,
    ) -> Option<Option<SwiftExpression>> {
        let blanket = match &proof.source {
            ProofSource::Local(implementation) => self
                .module
                .context
                .index
                .implementation(*implementation)
                .is_some_and(|implementation| matches!(implementation.self_ty, Type::Parameter(_))),
            ProofSource::Standard
            | ProofSource::Builtin
            | ProofSource::Vtable { .. }
            | ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. }
            | ProofSource::TypeIdentity(_)
            | ProofSource::HandedTypeIdentity(_)
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_)
            | ProofSource::Platform
            | ProofSource::OpaqueZip => false,
        };
        if !blanket || self.module.callable_signature(made.concrete).is_none() {
            return Some(None);
        }
        let mut body = Vec::new();
        let handed = match made.pointer {
            // A box of a function is the function's `Owning`.
            Pointer::Boxed => {
                self.handed_owning(made.held.clone(), made.concrete, span, &mut body)?
            }
            Pointer::Mutable if !mutable_reference_is_object(made.concrete) => self
                .handed_function(
                    made.held.clone().member("value"),
                    made.concrete,
                    span,
                    &mut body,
                )?,
            Pointer::Mutable | Pointer::Shared => {
                self.handed_function(made.held.clone(), made.concrete, span, &mut body)?
            }
        };
        let value_type = witness.clone().member("Value", Vec::new());
        let (held, held_type) = match made.pointer {
            Pointer::Boxed => (
                Runtime::Box.value().call(vec![handed]),
                Runtime::Box.ty(vec![value_type]),
            ),
            Pointer::Shared => (handed, value_type),
            // Rust never writes through a borrow of an unsized object, so the place is the
            // function's, read.
            Pointer::Mutable => (
                unwritten(handed, value_type.clone()),
                Runtime::MutRef.ty(vec![value_type]),
            ),
        };
        if body.is_empty() {
            return Some(Some(held));
        }
        body.push(Statement::Return(Some(held)));
        Some(Some(
            SwiftExpression::Closure {
                params: Vec::new(),
                throws: None,
                output: held_type,
                body,
            }
            .call(Vec::new()),
        ))
    }
}
