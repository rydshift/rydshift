//! What a function is handed while it is generated, by what it is a member of: the glue of
//! each type parameter whose values it drops, the glue of what its bounds give, the layouts its
//! sorts read and those a call of the trait's method it meets hands it, the glue its witness
//! holds, and the constants its witness is generic at.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParamId, GenericParamKind, Generics};
use rydshift_ir::item::Function;
use rydshift_ir::std_item::StdTrait;

use super::Member;
use super::consts::HeldConst;
use crate::SwiftCodegen;
use crate::drops::glues::HeldGlue;
use crate::drops::projected::Projected;
use crate::generics::drop_glue_value_name;
use crate::layouts::LayoutScope;

impl<'ir> SwiftCodegen<'ir> {
    /// The glue value each type parameter whose values `function` may drop is handed as. A
    /// function of a module or of a type's own impl is handed the glue type of each type
    /// parameter whose values it may drop, and so is a destructor, by its type's `_drop`; a method
    /// of a trait of the crate's of each of its own its requirement takes one for, and any other
    /// trait's method of none.
    pub(super) fn member_dropped(
        &self,
        function: &'ir Function,
        member: Member<'ir>,
        parent: Option<&'ir Generics>,
    ) -> Vec<(GenericParamId, String)> {
        match member {
            Member::Module
            | Member::Inherent(_)
            | Member::Platform(_)
            | Member::TraitImpl {
                trait_id: TraitId::Std(StdTrait::Drop),
                ..
            } => self
                .dropped_params(
                    parent
                        .into_iter()
                        .flat_map(|generics| &generics.params)
                        .chain(&function.generics.params),
                    parent
                        .into_iter()
                        .flat_map(|generics| &generics.bounds)
                        .chain(&function.generics.bounds),
                )
                .into_iter()
                .map(|param| (param.id.clone(), drop_glue_value_name(&param.id)))
                .collect(),
            Member::TraitImpl { implementation, .. } => self
                .context
                .index
                .implementation(implementation)
                .map(|implementation| self.impl_method_dropped(implementation, function))
                .unwrap_or_default()
                .into_iter()
                .map(|param| (param.id.clone(), drop_glue_value_name(&param.id)))
                .collect(),
            Member::TraitDefault(trait_item) => self
                .method_dropped(trait_item, &function.generics)
                .into_iter()
                .map(|param| (param.id.clone(), drop_glue_value_name(&param.id)))
                .collect(),
        }
    }

    /// The glue `function` drops what a bound by `Iterator` or `Future` gives with: handed it
    /// as a function's, held by its witness as a member's, or by its protocol as a default's.
    pub(super) fn member_projected(
        &self,
        function: &'ir Function,
        member: Member<'ir>,
        parent: Option<&'ir Generics>,
    ) -> Vec<Projected> {
        match member {
            Member::Module
            | Member::Inherent(_)
            | Member::Platform(_)
            | Member::TraitImpl {
                trait_id: TraitId::Std(StdTrait::Drop),
                ..
            } => {
                let projections: Vec<_> = parent
                    .into_iter()
                    .flat_map(|generics| &generics.projections)
                    .chain(&function.generics.projections)
                    .cloned()
                    .collect();
                self.projected_drops(
                    parent
                        .into_iter()
                        .flat_map(|generics| &generics.bounds)
                        .chain(&function.generics.bounds),
                    &projections,
                )
            }
            // A member of a witness drops what the impl's bounds give by the glue the witness holds,
            // and what its own give, where it meets a requirement, by the glue it is handed.
            Member::TraitImpl { implementation, .. } => self
                .context
                .index
                .implementation(implementation)
                .map(|implementation| {
                    let mut projected = self.witness_projected(implementation);
                    if self.hands_own_projected(implementation, function) {
                        projected.extend(self.own_projected_drops(
                            implementation.generics.bounds.len(),
                            &function.generics,
                        ));
                    }
                    projected
                })
                .unwrap_or_default(),
            // A default drops what the trait's bounds on `Self` give by the enum of its protocol,
            // and what its own give by the glue it is handed, as the requirement is.
            Member::TraitDefault(trait_item) => {
                let mut projected = self.default_projected(trait_item);
                projected.extend(
                    self.own_projected_drops(trait_item.generics.bounds.len(), &function.generics),
                );
                projected
            }
        }
    }

