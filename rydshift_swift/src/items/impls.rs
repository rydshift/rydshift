//! Impls: an impl of no trait adds its functions to its type, and a trait impl is a witness of
//! its trait, generic at the type parameters and the witnesses of the bounds the impl declares,
//! whose methods are the impl's.

use rydshift_ir::call::TraitId;
use rydshift_ir::host::HostProtocol;
use rydshift_ir::host::swift::conformance::{ConformanceKind, SwiftConformance};
use rydshift_ir::item::Impl;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::{Member, Placed};
use crate::SwiftCodegen;
use crate::generics::Protocol;
use crate::index::witness_name;
use crate::swift::{Declaration, Type as SwiftType};
use crate::types::parameter;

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
        if let Some(constant) = implementation.associated_constants.first() {
            return self.unsupported(
                self.symbol_span(constant.symbol).or(span),
                "an associated constant of a trait impl",
            );
        }
        let mut members = Vec::new();
        let conformance = match trait_id {
            TraitId::User(symbol) => self
                .context
                .index
                .trait_item(symbol)
                .and_then(|trait_item| trait_item.host.as_ref()),
            TraitId::Std(_) => None,
        };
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
        // An `Ord` impl's defaults compare by the crate's `PartialOrd` of the same type.
        if trait_id == TraitId::Std(StdTrait::Ord) {
            members.push(Declaration::TypeAlias {
                name: "Comparing".to_owned(),
                ty: self.partial_ord_witness(implementation, place)?,
            });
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
        self.bound_witnesses(&implementation.generics, 0, place, &mut witnesses)?;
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
        // own parameters, in their order.
        let Some(adt) = self.context.index.adt(*symbol) else {
            self.error_at(span, "rydshift: an impl of a type the crate does not have");
            return None;
        };
        let declared = adt.generics.params.iter().map(|param| parameter(&param.id));
        let given = arguments.iter().map(|argument| {
            if let Type::Parameter(id) = argument {
                Some(parameter(id))
            } else {
                None
            }
        });
        let same = arguments.len() == adt.generics.params.len()
            && declared
                .zip(given)
                .all(|(declared, given)| given.as_deref() == Some(declared.as_str()));
        if !same || implementation.generics.params.len() != arguments.len() {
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
