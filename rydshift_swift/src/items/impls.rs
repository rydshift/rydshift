//! Impls: an impl of no trait adds its functions to its type (`inherent.rs`), and a trait impl is
//! a witness of its trait, generic at the type parameters and the witnesses of the bounds the impl
//! declares, its constants (`consts.rs`), the layouts its record is handed and the glue of each
//! type parameter whose values it drops, whose methods are the impl's. It names what its trait's
//! protocol leaves to each impl (`associated.rs`).
use rydshift_ir::call::TraitId;
use rydshift_ir::host::HostProtocol;
use rydshift_ir::host::swift::conformance::{ConformanceKind, SwiftConformance};
use rydshift_ir::item::{Impl, RequirementCaller};
use rydshift_ir::provided::ProvidedMethod;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType};

use super::names::tracked_requirement;
use super::shims::{dropping_overload, located_overload};
use super::{Member, Placed};
use crate::SwiftCodegen;
use crate::drops::glues::VALUE;
use crate::generics::callables::{ErasedOf, erased};
use crate::generics::{Protocol, type_params};
use crate::host::direct::DirectConformance;
use crate::items::projected::{projected_drop_parameter, projected_parameter};
use crate::layouts::LayoutScope;
use crate::provided::CARRIED;
use crate::runtime::Runtime;
use crate::swift::{Declaration, Generic, Relation, Requirement, Type as SwiftType};

mod adapted;
mod associated;
mod erased_associated;
mod owned;

use owned::{declared_name, owns};

impl<'ir> SwiftCodegen<'ir> {
    pub(crate) fn implementation(&self, implementation: &'ir Impl) -> Option<Vec<Placed>> {
        match &implementation.trait_ref {
            Some(trait_ref) => self.trait_impl(implementation, trait_ref.trait_id),
            None => self.inherent_impl(implementation),
        }
    }

    /// The witness of a trait impl, generic at each projection its self type holds that its
    /// bounds do not prove, which its members name as those parameters.
    fn trait_impl(&self, implementation: &'ir Impl, trait_id: TraitId) -> Option<Vec<Placed>> {
        let projections = self.witness_projections(implementation);
        self.holding_projections(&projections, || {
            self.held_trait_impl(implementation, trait_id, projections.len())
        })
    }

    fn held_trait_impl(
        &self,
        implementation: &'ir Impl,
        trait_id: TraitId,
        projections: usize,
    ) -> Option<Vec<Placed>> {
        let renamed = self.impl_parameter_renames(implementation, trait_id);
        let outer = self.renamed.replace(renamed);
        let made = self.held_trait_impl_named(implementation, trait_id, projections);
        self.renamed.replace(outer);
        made
    }

    /// Names of an impl's parameters that would otherwise hide its trait's associated types.
    fn impl_parameter_renames(
        &self,
        implementation: &Impl,
        trait_id: TraitId,
    ) -> Vec<(rydshift_ir::generics::GenericParamId, String)> {
        let TraitId::User(symbol) = trait_id else {
            return Vec::new();
        };
        let Some(trait_item) = self.context.index.trait_item(symbol) else {
            return Vec::new();
        };
        let associated: Vec<String> = trait_item
            .associated_types
            .iter()
            .filter_map(|declaration| self.associated_name(&declaration.id))
            .collect();
        let mut occupied: Vec<String> = type_params(&implementation.generics)
            .map(|param| crate::types::parameter(&param.id))
            .chain(associated.iter().cloned())
            .collect();
        let mut renamed = Vec::new();
        for param in type_params(&implementation.generics) {
            let name = crate::types::parameter(&param.id);
            if !associated.contains(&name) {
                continue;
            }
            let mut replacement = format!("_ImplParam{}", param.id.index);
            while occupied.contains(&replacement) {
                replacement.push('_');
            }
            occupied.push(replacement.clone());
            renamed.push((param.id.clone(), replacement));
        }
        renamed
    }

