//! Impls: an impl of no trait adds its functions to its type (`inherent.rs`), and a trait impl is
//! a witness of its trait, generic at the type parameters and the witnesses of the bounds the impl
//! declares, its constants (`consts.rs`), the layouts its record is handed and the glue of each
//! type parameter whose values it drops, whose methods are the impl's. It names what its trait's protocol leaves to each impl: the
//! trait's arguments, its associated types and constants, and the witnesses of the trait's bounds.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::host::HostProtocol;
use rydshift_ir::host::swift::conformance::{ConformanceKind, SwiftConformance};
use rydshift_ir::item::{Impl, Trait};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::names::tracked_requirement;
use super::shims::located_overload;
use super::{Member, Placed};
use crate::SwiftCodegen;
use crate::drops::glues::{VALUE, drops_self};
use crate::generics::callables::{ErasedOf, erased};
use crate::generics::{Protocol, own_bound};
use crate::index::witness_name;
use crate::layouts::LayoutScope;
use crate::runtime::{Runtime, panic_type};
use crate::swift::{Declaration, Expression, Function as SwiftFunction, Param, Type as SwiftType};
use crate::types::parameter;
use crate::witnesses::associated::{
    associated_bound_member, associated_drop, bound_member, copied,
};

impl<'ir> SwiftCodegen<'ir> {
    pub(crate) fn implementation(&self, implementation: &'ir Impl) -> Option<Vec<Placed>> {
        match &implementation.trait_ref {
            Some(trait_ref) => self.trait_impl(implementation, trait_ref.trait_id),
            None => self.inherent_impl(implementation),
        }
    }

