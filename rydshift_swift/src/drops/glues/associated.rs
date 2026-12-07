//! The glue of a value of an associated type of a trait of the crate's, or of one of the
//! standard library's its witness drops, through its witness.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType};

use super::defaults::member_glue_name;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;
use crate::witnesses::associated::copied;

impl SwiftCodegen<'_> {
    /// The glue type for a projection of a user trait, through the bound witness in scope.
    pub(super) fn associated_glue_type(
        &self,
        trait_ref: &TraitRef,
        associated: &AssociatedTypeId,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        let TraitId::User(symbol) = trait_ref.trait_id else {
            return Some(None);
        };
        if let Some(glue) = self.erased_glue(trait_ref, associated, span)? {
            return Some(Some(glue));
        }
        let Some(name) = self.associated_name(associated) else {
            return Some(None);
        };
        let Some(mut path) = self.context.index.path(self.context.krate, symbol) else {
            return Some(None);
        };
        let Some(protocol) = path.pop() else {
            return Some(None);
        };
        let witness = self.projection_witness_type(trait_ref, span)?;
        path.push(member_glue_name(&protocol, &name));
        Some(Some(SwiftType::Named {
            path,
            arguments: vec![witness],
        }))
    }

    /// The glue type of the associated type `associated` of the crate's trait `trait_id` that
    /// the impl `witness` is gives: the runtime's of nothing where the trait says its values have
    /// none.
    pub(crate) fn witnessed_associated_glue(
        &self,
        trait_id: TraitId,
        associated: &AssociatedTypeId,
        witness: SwiftType,
        span: SpanId,
    ) -> Option<SwiftType> {
        let Some(name) = self.associated_name(associated) else {
            self.error(
                span,
                "rydshift: an associated type of a trait of the crate's the symbol table does not name",
            );
            return None;
        };
        let (TraitId::User(symbol), Some(declaration)) =
            (trait_id, self.associated_declaration(trait_id, associated))
        else {
            self.error(
                span,
                "rydshift: an associated type of a trait of the crate's the trait does not declare",
            );
            return None;
        };
        // A value of a type generic over parameters of its own is dropped at the arguments a
        // projection of it gives, which its caller hands (`erased_glue_of`).
        if declaration.has_own_generics {
            self.error(
                span,
                "rydshift: the glue of an associated type generic over parameters of its own, asked without the arguments a projection gives it",
            );
            return None;
        }
        if copied(declaration) {
            return Some(Runtime::NoGlue.ty(vec![witness.member(&name, Vec::new())]));
        }
        let Some(mut path) = self.context.index.path(self.context.krate, symbol) else {
            self.error(span, "rydshift: a trait the Swift back end cannot name");
            return None;
        };
        let Some(protocol) = path.pop() else {
            self.error(span, "rydshift: a trait the Swift back end cannot name");
            return None;
        };
        path.push(member_glue_name(&protocol, &name));
        Some(SwiftType::Named {
            path,
            arguments: vec![witness],
        })
    }

    /// The glue of what `trait_ref`, a bound of the standard library's no glue is handed for,
    /// gives as `associated`, which its witness drops: an iterable's iterator by its own.
    pub(in crate::drops) fn witness_glue_type(
        &self,
        trait_ref: &TraitRef,
        associated: StdAssociatedType,
        span: SpanId,
    ) -> Option<SwiftType> {
        if !self.witness_drops(trait_ref, associated) {
            self.error(
                span,
                "rydshift: the glue of what a bound of the standard library's gives, which no witness in scope drops",
            );
            return None;
        }
        let witness = self.projection_witness_type(trait_ref, span)?;
        let iterable = trait_ref.trait_id == TraitId::Std(StdTrait::IntoIterator);
        if associated == StdAssociatedType::IntoIter && iterable {
            return Some(Runtime::IntoIteratorGlue.ty(vec![witness]));
        }
        self.error(
            span,
            "rydshift: the glue of what a bound of the standard library's gives, of which the runtime has none",
        );
        None
    }
}