    fn held_trait_impl_named(
        &self,
        implementation: &'ir Impl,
        trait_id: TraitId,
        projections: usize,
    ) -> Option<Vec<Placed>> {
        let span = self.symbol_span(implementation.symbol);
        let Some(place) = span else {
            self.error_unplaced("rydshift: a trait impl with no place in the source");
            return None;
        };
        // A marker trait has no protocol, except `Copy`: its witness remakes closure state.
        if let TraitId::Std(std_trait) = trait_id
            && std_trait.is_marker()
            && std_trait != StdTrait::Copy
        {
            return Some(Vec::new());
        }
        let trait_item = match trait_id {
            TraitId::User(symbol) => self.context.index.trait_item(symbol),
            TraitId::Std(_) => None,
        };
        let conformance = trait_item.and_then(|trait_item| trait_item.host.as_ref());
        // A generated protocol leaves its associated members to each impl. An adapter trait uses
        // the same members for its parameters and witnessed supertraits.
        let declared = trait_item.filter(|trait_item| {
            trait_item.host.as_ref().is_none_or(|host| {
                matches!(host, HostProtocol::Swift(conformance) if conformance.kind == ConformanceKind::Adapter)
            })
        });
        // No trait of the standard library's declares a constant, and the driver refuses one in
        // a trait standing for a protocol of Swift's.
        if declared.is_none()
            && let Some(constant) = implementation.associated_constants.first()
        {
            self.error_at(
                self.symbol_span(constant.symbol).or(span),
                "rydshift: an associated constant of an impl of a trait that declares none",
            );
            return None;
        }
        let mut members = Vec::new();
        // A type that conforms to a protocol of Swift's itself is no witness of the trait.
        let conforms = match (conformance, self.protocol(trait_id, place)?) {
            (
                Some(HostProtocol::Swift(SwiftConformance {
                    kind: ConformanceKind::Direct,
                    ..
                })),
                _,
            )
            | (_, Protocol::Unwitnessed) => Vec::new(),
            // An iterator's witness drops what the defaults of `Iterator` pass over.
            (_, Protocol::Of(_)) if trait_id == TraitId::Std(StdTrait::Iterator) => {
                vec![Runtime::IteratorImplWitness.ty(Vec::new())]
            }
            (_, Protocol::Of(protocol)) => vec![protocol],
        };
        // What the witness names of its protocol is written where the impl's bounds are in scope,
        // which the types it names may project through.
        members.extend(self.impl_scoped(implementation, || {
            self.named_types(implementation, trait_id, place)
        })?);
        // A witness of a trait of the standard library's names what its runtime protocol leaves
        // to each impl.
        members.extend(self.impl_scoped(implementation, || {
            self.library_members(implementation, trait_id, place)
        })?);
        if let Some(trait_item) = declared {
            members.extend(self.impl_scoped(implementation, || {
                self.associated_members(implementation, trait_item, place)
            })?);
        }
        let declared_trait = declared;
        // The provided methods of an iterator trait the impl writes its own of, which a call
        // through a bound asks the witness about.
        let mut owned = Vec::new();
        for function in &implementation.functions {
            let declared = self.function(
                function,
                Member::TraitImpl {
                    implementation: implementation.symbol,
                    parent: &implementation.generics,
                    trait_id,
                },
            )?;
            // A tracked method also has the untracked overload its protocol requires. A method
            // of a trait that only some impl tracks meets both of that protocol's requirements.
            if let Some(requirement) = function.requirement {
                members.extend(self.caller_members(&declared, requirement, function.caller)?);
            }
            if let Some(trait_item) = declared_trait {
                members.extend(self.impl_scoped(implementation, || {
                    self.adapted_members(implementation, trait_item, function, &declared)
                })?);
            }
            if function.declared.is_some()
                && let TraitId::Std(std_trait) = trait_id
                && self
                    .context
                    .index
                    .item_name(self.context.krate, function.symbol)
                    .and_then(|name| ProvidedMethod::of(std_trait, &name))
                    .is_some_and(|method| !CARRIED.contains(&method))
            {
                members.extend(self.impl_scoped(implementation, || {
                    self.provided_members(implementation, function, &declared)
                })?);
                owned.extend(declared_name(&declared));
            }
            // A requirement of the runtime's that takes the location is met, for a method that
            // tracks none, by one that drops it.
            if let TraitId::Std(_) = trait_id
                && !function.caller.tracks()
                && self
                    .context
                    .index
                    .item_name(self.context.krate, function.symbol)
                    .is_some_and(|name| tracked_requirement(trait_id, &name))
            {
                members.extend(located_overload(&declared));
            }
            // `from_residual` is required of a call that hands no location too, which one that
            // tracks its caller meets with its definition, as rustc's shim does.
            if trait_id == TraitId::Std(StdTrait::FromResidual) && function.caller.tracks() {
                members.extend(self.caller_members(
                    &declared,
                    RequirementCaller::Own,
                    function.caller,
                )?);
            }
            if let TraitId::Std(std_trait) = trait_id
                && std_trait != StdTrait::Drop
                && let Some(adapter) = self.standard_inout_adapter(function, &declared)
            {
                if self
                    .context
                    .index
                    .item_name(self.context.krate, function.symbol)
                    .is_some_and(|name| tracked_requirement(trait_id, &name))
                {
                    members.extend(located_overload(&adapter));
                }
                // The adapter of a tracked method meets the requirement that takes no location
                // too, with the definition, as the method itself does.
                if function.caller.tracks() {
                    members.extend(self.caller_members(
                        &adapter,
                        RequirementCaller::Own,
                        function.caller,
                    )?);
                }
                // An impl's own `extend_one` meets the requirement handed the item's drop too.
                if std_trait == StdTrait::Extend
                    && self
                        .context
                        .index
                        .item_name(self.context.krate, function.symbol)
                        .is_some_and(|name| name == "extend_one")
                {
                    members.extend(dropping_overload(&adapter));
                }
                members.push(adapter);
            }
            members.push(declared);
        }
        if !owned.is_empty() {
            members.push(owns(&owned));
        }
        // Each default handed constants or layouts the impl takes is reached through a member that
        // hands it those the impl gives its trait and its record holds, and each method that takes
        // an object where its requirement takes a `MutRef` through one that hands it the object.
        if let Some(trait_item) = declared {
            members.extend(self.impl_scoped(implementation, || {
                self.laid_defaults(implementation, trait_item, place)
            })?);
            members.extend(self.lent_members(implementation, trait_item, place)?);
        }
        // An impl of a trait that stands for a protocol of Swift's has its adapter, or makes its
        // type conform.
        let mut placed = Vec::new();
        if let Some(HostProtocol::Swift(conformance)) = conformance {
            match conformance.kind {
                ConformanceKind::Adapter => {
                    members.extend(self.adapter_members(implementation, conformance, place)?);
                }
                ConformanceKind::Direct => {
                    match self.direct_conformance(implementation, conformance, place)? {
                        DirectConformance::Placed(conformance) => placed.push(conformance),
                        DirectConformance::Member(conformance) => members.push(conformance),
                    }
                }
            }
        }
        let mut witnesses = self.impl_scoped(implementation, || {
            self.type_parameters(&implementation.generics)
        });
        self.impl_scoped(implementation, || {
            self.bound_witnesses(&implementation.generics, 0, place, &mut witnesses)
        })?;
        let (consts, given) = self.witness_const_generics(implementation, place)?;
        witnesses.generics.extend(consts);
        witnesses.requirements.extend(given);
        witnesses
            .generics
            .extend(self.witness_layout_generics(implementation.symbol));
        let (glues, glued) = self.witness_drop_generics(implementation);
        witnesses.generics.extend(glues);
        witnesses.requirements.extend(glued);
        let (projected, held) = self.impl_scoped(implementation, || {
            self.witness_projected_generics(implementation, place)
        })?;
        witnesses.generics.extend(projected);
        witnesses.requirements.extend(held);
        witnesses
            .generics
            .extend((0..projections).map(|index| Generic {
                name: projected_parameter(index),
                conforms: None,
            }));
        for index in 0..projections {
            witnesses.generics.push(Generic {
                name: projected_drop_parameter(index),
                conforms: Some(Runtime::DropGlue.ty(Vec::new())),
            });
            witnesses.requirements.push(Requirement {
                left: SwiftType::named(&projected_drop_parameter(index), &[])
                    .member("Value", Vec::new()),
                relation: Relation::Same,
                right: SwiftType::named(&projected_parameter(index), &[]),
            });
        }
        placed.push(Placed::Member(Declaration::Witness {
            name: self
                .context
                .index
                .item_name(self.context.krate, implementation.symbol)?,
            generics: witnesses.generics,
            conforms,
            requirements: witnesses.requirements,
            members,
        }));
        Some(placed)
    }
}

