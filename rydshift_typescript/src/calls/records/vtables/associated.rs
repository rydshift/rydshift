//! What the record of a trait of the crate's of a trait object holds of the associated types the
//! object names: the glue of each, and the record of each bound its trait declares of it, which
//! the vtable proof carries.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::item::Trait;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::TsCodegen;
use crate::calls::records::members::runtime_bound;
use crate::calls::records::supertraits::is_own_record;
use crate::drops::carries_associated_glue;
use crate::items::substitutions::substitute_trait_ref;

impl<'a> TsCodegen<'_, 'a> {
    /// The members of the record of `trait_ref`, a trait of the crate's declared by `declaration`
    /// whose `Self` is a trait object, for the associated types the object names, as an impl's
    /// record holds them (`impl_records/value/extras.rs`).
    pub(super) fn object_associated_members(
        &self,
        declaration: &Trait,
        trait_ref: &TraitRef,
        vtable: &Proof,
        span: SpanId,
    ) -> Option<Vec<(String, JsExpression<'a>)>> {
        let Type::TraitObject(object) = &trait_ref.self_ty else {
            return Some(Vec::new());
        };
        let mut members = Vec::new();
        for associated in &declaration.associated_types {
            let Some((_, value)) = object
                .associated
                .iter()
                .find(|(id, _)| *id == associated.id)
            else {
                continue;
            };
            if carries_associated_glue(trait_ref.trait_id)
                && let Some(glue) = self.drop_function(value)
            {
                members.push((self.associated_drop_member_name(&associated.id)?, glue));
            }
            for (bound_index, bound) in associated.bounds.iter().enumerate() {
                if !runtime_bound(bound.trait_id)
                    || trait_ref.trait_id == TraitId::Std(StdTrait::BuildHasher)
                {
                    continue;
                }
                let arguments = substitute_trait_ref(bound, declaration, trait_ref).arguments;
                let candidates = || {
                    vtable.nested.iter().filter(|proof| {
                        proof.trait_ref.trait_id == bound.trait_id
                            && proof.trait_ref.self_ty == *value
                    })
                };
                let Some(proof) = candidates()
                    .find(|proof| proof.trait_ref.arguments == arguments)
                    .or_else(|| candidates().next())
                else {
                    self.error(
                        span,
                        "rydshift: a trait object's proof without the proof of a bound of an associated type it names",
                    );
                    return None;
                };
                let mut record = self.trait_record(proof, span)?;
                let supertraits = proof
                    .supertraits
                    .iter()
                    .enumerate()
                    .filter(|(_, nested)| runtime_bound(nested.trait_ref.trait_id))
                    .filter(|(_, nested)| {
                        !is_own_record(proof.trait_ref.trait_id, nested.trait_ref.trait_id)
                    })
                    .map(|(index, nested)| {
                        Some((
                            self.proved_supertrait_member(
                                proof.trait_ref.trait_id,
                                index,
                                nested.trait_ref.trait_id,
                                span,
                            )?,
                            self.trait_record(nested, span)?,
                        ))
                    })
                    .collect::<Option<Vec<_>>>()?;
                if !supertraits.is_empty() {
                    record = self.js.object_with_spread(record, supertraits);
                }
                members.push((
                    self.associated_bound_member_name(&associated.id, bound_index)?,
                    record,
                ));
            }
        }
        Some(members)
    }
}
