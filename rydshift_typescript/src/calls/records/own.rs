//! The record of a bound of an associated type generic over parameters of its own, made of the
//! records of the bounds the type declares of them, and of the layouts and codecs its impl's
//! proofs need of them, which a use of it hands.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::AssociatedTypeId;

use super::super::super::TsCodegen;

impl<'a> TsCodegen<'_, 'a> {
    /// `member`, the member of the record `source` proves of a bound of `associated`, handed the
    /// record of each of `own`, the proofs of the bounds the type declares of its own
    /// parameters, that has a dictionary, then what the site `layouts` hands of the layouts and
    /// the codecs the impl's proofs need of them: the member itself where it is handed none.
    pub(super) fn own_records_handed(
        &self,
        source: &Proof,
        (associated, own, layouts): (&AssociatedTypeId, &[Option<Proof>], Option<LayoutSite>),
        member: JsExpression<'a>,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let TraitId::User(_) = source.trait_ref.trait_id else {
            return Some(member);
        };
        let Some(declaration) =
            self.index
                .user_trait(source.trait_ref.trait_id)
                .and_then(|trait_item| {
                    trait_item
                        .associated_types
                        .iter()
                        .find(|declared| declared.id == *associated)
                })
        else {
            self.error(span, "rydshift: this associated type bound is not declared");
            return None;
        };
        let mut handed = declaration
            .own_bounds
            .iter()
            .enumerate()
            .filter(|(_, bound)| self.bound_dictionary(0, bound).is_some())
            .map(|(place, _)| match own.get(place) {
                Some(Some(proof)) => self.trait_record(proof, span),
                Some(None) | None => {
                    self.error(
                        span,
                        "rydshift: a use of an associated type without the proof of a bound it declares of its own parameters",
                    );
                    None
                }
            })
            .collect::<Option<Vec<_>>>()?;
        handed.extend(self.site_layouts(layouts, span));
        handed.extend(self.site_codecs(layouts, span));
        if handed.is_empty() {
            return Some(member);
        }
        Some(self.js.call(member, handed))
    }
}
