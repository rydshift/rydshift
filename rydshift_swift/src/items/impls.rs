//! Impls: an impl of no trait adds its functions to its type, and a trait impl is a witness of
//! its trait, generic at the type parameters and the witnesses of the bounds the impl declares,
//! whose methods are the impl's. It names what its trait's protocol leaves to each impl: the
//! trait's arguments, its associated types and constants, and the witnesses of the trait's bounds.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParamKind, Generics};
use rydshift_ir::host::HostProtocol;
use rydshift_ir::host::swift::conformance::{ConformanceKind, SwiftConformance};
use rydshift_ir::item::{Impl, Trait};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::{Member, Placed};
use crate::SwiftCodegen;
use crate::generics::callables::{ErasedOf, erased};
use crate::generics::{Protocol, own_bound, type_params};
use crate::index::witness_name;
use crate::runtime::panic_type;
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
            (_, Protocol::Of(protocol)) => vec![protocol],
        };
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
        }
        // An `Ord` impl's defaults compare by the crate's `PartialOrd` of the same type.
        if trait_id == TraitId::Std(StdTrait::Ord) {
            members.push(Declaration::TypeAlias {
                name: "Comparing".to_owned(),
                ty: self.partial_ord_witness(implementation, place)?,
            });
        }
        // A witness of a trait of the standard library's names what its runtime protocol leaves
        // to each impl.
        members.extend(self.impl_scoped(&implementation.generics, || {
            self.library_members(implementation, trait_id, place)
        })?);
        if let Some(trait_item) = declared {
            members.extend(self.impl_scoped(&implementation.generics, || {
                self.associated_members(implementation, trait_item, place)
            })?);
        }
        for function in &implementation.functions {
            members.push(self.function(
                function,
                Member::TraitImpl {
                    parent: &implementation.generics,
                    trait_id,
                },
            )?);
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
        self.impl_scoped(&implementation.generics, || {
            self.bound_witnesses(&implementation.generics, 0, place, &mut witnesses)
        })?;
        placed.push(Placed::Member(Declaration::Witness {
            name: witness_name(implementation.symbol),
            generics: witnesses.generics,
            conforms,
            requirements: witnesses.requirements,
            members,
        }));
        Some(placed)
    }

    fn inherent_impl(&self, implementation: &'ir Impl) -> Option<Vec<Placed>> {
        let span = self.symbol_span(implementation.symbol);
        // The platform's type is not extended: what the crate adds to it is a namespace of its
        // own, which nothing of the framework's can collide with.
        if let Type::Host(_) = &implementation.self_ty {
            let mut members = Vec::new();
            for function in &implementation.functions {
                members.push(self.function(function, Member::Platform(&implementation.generics))?);
            }
            for constant in &implementation.associated_constants {
                members.push(self.constant(constant)?);
            }
            return Some(vec![Placed::Member(Declaration::Namespace {
                name: witness_name(implementation.symbol),
                members,
            })]);
        }
        let Type::Adt(symbol, arguments) = &implementation.self_ty else {
            return self.unsupported(span, "an impl of a type that is not the crate's");
        };
        // An impl of a generic type adds to the type as Swift declares it, so it is of the type's
        // own type parameters, in their order, and of a const parameter of each of the type's,
        // which its functions are handed.
        let Some(adt) = self.context.index.adt(*symbol) else {
            self.error_at(span, "rydshift: an impl of a type the crate does not have");
            return None;
        };
        let declared = type_params(&adt.generics).map(|param| parameter(&param.id));
        let given = arguments.iter().map(|argument| {
            if let Type::Parameter(id) = argument {
                Some(parameter(id))
            } else {
                None
            }
        });
        let same = arguments.len() == type_params(&adt.generics).count()
            && declared
                .zip(given)
                .all(|(declared, given)| given.as_deref() == Some(declared.as_str()));
        let consts = |generics: &Generics| {
            generics
                .params
                .iter()
                .filter(|param| matches!(param.kind, GenericParamKind::Const(_)))
                .count()
        };
        if !same
            || type_params(&implementation.generics).count() != arguments.len()
            || consts(&implementation.generics) != consts(&adt.generics)
        {
            return self.unsupported(span, "an impl of a type at other than its own parameters");
        }
        let Some(path) = self
            .context
            .index
            .type_path(self.context.krate, &implementation.self_ty)
        else {
            self.error_at(
                span,
                "rydshift: an impl of a type the Swift back end cannot name",
            );
            return None;
        };
        let mut members = Vec::new();
        for function in &implementation.functions {
            members.push(self.function(function, Member::Inherent(&implementation.generics))?);
        }
        for constant in &implementation.associated_constants {
            members.push(self.constant(constant)?);
        }
        Some(vec![Placed::FileScope(Declaration::Extension {
            path,
            members,
        })])
    }
}

impl<'ir> SwiftCodegen<'ir> {
    /// What `make` makes where the bounds of `generics`, an impl's, are in scope, as they are in
    /// its witness, and nothing drops a value of its type parameters.
    fn impl_scoped<Made>(&self, generics: &'ir Generics, make: impl FnOnce() -> Made) -> Made {
        let bounds = self
            .bounds
            .replace(generics.bounds.iter().cloned().enumerate().collect());
        let functions = self.erased.replace(erased(generics, ErasedOf::Parent));
        let dropping = self.dropping.replace(Vec::new());
        let made = make();
        self.bounds.replace(bounds);
        self.erased.replace(functions);
        self.dropping.replace(dropping);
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
    fn associated_drop_function(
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
