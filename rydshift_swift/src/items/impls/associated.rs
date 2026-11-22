//! What the witness of a trait impl names of what its trait's protocol leaves to each impl: the
//! trait's arguments, its associated types with the witnesses of their bounds and their drops,
//! the witnesses of the trait's bounds, its constants and the drops its defaults reach.

use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::item::{Impl, Trait};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::drops::glues::{VALUE, drops_self, drops_trait_parameter};
use crate::generics::own_bound;
use crate::runtime::thrown::panics;
use crate::swift::{Declaration, Expression, Function as SwiftFunction, Param, Type as SwiftType};
use crate::witnesses::associated::{
    associated_bound_member, associated_drop, bound_member, copied,
};

impl<'ir> SwiftCodegen<'ir> {
    /// What the witness of `implementation`, an impl of the crate's `trait_item`, names of its
    /// protocol: the impl's arguments to the trait's type parameters, its associated types with
    /// the witnesses of their bounds and their drops, the witness of each of the trait's bounds
    /// but its own, and its associated constants.
    pub(super) fn associated_members(
        &self,
        implementation: &'ir Impl,
        trait_item: &'ir Trait,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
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
            let name = self.trait_parameter_name(trait_item, &param.id);
            members.extend(self.associated_alias(name.clone(), argument, place)?);
            if drops_trait_parameter(trait_item, &param.id) {
                members.push(self.associated_drop_function(&name, argument, place)?);
            }
        }
        for declaration in &trait_item.associated_types {
            let Some(name) = self.associated_name(&declaration.id) else {
                self.error(
                    place,
                    "rydshift: an associated type the symbol table does not name",
                );
                return None;
            };
            // A type generic over parameters of its own has no form among a protocol's
            // associated types: the witness gives its glue and the witnesses of its bounds.
            if declaration.has_own_generics {
                members.extend(self.erased_associated_members(
                    implementation,
                    declaration,
                    &name,
                    place,
                )?);
                continue;
            }
            let value = implementation
                .associated_types
                .iter()
                .find(|value| value.id == declaration.id);
            let Some(ty) = value
                .map(|value| &value.ty)
                .or(declaration.default.as_ref())
            else {
                self.error(
                    place,
                    "rydshift: a trait impl without an associated type its trait declares",
                );
                return None;
            };
            members.extend(self.associated_alias(name.clone(), ty, place)?);
            for (position, bound) in declaration.bounds.iter().enumerate() {
                if !self.witnessed(bound) {
                    continue;
                }
                let Some(proof) = value.and_then(|value| value.proofs.get(position)) else {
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
                members.push(self.associated_drop_function(&name, ty, place)?);
            }
        }
        if implementation.trait_bounds.len() != trait_item.generics.bounds.len() {
            self.error(
                place,
                "rydshift: a trait impl does not account for each bound its trait declares",
            );
            return None;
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
        members.extend(self.self_projection_drops(implementation, trait_item, place)?);
        members.extend(self.associated_projection_drops(implementation, trait_item, place)?);
        Some(members)
    }

    /// `typealias name = ty` of a witness, or nothing where `ty` is the witness's type parameter
    /// of that name, which is the associated type itself.
    fn associated_alias(
        &self,
        name: String,
        ty: &Type,
        place: SpanId,
    ) -> Option<Option<Declaration>> {
        if let Type::Parameter(id) = ty
            && self.parameter_name(id) == name
            && !self.is_erased(id)
        {
            return Some(None);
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
                escaping: true,
                label: None,
                name: dropped.clone(),
                ty: self.swift_type(ty, Some(place))?,
                inout: false,
            }],
            throws: Some(panics()),
            output: SwiftType::unit(),
            requirements: Vec::new(),
            body: Some(self.drop_value(ty, Expression::Name(dropped), place)?),
        }))
    }
}