    /// The layouts the sorts of `function` read. A function of a module, of a type's own impl
    /// or of a trait's defaults is handed them; a member of a witness reads those its record
    /// hands it of the witness's, as a protocol's requirement takes no more.
    pub(super) fn member_layout_scope(
        &self,
        function: &'ir Function,
        member: Member<'ir>,
    ) -> LayoutScope {
        match member {
            Member::Module
            | Member::Inherent(_)
            | Member::Platform(_)
            | Member::TraitDefault(_) => {
                LayoutScope::Function(self.needed_layouts(function.symbol))
            }
            Member::TraitImpl { implementation, .. } => LayoutScope::Member {
                site: self
                    .member_layouts(implementation, function.symbol)
                    .unwrap_or_default()
                    .to_vec(),
                witness: self.witness_needs(implementation),
            },
        }
    }

    /// The layouts each call of the trait's method that `function` meets hands it: a member of a
    /// witness of a trait of the crate's, and a default that meets the requirement itself, handed
    /// neither layouts nor constants of its own (`defaults.rs` meets it for one that is). None for
    /// any other function.
    pub(super) fn member_required(
        &self,
        function: &'ir Function,
        member: Member<'ir>,
    ) -> Vec<bool> {
        match member {
            Member::TraitImpl {
                trait_id: TraitId::User(trait_symbol),
                ..
            } => self.met_required(trait_symbol, function.symbol),
            Member::TraitDefault(trait_item)
                if self.needed_layouts(function.symbol).is_empty()
                    && !trait_item
                        .generics
                        .params
                        .iter()
                        .any(|param| matches!(param.kind, GenericParamKind::Const(_))) =>
            {
                self.met_required(trait_item.symbol, function.symbol)
            }
            Member::TraitImpl { .. }
            | Member::TraitDefault(_)
            | Member::Module
            | Member::Inherent(_)
            | Member::Platform(_) => Vec::new(),
        }
    }

    /// The glue `function` drops a value of a type parameter with that it is handed none of. A
    /// member of a witness drops a value of the impl's type parameters by the glue the witness is
    /// handed of it, and a default its `Self` by the witness it is the default of.
    pub(super) fn member_glues(
        &self,
        function: &'ir Function,
        member: Member<'ir>,
    ) -> Vec<(GenericParamId, HeldGlue)> {
        match member {
            Member::TraitImpl {
                implementation,
                trait_id,
                ..
            } if trait_id != TraitId::Std(StdTrait::Drop) => self
                .context
                .index
                .implementation(implementation)
                .map(|implementation| {
                    let mut glues = self.witness_glues(implementation);
                    glues.extend(Self::iterated_glues(implementation, function));
                    glues
                })
                .unwrap_or_default(),
            Member::TraitDefault(trait_item) => self.default_glues(trait_item),
            Member::Module
            | Member::Inherent(_)
            | Member::Platform(_)
            | Member::TraitImpl { .. } => Vec::new(),
        }
    }

    /// The constants a member of a witness reads, which the witness is generic at.
    pub(super) fn member_consts(&self, member: Member<'ir>) -> Vec<(GenericParamId, HeldConst)> {
        match member {
            Member::TraitImpl { implementation, .. } => self
                .context
                .index
                .implementation(implementation)
                .map(|implementation| self.witness_consts(implementation))
                .unwrap_or_default(),
            Member::Module
            | Member::Inherent(_)
            | Member::Platform(_)
            | Member::TraitDefault(_) => Vec::new(),
        }
    }
}