impl<'ir> SwiftCodegen<'ir> {
    /// What the witness of `implementation`, an impl of `trait_id`, names of its trait's protocol
    /// beside its methods: its `Value`, and the types a protocol of the standard library's leaves
    /// to each impl, with the drop of what an operator gives.
    fn named_types(
        &self,
        implementation: &'ir Impl,
        trait_id: TraitId,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let span = Some(place);
        let mut members = Vec::new();
        members.push(Declaration::TypeAlias {
            name: "Value".to_owned(),
            ty: self.swift_type(&implementation.self_ty, span)?,
        });
        if let TraitId::Std(StdTrait::PartialEq | StdTrait::PartialOrd) = trait_id {
            let other = implementation
                .trait_ref
                .as_ref()
                .and_then(|trait_ref| trait_ref.arguments.first())
                .unwrap_or(&implementation.self_ty);
            members.push(Declaration::TypeAlias {
                name: "Other".to_owned(),
                ty: self.swift_type(other, span)?,
            });
        }
        // An iterator's witness names the type of its items.
        if trait_id == TraitId::Std(StdTrait::Iterator) {
            let Some(item) = implementation
                .associated_types
                .iter()
                .find(|associated| associated.id == AssociatedTypeId::Std(StdAssociatedType::Item))
            else {
                self.error(place, "rydshift: an impl of `Iterator` without its `Item`");
                return None;
            };
            members.push(Declaration::TypeAlias {
                name: "Item".to_owned(),
                ty: self.swift_type(&item.ty, span)?,
            });
            // Rust's defaults drop each item they pass over, and the iterator they take.
            members.push(self.associated_drop_function("Item", &item.ty, place)?);
            members.push(self.associated_drop_function(VALUE, &implementation.self_ty, place)?);
        }
        // A future's witness names what it gives.
        if trait_id == TraitId::Std(StdTrait::Future) {
            let Some(output) = implementation.associated_types.iter().find(|associated| {
                associated.id == AssociatedTypeId::Std(StdAssociatedType::Output)
            }) else {
                self.error(place, "rydshift: an impl of `Future` without its `Output`");
                return None;
            };
            members.push(Declaration::TypeAlias {
                name: "Output".to_owned(),
                ty: self.swift_type(&output.ty, span)?,
            });
        }
        // An operator's witness names what it takes on its right and what it gives.
        if let TraitId::Std(StdTrait::Binary(_) | StdTrait::Assign(_)) = trait_id {
            let rhs = implementation
                .trait_ref
                .as_ref()
                .and_then(|trait_ref| trait_ref.arguments.first())
                .unwrap_or(&implementation.self_ty);
            members.push(Declaration::TypeAlias {
                name: "Rhs".to_owned(),
                ty: self.swift_type(rhs, span)?,
            });
        }
        if let TraitId::Std(StdTrait::Binary(_) | StdTrait::Unary(_)) = trait_id {
            let Some(output) = implementation.associated_types.iter().find(|associated| {
                associated.id == AssociatedTypeId::Std(StdAssociatedType::Output)
            }) else {
                self.error(
                    place,
                    "rydshift: an impl of an operator without its `Output`",
                );
                return None;
            };
            members.push(Declaration::TypeAlias {
                name: "Output".to_owned(),
                ty: self.swift_type(&output.ty, span)?,
            });
            // Generic code drops what the operator gives through its witness.
            members.push(self.given_drop_member(StdAssociatedType::Output, &output.ty, place)?);
        }
        // An `Ord` impl's defaults compare by the crate's `PartialOrd` of the same type.
        if trait_id == TraitId::Std(StdTrait::Ord) {
            members.push(Declaration::TypeAlias {
                name: "Comparing".to_owned(),
                ty: self.partial_ord_witness(implementation, place)?,
            });
        }
        members.extend(self.standard_members(implementation, trait_id, place)?);
        Some(members)
    }