    fn trait_impl(&self, implementation: &'ir Impl, trait_id: TraitId) -> Option<Vec<Placed>> {
        let span = self.symbol_span(implementation.symbol);
        let Some(place) = span else {
            self.error_unplaced("rydshift: a trait impl with no place in the source");
            return None;
        };
        // A marker trait has no protocol, and its impl nothing to witness.
        if let TraitId::Std(std_trait) = trait_id
            && std_trait.is_marker()
        {
            return Some(Vec::new());
        }
        let trait_item = match trait_id {
            TraitId::User(symbol) => self.context.index.trait_item(symbol),
            TraitId::Std(_) => None,
        };
        let conformance = trait_item.and_then(|trait_item| trait_item.host.as_ref());
        // The protocol of a trait of the crate's has associated types and constants each impl
        // names; that of a trait standing for a protocol of Swift's has none.
        let declared = trait_item.filter(|trait_item| trait_item.host.is_none());
        if declared.is_none()
            && let Some(constant) = implementation.associated_constants.first()
        {
            return self.unsupported(
                self.symbol_span(constant.symbol).or(span),
                "an associated constant of a trait impl",
            );
        }
        if trait_id == TraitId::Std(StdTrait::Iterator)
            && let Some(function) = implementation
                .functions
                .iter()
                .find(|function| self.symbol_name(function.symbol).as_deref() == Some("try_fold"))
        {
            return self.unsupported(
                self.symbol_span(function.symbol).or(span),
                "an iterator impl that overrides `try_fold`",
            );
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
        for function in &implementation.functions {
            let declared = self.function(
                function,
                Member::TraitImpl {
                    implementation: implementation.symbol,
                    parent: &implementation.generics,
                    trait_id,
                },
            )?;
            // A method of a trait of the crate's that only some impl tracks meets both of its
            // requirements.
            if let (TraitId::User(_), Some(requirement)) = (trait_id, function.requirement) {
                members.extend(self.caller_members(&declared, requirement, function.caller)?);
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
            members.push(declared);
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
                    placed.push(self.direct_conformance(implementation, conformance, place)?);
                }
            }
        }
        let mut witnesses = self.type_parameters(&implementation.generics);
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
        placed.push(Placed::Member(Declaration::Witness {
            name: witness_name(implementation.symbol),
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
        let functions = self.erased.replace(erased(generics, ErasedOf::Parent));
        let dropping = self.dropping.replace(Vec::new());
        let layouts = self.layouts.replace(LayoutScope::Witness(
            self.witness_needs(implementation.symbol),
        ));
        let glues = self.held_glues.replace(self.witness_glues(implementation));
        let consts = self.consts.replace(self.witness_consts(implementation));
        let made = make();
        self.bounds.replace(bounds);
        self.erased.replace(functions);
        self.dropping.replace(dropping);
        self.layouts.replace(layouts);
        self.held_glues.replace(glues);
        self.consts.replace(consts);
        made
    }

    /// What the witness of `implementation`, an impl of the crate's `trait_item`, names of its
    /// protocol: the impl's arguments to the trait's type parameters, its associated types with
    /// the witnesses of their bounds and their drops, the witness of each of the trait's bounds
    /// but its own, and its associated constants.
    fn associated_members(
        &self,
        implementation: &'ir Impl,
        trait_item: &'ir Trait,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let own_params: Vec<String> = implementation
            .generics
            .params
            .iter()
            .map(|param| parameter(&param.id))
            .collect();
        let mut members = Vec::new();
        let arguments = implementation
            .trait_ref
            .as_ref()
            .map(|trait_ref| trait_ref.arguments.as_slice())
            .unwrap_or_default();
        let params = trait_item
            .generics
            .params
            .iter()
            .filter(|param| !param.id.is_self && matches!(param.kind, GenericParamKind::Type));
        for (param, argument) in params.zip(arguments) {
            members.extend(self.associated_alias(
                parameter(&param.id),
                argument,
                &own_params,
                place,
            )?);
        }
        for declaration in &trait_item.associated_types {
            let (Some(name), Some(value)) = (
                self.associated_name(&declaration.id),
                implementation
                    .associated_types
                    .iter()
                    .find(|value| value.id == declaration.id),
            ) else {
                self.error(
                    place,
                    "rydshift: a trait impl without an associated type its trait declares",
                );
                return None;
            };
            members.extend(self.associated_alias(name.clone(), &value.ty, &own_params, place)?);
            for (position, bound) in declaration.bounds.iter().enumerate() {
                if !self.witnessed(bound) {
                    continue;
                }
                let Some(proof) = value.proofs.get(position) else {
                    self.error(
                        place,
                        "rydshift: a trait impl without the proof of a bound its associated type declares",
                    );
                    return None;
                };
                members.push(Declaration::TypeAlias {
                    name: associated_bound_member(&name, position),
                    ty: self.witness_type(proof, place)?,
                });
            }
            if !copied(declaration) {
                members.push(self.associated_drop_function(&name, &value.ty, place)?);
            }
        }
        if implementation.trait_bounds.len() != trait_item.generics.bounds.len() {
            return self.unsupported(
                Some(place),
                "an impl of a trait bounded on a type that is none of its parameters",
            );
        }
        let own = own_bound(trait_item);
        for ((position, bound), proof) in trait_item
            .generics
            .bounds
            .iter()
            .enumerate()
            .zip(&implementation.trait_bounds)
        {
            if Some(position) == own || !self.witnessed(bound) {
                continue;
            }
            let Some(proof) = proof else {
                self.error(
                    place,
                    "rydshift: a trait impl without the proof of a bound its trait declares",
                );
                return None;
            };
            members.push(Declaration::TypeAlias {
                name: bound_member(position),
                ty: self.witness_type(proof, place)?,
            });
        }
        for constant in &implementation.associated_constants {
            members.push(self.associated_constant(constant)?);
        }
        if drops_self(trait_item) {
            members.push(self.associated_drop_function(VALUE, &implementation.self_ty, place)?);
        }
        Some(members)
    }

    /// `typealias name = ty` of a witness, or nothing where `ty` is the witness's type parameter
    /// of that name, which is the associated type itself.
    fn associated_alias(
        &self,
        name: String,
        ty: &Type,
        own_params: &[String],
        place: SpanId,
    ) -> Option<Option<Declaration>> {
        if let Type::Parameter(id) = ty
            && parameter(id) == name
            && !self.is_erased(id)
        {
            return Some(None);
        }
        if own_params.contains(&name) {
            return self.unsupported(
                Some(place),
                "an impl with a type parameter named as an associated type of its trait",
            );
        }
        Some(Some(Declaration::TypeAlias {
            ty: self.swift_type(ty, Some(place))?,
            name,
        }))
    }

    /// The witness's drop of a value of its associated type `name`, which is `ty`.
    pub(crate) fn associated_drop_function(
        &self,
        name: &str,
        ty: &Type,
        place: SpanId,
    ) -> Option<Declaration> {
        let dropped = "dropped".to_owned();
        Some(Declaration::Function(SwiftFunction {
            name: associated_drop(name),
            is_static: true,
            generics: Vec::new(),
            params: vec![Param {
                label: None,
                name: dropped.clone(),
                ty: self.swift_type(ty, Some(place))?,
                inout: false,
            }],
            throws: Some(panic_type()),
            output: SwiftType::unit(),
            requirements: Vec::new(),
            body: Some(self.drop_value(ty, Expression::Name(dropped), place)?),
        }))
    }
}

impl SwiftCodegen<'_> {
    /// The witness of the crate's `PartialOrd` of the type `implementation`, an impl of `Ord`,
    /// is of: the supertrait its defaults compare by.
    fn partial_ord_witness(&self, implementation: &Impl, place: SpanId) -> Option<SwiftType> {
        if !implementation.generics.params.is_empty() {
            return self.unsupported(Some(place), "an impl of `Ord` of a generic type");
        }
        let Some(partial) = self
            .context
            .index
            .impl_of(TraitId::Std(StdTrait::PartialOrd), &implementation.self_ty)
        else {
            self.error(
                place,
                "rydshift: an impl of `Ord` of a type the crate has no `PartialOrd` of",
            );
            return None;
        };
        if !partial.generics.params.is_empty() {
            return self.unsupported(Some(place), "an impl of `Ord` of a generic type");
        }
        self.impl_witness(partial, &[], &[], place)
    }
}
