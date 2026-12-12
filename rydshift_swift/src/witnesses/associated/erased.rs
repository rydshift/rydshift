//! A value of an associated type generic over parameters of its own, reached through a type
//! parameter: `Any`, its glue the enum beside its trait's protocol that forwards to the impl's at
//! the arguments the projection gives, and so the witness of each of its bounds
//! (`items/traits/erased_associated/`).

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::generics::{GenericArgument, TraitRef};
use rydshift_ir::item::AssociatedTypeDeclaration;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use crate::SwiftCodegen;
use crate::drops::glues::defaults::member_glue_name;
use crate::generics::callables::{ErasedAs, ErasedOf, erased};
use crate::items::traits::erased_associated::{
    erased_bound_enum, item_trait, member_item_glue_name, own_placeholder,
};
use crate::runtime::Runtime;
use crate::runtime::thrown::panic_type;
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    /// The witness `proof`, a proof by a bound declared on an associated type, names: the
    /// erased one of a type generic over parameters of its own, the protocol's otherwise.
    pub(crate) fn associated_type_bound_witness(
        &self,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let ProofSource::AssociatedTypeBound {
            source,
            associated,
            bound_index,
            supertraits,
            own,
            layouts,
            ..
        } = &proof.source
        else {
            self.error(
                span,
                "rydshift: a proof by an associated type's bound of another source",
            );
            return None;
        };
        match self.erased_bound_witness(
            source,
            (associated, *bound_index),
            &proof.trait_ref.self_ty,
            (own, *layouts),
            span,
        )? {
            // An erased witness names the witness of each supertrait as the protocol it meets
            // does.
            Some(witness) => {
                let Some(bound) = self
                    .associated_declaration(source.trait_ref.trait_id, associated)
                    .and_then(|declaration| declaration.bounds.get(*bound_index))
                else {
                    self.error(
                        span,
                        "rydshift: a proof by a bound its associated type does not declare",
                    );
                    return None;
                };
                self.through_supertraits(witness, bound.trait_id, supertraits, span)
            }
            None => {
                self.associated_bound_witness(source, associated, *bound_index, supertraits, span)
            }
        }
    }

    /// The declaration of `associated` of `trait_ref`'s trait, where it is generic over
    /// parameters of its own: `trait_ref` of a projection of it, its own arguments after the
    /// trait's, and those arguments.
    pub(crate) fn erased_projection(
        &self,
        trait_ref: &TraitRef,
        associated: &AssociatedTypeId,
    ) -> Option<(&AssociatedTypeDeclaration, TraitRef, Vec<GenericArgument>)> {
        let declaration = self.associated_declaration(trait_ref.trait_id, associated)?;
        if !declaration.has_own_generics {
            return None;
        }
        let TraitId::User(symbol) = trait_ref.trait_id else {
            return None;
        };
        let trait_arguments = self
            .context
            .index
            .trait_item(symbol)?
            .generics
            .params
            .iter()
            .filter(|param| !param.id.is_self)
            .count();
        let mut trait_only = trait_ref.clone();
        let own = trait_only
            .arguments
            .split_off(trait_arguments.min(trait_ref.arguments.len()));
        Some((declaration, trait_only, own))
    }

    /// Whether a value of `ty` is one generic code holds as `Any`: of an associated type generic
    /// over parameters of its own, of a type no impl the code knows of proves its trait.
    pub(crate) fn holds_erased(&self, ty: &Type) -> bool {
        let Type::Projection {
            trait_ref,
            associated,
        } = ty
        else {
            return false;
        };
        self.erased_member(trait_ref)
            || self
                .erased_projection(trait_ref, associated)
                .is_some_and(|(_, trait_only, _)| {
                    self.bound_projected_witness(&trait_only).is_some()
                })
    }

    /// Whether generic code that proves `trait_ref` holds a value of its `associated` as `Any`: of
    /// an associated type generic over parameters of its own, or of one of such a type's bounds.
    pub(crate) fn held_as_any(&self, trait_ref: &TraitRef, associated: &AssociatedTypeId) -> bool {
        self.erased_projection(trait_ref, associated).is_some()
            || matches!(
                &trait_ref.self_ty,
                Type::Projection { trait_ref, associated }
                    if self.held_as_any(trait_ref, associated)
            )
    }

    /// Whether `trait_ref` is a bound of a value generic code holds as `Any` of an associated
    /// type generic over parameters of its own, whose own associated types it holds as `Any` too.
    pub(crate) fn erased_member(&self, trait_ref: &TraitRef) -> bool {
        let Type::Projection {
            trait_ref: held,
            associated,
        } = &trait_ref.self_ty
        else {
            return false;
        };
        self.erased_projection(held, associated)
            .is_some_and(|(_, trait_only, _)| self.bound_projected_witness(&trait_only).is_some())
    }

    /// The path of the enum `name` beside the protocol of `trait_id`, and the protocol's name.
    fn beside_protocol(
        &self,
        trait_id: TraitId,
        name: impl FnOnce(&str) -> String,
        span: SpanId,
    ) -> Option<Vec<String>> {
        let TraitId::User(symbol) = trait_id else {
            self.error(span, "rydshift: a trait the Swift back end cannot name");
            return None;
        };
        let Some(mut path) = self.context.index.path(self.context.krate, symbol) else {
            self.error(span, "rydshift: a trait the Swift back end cannot name");
            return None;
        };
        let Some(protocol) = path.pop() else {
            self.error(span, "rydshift: a trait the Swift back end cannot name");
            return None;
        };
        path.push(name(&protocol));
        Some(path)
    }

    /// The own arguments of a projection of `declaration`, as the enums beside its protocol are
    /// generic at them: each type, then the glue of each, then the kind of each constant.
    fn erased_arguments(
        &self,
        declaration: &AssociatedTypeDeclaration,
        own: &[GenericArgument],
        span: SpanId,
    ) -> Option<Vec<SwiftType>> {
        let generics = self.erased_generics(&declaration.own_params, &declaration.own_bounds);
        let taken = erased(&generics, ErasedOf::Parent);
        let mut types = Vec::new();
        let mut glues = Vec::new();
        let mut constants = Vec::new();
        for (position, argument) in own.iter().enumerate() {
            let ty = match argument {
                GenericArgument::Type(ty) => ty,
                GenericArgument::Const(constant) => {
                    constants.push(constant.clone());
                    continue;
                }
            };
            let held = taken
                .iter()
                .find(|erased| erased.param == own_placeholder(position))
                .map(|erased| erased.held);
            let (swift, glue) = match (ty, held) {
                (Type::Function { params, output, .. }, Some(held)) => {
                    self.taken_function(params, output, held, span)?
                }
                _ => (
                    self.swift_type(ty, Some(span))?,
                    self.drop_glue_type(ty, span)?,
                ),
            };
            types.push(swift);
            glues.push(glue);
        }
        types.extend(glues);
        types.extend(self.const_argument_kinds(&constants, span)?);
        Some(types)
    }

    /// A function value of `params` and `output` handed for a parameter generic code takes as a
    /// function, as the impl's methods hold one, and its glue: as `Owning` or a Swift function
    /// of the two locations a call through the bound hands.
    fn taken_function(
        &self,
        params: &[Type],
        output: &Type,
        held: ErasedAs,
        span: SpanId,
    ) -> Option<(SwiftType, SwiftType)> {
        let mut parts = self.located_parts(params, output, span)?;
        Some(match held {
            ErasedAs::Owning => (
                Runtime::Owning.ty(parts.clone()),
                Runtime::OwningGlue.ty(parts),
            ),
            ErasedAs::Function => {
                let output = parts.pop()?;
                let function = SwiftType::Function {
                    params: parts,
                    throws: Some(Box::new(panic_type())),
                    output: Box::new(output),
                };
                (function.clone(), Runtime::NoGlue.ty(vec![function]))
            }
        })
    }

    /// The glue of a value of `associated` of `trait_ref`, of the impl the witness in scope that
    /// proves its trait is, at the projection's own arguments.
    pub(crate) fn erased_glue(
        &self,
        trait_ref: &TraitRef,
        associated: &AssociatedTypeId,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        let Some((_, trait_only, own)) = self.erased_projection(trait_ref, associated) else {
            return Some(None);
        };
        let witness = self.projection_witness_type(&trait_only, span)?;
        self.erased_glue_of(trait_ref.trait_id, associated, witness, &own, span)
            .map(Some)
    }

    /// Where `trait_ref`'s self type is a value of an associated type generic over parameters of
    /// its own, and `associated` the item a bound of it by an iterator trait gives: that type's
    /// trait at the trait's arguments, the type's own arguments, the type, and the bound's place.
    pub(crate) fn erased_item_bound(
        &self,
        trait_ref: &TraitRef,
        associated: StdAssociatedType,
    ) -> Option<(TraitRef, Vec<GenericArgument>, AssociatedTypeId, usize)> {
        if associated != StdAssociatedType::Item {
            return None;
        }
        let item = item_trait(trait_ref.trait_id)?;
        let Type::Projection {
            trait_ref: held,
            associated: member,
        } = &trait_ref.self_ty
        else {
            return None;
        };
        let (declaration, trait_only, own) = self.erased_projection(held, member)?;
        let position = declaration
            .bounds
            .iter()
            .position(|bound| item_trait(bound.trait_id) == Some(item))?;
        Some((trait_only, own, member.clone(), position))
    }

    /// The glue the impl's witness gives of what `trait_ref`, a bound by an iterator trait of a
    /// value of an associated type generic over parameters of its own, gives as `associated`.
    pub(crate) fn erased_item_glue(
        &self,
        trait_ref: &TraitRef,
        associated: StdAssociatedType,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        let Some((trait_only, own, member, position)) =
            self.erased_item_bound(trait_ref, associated)
        else {
            return Some(None);
        };
        let Some(name) = self.associated_name(&member) else {
            self.error(
                span,
                "rydshift: an associated type the symbol table does not name",
            );
            return None;
        };
        let witness = self.projection_witness_type(&trait_only, span)?;
        let path = self.beside_protocol(
            trait_only.trait_id,
            |protocol| member_item_glue_name(protocol, &name, position),
            span,
        )?;
        let Some(declaration) = self.associated_declaration(trait_only.trait_id, &member) else {
            self.error(
                span,
                "rydshift: an associated type of a trait of the crate's the trait does not declare",
            );
            return None;
        };
        let mut arguments = vec![witness];
        arguments.extend(self.erased_arguments(declaration, &own, span)?);
        Some(Some(SwiftType::Named { path, arguments }))
    }

    /// The glue of a value of `associated` of `trait_id`, of the impl `witness` is, at `own`, the
    /// arguments a projection gives its own parameters.
    pub(crate) fn erased_glue_of(
        &self,
        trait_id: TraitId,
        associated: &AssociatedTypeId,
        witness: SwiftType,
        own: &[GenericArgument],
        span: SpanId,
    ) -> Option<SwiftType> {
        let Some(name) = self.associated_name(associated) else {
            self.error(
                span,
                "rydshift: an associated type the symbol table does not name",
            );
            return None;
        };
        let path =
            self.beside_protocol(trait_id, |protocol| member_glue_name(protocol, &name), span)?;
        let Some(declaration) = self.associated_declaration(trait_id, associated) else {
            self.error(
                span,
                "rydshift: an associated type of a trait of the crate's the trait does not declare",
            );
            return None;
        };
        let mut arguments = vec![witness];
        arguments.extend(self.erased_arguments(declaration, own, span)?);
        Some(SwiftType::Named { path, arguments })
    }

    /// The witness of the bound at `position` of `associated`, of the trait `source` proves, at
    /// the own arguments `projected` gives it, of which `own` proves the bounds the type declares,
    /// handed what the site `layouts` hands of the layouts the impl's proofs need of them: none
    /// where the type is not generic over parameters of its own.
    pub(crate) fn erased_bound_witness(
        &self,
        source: &Proof,
        (associated, position): (&AssociatedTypeId, usize),
        projected: &Type,
        (own, layouts): (&[Option<Proof>], Option<LayoutSite>),
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        let Type::Projection { trait_ref, .. } = projected else {
            return Some(None);
        };
        let Some((declaration, _, own_arguments)) = self.erased_projection(trait_ref, associated)
        else {
            return Some(None);
        };
        let Some(name) = self.associated_name(associated) else {
            self.error(
                span,
                "rydshift: an associated type the symbol table does not name",
            );
            return None;
        };
        let path = self.beside_protocol(
            source.trait_ref.trait_id,
            |protocol| erased_bound_enum(protocol, &name, position),
            span,
        )?;
        let generics = self.erased_generics(&declaration.own_params, &declaration.own_bounds);
        let mut arguments = vec![self.witness_type(source, span)?];
        arguments.extend(self.erased_arguments(declaration, &own_arguments, span)?);
        for (place, bound) in generics.bounds.iter().enumerate() {
            if !self.witnessed(bound) {
                continue;
            }
            let Some(Some(proof)) = own.get(place) else {
                self.error(
                    span,
                    "rydshift: a use of an associated type without the proof of a bound it declares of its own parameters",
                );
                return None;
            };
            arguments.push(self.witness_type(proof, span)?);
        }
        arguments.extend(self.handed_kinds(layouts, &self.erased_required(declaration), span)?);
        Some(Some(SwiftType::Named { path, arguments }))
    }
}
