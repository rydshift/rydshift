//! The glue a call of a function of the crate's hands for each type parameter whose values the
//! callee may drop, and the witnesses and glues of a parameter handed a crossed iterator.

use rydshift_ir::call::{Call, Proof};
use rydshift_ir::generics::{GenericParamId, Generics, TraitRef};
use rydshift_ir::item::Function;
use rydshift_ir::symbol::SpanId;

use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::generics::callables::owning_params;
use crate::generics::handed::iterated::Iterated;
use crate::generics::type_params;
use crate::index::Owner;
use crate::swift::{Expression as SwiftExpression, Type as SwiftType};

impl Lowering<'_, '_> {
    /// The glue types a call of `function`, of `owner`, whose parent's generics are `parent`,
    /// hands after its other arguments.
    pub(super) fn call_drop_glues(
        &self,
        owner: Owner<'_>,
        function: &Function,
        parent: Option<&Generics>,
        call: &Call,
        span: SpanId,
    ) -> Option<Vec<SwiftExpression>> {
        let params = || {
            parent
                .into_iter()
                .flat_map(|generics| &generics.params)
                .chain(&function.generics.params)
        };
        // Direct functions take drop glues; witnesses hold their impl's glues.
        Some(match owner {
            Owner::Module | Owner::Inherent(_) => {
                let bounds = || {
                    parent
                        .into_iter()
                        .flat_map(|generics| &generics.bounds)
                        .chain(&function.generics.bounds)
                };
                let projections: Vec<_> = parent
                    .into_iter()
                    .flat_map(|generics| &generics.projections)
                    .chain(&function.generics.projections)
                    .cloned()
                    .collect();
                let mut owning: Vec<_> = parent.into_iter().flat_map(owning_params).collect();
                owning.extend(owning_params(&function.generics));
                let mut drops = self.module.drop_glue_arguments(
                    params(),
                    bounds(),
                    &owning,
                    &call.type_arguments,
                    span,
                )?;
                drops.extend(self.module.projected_drop_glues(
                    bounds(),
                    &projections,
                    &call.proofs,
                    span,
                )?);
                drops
            }
            // A method takes the drop glues declared by its requirement.
            Owner::TraitImpl(implementation) => {
                let held = type_params(&implementation.generics).count();
                let own = call.type_arguments.get(held..).unwrap_or_default();
                let parent = implementation
                    .generics
                    .bounds
                    .iter()
                    .filter(|bound| self.module.proof_bearing(bound))
                    .count();
                let own_proofs = call.proofs.get(parent..).unwrap_or_default();
                match self.module.declared_method(implementation, function) {
                    Some((trait_item, method)) => self.module.method_drop_glues(
                        trait_item,
                        &method.generics,
                        own,
                        own_proofs,
                        span,
                    )?,
                    None => {
                        let mut dropping_themselves = owning_params(&function.generics);
                        dropping_themselves.extend(
                            SwiftCodegen::iterated_glues(implementation, function)
                                .into_iter()
                                .map(|(param, _)| param),
                        );
                        self.module.refuse_glue_but_owning(
                            function.generics.params.iter(),
                            &dropping_themselves,
                            own,
                            span,
                        )?;
                        if self.module.hands_own_projected(implementation, function) {
                            self.module
                                .own_projected_glues(&function.generics, own_proofs, span)?
                        } else {
                            Vec::new()
                        }
                    }
                }
            }
            // A default drops its trait's type parameters through the protocol witness, and is
            // handed the drops of its own as its requirement is.
            Owner::Trait(trait_item) => {
                let held = type_params(&trait_item.generics).count();
                let parent = trait_item
                    .generics
                    .bounds
                    .iter()
                    .filter(|bound| self.module.proof_bearing(bound))
                    .count();
                self.module.method_drop_glues(
                    trait_item,
                    &function.generics,
                    call.type_arguments.get(held..).unwrap_or_default(),
                    call.proofs.get(parent..).unwrap_or_default(),
                    span,
                )?
            }
        })
    }

    /// `witnesses` and `glues`, what a call of `function`, of `owner`, whose parent's generics are
    /// `parent`, by `proofs`, hands for its bounds and its type parameters: of a crossed iterator
    /// where the call hands one for a parameter among `iterated`, and the glue of what the callee
    /// holds of each of `held`.
    pub(super) fn iterated_handed(
        &self,
        owner: Owner<'_>,
        (function, parent, proofs): (&Function, Option<&Generics>, &[Proof]),
        (iterated, held): (&[Iterated], &[(GenericParamId, SwiftType)]),
        handed: (&mut [SwiftExpression], &mut [SwiftExpression]),
        span: SpanId,
    ) -> Option<()> {
        if iterated.is_empty() && held.is_empty() {
            return Some(());
        }
        let (witnesses, glues) = handed;
        let own = &function.generics;
        let bounds: Vec<&TraitRef> = match owner {
            Owner::Module | Owner::Inherent(_) => parent
                .into_iter()
                .flat_map(|generics| &generics.bounds)
                .chain(&own.bounds)
                .collect(),
            Owner::TraitImpl(_) | Owner::Trait(_) => own.bounds.iter().collect(),
        };
        // A method of an impl or a default of a trait is proved its parent's bounds first.
        let parent_proofs = match owner {
            Owner::Module | Owner::Inherent(_) => 0,
            Owner::TraitImpl(implementation) => implementation
                .generics
                .bounds
                .iter()
                .filter(|bound| self.module.proof_bearing(bound))
                .count(),
            Owner::Trait(trait_item) => trait_item
                .generics
                .bounds
                .iter()
                .filter(|bound| self.module.proof_bearing(bound))
                .count(),
        };
        let proofs = proofs.get(parent_proofs..).unwrap_or_default();
        self.module.crossed_iterator_witnesses(
            (iterated, &self.body.objects),
            (&bounds, proofs),
            witnesses,
            span,
        )?;
        match owner {
            Owner::Module | Owner::Inherent(_) => {
                let params = parent
                    .into_iter()
                    .flat_map(|generics| &generics.params)
                    .chain(&own.params);
                self.module.crossed_iterator_glues(
                    held,
                    params,
                    bounds.iter().copied(),
                    |param| Some(param.clone()),
                    glues,
                );
            }
            // A method of an impl is handed the glues its trait's method declares, of the
            // parameter of its own at the same place.
            Owner::TraitImpl(implementation) => {
                let Some((trait_item, method)) =
                    self.module.declared_method(implementation, function)
                else {
                    return Some(());
                };
                self.module.crossed_iterator_glues(
                    held,
                    type_params(&method.generics),
                    trait_item
                        .generics
                        .bounds
                        .iter()
                        .chain(&method.generics.bounds),
                    |param| {
                        let position =
                            type_params(own).position(|own_param| own_param.id == *param)?;
                        type_params(&method.generics)
                            .nth(position)
                            .map(|declared| declared.id.clone())
                    },
                    glues,
                );
            }
            Owner::Trait(trait_item) => self.module.crossed_iterator_glues(
                held,
                type_params(own),
                trait_item.generics.bounds.iter().chain(&own.bounds),
                |param| Some(param.clone()),
                glues,
            ),
        }
        Some(())
    }
}