    /// What `make` makes where the bounds of `implementation` are in scope, as they are in its
    /// witness, with the constants, the layouts and the glues the witness is generic at.
    fn impl_scoped<Made>(&self, implementation: &'ir Impl, make: impl FnOnce() -> Made) -> Made {
        let generics = &implementation.generics;
        let bounds = self
            .bounds
            .replace(generics.bounds.iter().cloned().enumerate().collect());
        let pinned = self.pinned.replace(generics.projections.clone());
        let functions = self.erased.replace(erased(generics, ErasedOf::Parent));
        let dropping = self.dropping.replace(Vec::new());
        let layouts = self.layouts.replace(LayoutScope::Witness(
            self.witness_needs(implementation.symbol),
        ));
        let glues = self.held_glues.replace(self.witness_glues(implementation));
        let consts = self.consts.replace(self.witness_consts(implementation));
        let projected = self
            .projected
            .replace(self.witness_projected(implementation));
        let made = make();
        self.projected.replace(projected);
        self.bounds.replace(bounds);
        self.pinned.replace(pinned);
        self.erased.replace(functions);
        self.dropping.replace(dropping);
        self.layouts.replace(layouts);
        self.held_glues.replace(glues);
        self.consts.replace(consts);
        made
    }
}

impl SwiftCodegen<'_> {
    /// The witness of the `PartialOrd` of the type `implementation`, an impl of `Ord`, is of:
    /// the supertrait its defaults compare by, as the impl's proof of its trait's bounds names it.
    fn partial_ord_witness(&self, implementation: &Impl, place: SpanId) -> Option<SwiftType> {
        let Some(proof) = implementation
            .trait_bounds
            .iter()
            .flatten()
            .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::PartialOrd))
        else {
            self.error(
                place,
                "rydshift: an impl of `Ord` of a type the crate has no `PartialOrd` of",
            );
            return None;
        };
        self.witness_type(proof, place)
    }
}
