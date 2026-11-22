//! A trait object made of a value whose impl takes a type parameter as a function: the impl's
//! witness holds the value, and gives the object's members, as the impl's generic code holds
//! them, while the code that makes the object holds them as the types the object fixes. The value
//! crosses to the impl as an argument of generic code does, by copy where it is lent shared and
//! through a view of its place where the object owns it or lends it mutably, so a write reaches
//! it; the object made at the impl's types crosses back to the maker's as one generic code gives
//! back does (`objects.rs`).

use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::generics::Generics;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{TraitObject, Type};

use super::{Instantiation, Toward};
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

mod members;

/// How a trait object made of a value whose impl takes a parameter as a function reaches the
/// impl: what the impl is instantiated at, the object at the impl's types, and the value's type
/// as the impl names it.
pub(crate) struct ImplCrossing {
    instantiation: Instantiation,
    declared: TraitObject,
    self_ty: Type,
    /// Whether the impl holds the value otherwise, and not only the object's members.
    value_crosses: bool,
    /// The impl's generics and the proofs of its bounds, which select the impls a view of an
    /// iterator the impl's witness is instantiated at meets traits of the crate's by.
    generics: Generics,
    proofs: Vec<Proof>,
}

impl ImplCrossing {
    /// Whether the impl holds the value otherwise than its maker, which the object then holds
    /// crossed.
    pub(crate) fn value_crosses(&self) -> bool {
        self.value_crosses
    }

    /// The value's type as the impl names it.
    pub(crate) fn self_ty(&self) -> &Type {
        &self.self_ty
    }
}

/// How a trait object holds the value it is made of.
#[derive(Clone, Copy)]
pub(crate) enum HeldBy {
    /// A copy, which a shared borrow lends.
    Copy,
    /// Through the place it is in: a box the object owns, or a `&mut`.
    Place,
}

impl SwiftCodegen<'_> {
    /// How a trait object of `object` made by `proof`'s impl reaches it, where the impl takes a
    /// parameter as a function that the value or the object's members name: none where the impl
    /// holds them as the maker does. A parameter of the impl bound as an iterator of such a
    /// parameter, at an iterator of the standard library's, the impl holds crossed
    /// (`handed/iterated.rs`), so the value crosses.
    pub(crate) fn impl_crossing(
        &self,
        proof: &Proof,
        object: &TraitObject,
        span: SpanId,
    ) -> Option<Option<ImplCrossing>> {
        let ProofSource::Local(symbol) = proof.source else {
            return Some(None);
        };
        let Some(implementation) = self.context.index.implementation(symbol) else {
            return Some(None);
        };
        let Some(trait_ref) = implementation.trait_ref.as_ref() else {
            return Some(None);
        };
        let Some((mut instantiation, _)) =
            self.impl_instantiation(implementation, &proof.type_arguments, span)?
        else {
            return Some(None);
        };
        instantiation.normalized =
            self.impl_normalized(implementation, proof, &instantiation, span)?;
        let mut associated = Vec::new();
        for (id, _) in &object.associated {
            associated.push((
                id.clone(),
                self.impl_member(implementation, proof, id, span)?,
            ));
        }
        let declared = TraitObject {
            trait_id: object.trait_id,
            arguments: trait_ref.arguments.clone(),
            associated,
        };
        let value_crosses = self.held_otherwise(&implementation.self_ty, &instantiation);
        let members_cross = self.held_otherwise(
            &Type::TraitObject(Box::new(declared.clone())),
            &instantiation,
        );
        Some((value_crosses || members_cross).then(|| ImplCrossing {
            instantiation,
            declared,
            self_ty: implementation.self_ty.clone(),
            value_crosses,
            generics: implementation.generics.clone(),
            proofs: proof.nested.to_vec(),
        }))
    }
}

impl Lowering<'_, '_> {
    /// `value`, what a trait object is made over, held `by`, as the impl of `crossing` holds it:
    /// a copy crossed, or a view of the place, which reads it crossed and writes it crossed back.
    pub(crate) fn toward_impl(
        &mut self,
        value: SwiftExpression,
        by: HeldBy,
        crossing: &ImplCrossing,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        self.registered_views(
            &crossing.instantiation,
            (&[&crossing.generics], &crossing.proofs),
            span,
            out,
        )?;
        match by {
            HeldBy::Copy => self.crossed(
                value,
                &crossing.self_ty,
                &crossing.instantiation,
                Toward::Callee,
                span,
                out,
            ),
            HeldBy::Place => self.crossed_place(
                value,
                &crossing.self_ty,
                &crossing.instantiation,
                Toward::Callee,
                span,
                out,
            ),
        }
    }

    /// The trait object of `crossing` as the impl holds it, and what it holds of each member.
    pub(crate) fn impl_object_type(
        &self,
        crossing: &ImplCrossing,
        span: SpanId,
    ) -> Option<SwiftType> {
        let declared = Type::TraitObject(Box::new(crossing.declared.clone()));
        let (held, _) = self.sides(&declared, &crossing.instantiation, Toward::Caller, span)?;
        Some(held)
    }

    /// `object`, made at the impl's types, as the maker holds the object: an object of the
    /// crate's through its crossed conformer, and one of the runtime's crossed as such an object
    /// generic code gives back is.
    pub(crate) fn object_given_by_impl(
        &mut self,
        object: SwiftExpression,
        crossing: &ImplCrossing,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let declared = Type::TraitObject(Box::new(crossing.declared.clone()));
        self.crossed(
            object,
            &declared,
            &crossing.instantiation,
            Toward::Caller,
            span,
            out,
        )
    }
}
