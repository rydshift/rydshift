//! An associated type generic over parameters of its own, which a protocol declares no associated
//! type of. Generic code holds a value of it as `Any`, and finds its glue and the witness of each
//! of its bounds through the impl's witness: a requirement gives each at the type's arguments,
//! generic at them, their glue and the witnesses of the bounds the type declares of them, and an
//! enum beside the protocol is the runtime's erased glue or witness that forwards to it
//! (`enums.rs`, `lang/erased/`). The impl's witness meets each requirement
//! (`impls/erased_associated.rs`).

mod enums;
mod erasures;
mod forwarded;

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{
    GenericParam, GenericParamId, GenericParamKind, Generics, ParamOwner, Placeholder, TraitRef,
};
use rydshift_ir::item::AssociatedTypeDeclaration;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::drops::glues::drop_glue_parameter;
use crate::generics::{Witnesses, drop_glue_value_name};
use crate::runtime::Runtime;
use crate::swift::{Declaration, Function, Param, Statement, Type as SwiftType};

pub(crate) use erasures::erasure;

/// The generic parameter that stands for the own parameter at `position` of an associated type,
/// in what is written for any arguments of the type.
pub(crate) fn own_placeholder(position: usize) -> GenericParamId {
    GenericParamId {
        index: u32::try_from(position).unwrap_or(u32::MAX),
        name: format!("_Own{position}"),
        is_self: false,
        owner: ParamOwner::Placeholder(Placeholder::AssociatedOwn),
    }
}

/// `ty`, each of `own`, an associated type's own parameters, its placeholder.
pub(crate) fn placed(ty: &Type, own: &[GenericParam]) -> Type {
    ty.with_parameters(&|parameter| {
        own.iter()
            .position(|param| param.id == *parameter)
            .map(|position| Type::Parameter(own_placeholder(position)))
    })
}

/// The requirement of a trait's protocol that gives the glue of its associated type `name`.
pub(crate) fn erased_glue_requirement(name: &str) -> String {
    format!("_{name}_glue")
}

/// The requirement of a trait's protocol that gives the witness of the bound at `position` of
/// its associated type `name`.
pub(crate) fn erased_bound_requirement(name: &str, position: usize) -> String {
    format!("_{name}_bound{position}")
}

/// The enum beside `protocol` that is the witness of the bound at `position` of its associated
/// type `name`.
pub(crate) fn erased_bound_enum(protocol: &str, name: &str, position: usize) -> String {
    format!("{protocol}_{name}_Bound{position}")
}

/// The `Any` generic code holds a value of such a type as.
pub(crate) fn erased_value() -> SwiftType {
    SwiftType::named("Any", &[])
}

/// `any P.Type`, the impl's witness or glue a requirement gives.
fn erased_result(protocol: SwiftType) -> SwiftType {
    SwiftType::Existential(Box::new(SwiftType::Metatype(Box::new(protocol))))
}

impl SwiftCodegen<'_> {
    /// The generics of an associated type of `own` parameters bound by `own_bounds`, each
    /// parameter its placeholder, or an error where one is a const parameter, which an erased
    /// value's witnesses are not handed.
    pub(crate) fn erased_generics(
        &self,
        own: &[GenericParam],
        own_bounds: &[TraitRef],
        place: SpanId,
    ) -> Option<Generics> {
        if own
            .iter()
            .any(|param| matches!(param.kind, GenericParamKind::Const(_)))
        {
            return self.unsupported(
                Some(place),
                "an associated type generic over a constant of its own, reached through a type parameter",
            );
        }
        Some(Generics {
            params: own
                .iter()
                .enumerate()
                .map(|(position, param)| GenericParam {
                    id: own_placeholder(position),
                    ..param.clone()
                })
                .collect(),
            bounds: own_bounds
                .iter()
                .map(|bound| bound.map_types(|ty| placed(ty, own)))
                .collect(),
            projections: Vec::new(),
        })
    }

    /// What a requirement of such a type is generic at and handed, for `generics`: each own
    /// parameter, its glue, and, where `bounded`, the witness of each bound of them, the first at
    /// `offset`. A bound that names the trait's parameters names them as the scope does.
    pub(crate) fn erased_witnesses(
        &self,
        generics: &Generics,
        offset: usize,
        bounded: bool,
        place: SpanId,
    ) -> Option<Witnesses> {
        let mut witnesses = self.type_parameters(generics);
        for param in &generics.params {
            witnesses.add_drop_glue(&param.id, self.parameter_name(&param.id));
            witnesses.params.push(Param {
                escaping: true,
                label: None,
                name: drop_glue_value_name(&param.id),
                ty: SwiftType::Metatype(Box::new(drop_glue_parameter(&param.id))),
                inout: false,
            });
        }
        if bounded {
            self.bound_witnesses(generics, offset, place, &mut witnesses)?;
        }
        Some(witnesses)
    }

    /// The requirement `name` that gives `protocol`'s witness, or glue, of a value of such a type:
    /// generic at what `witnesses` declare, with `body` where it is an impl's.
    pub(crate) fn erased_requirement(
        name: String,
        witnesses: Witnesses,
        protocol: SwiftType,
        body: Option<Vec<Statement>>,
    ) -> Declaration {
        Declaration::Function(Function {
            name,
            is_static: true,
            generics: witnesses.generics,
            params: witnesses.params,
            throws: None,
            output: erased_result(protocol),
            requirements: witnesses.requirements,
            body,
        })
    }

    /// The requirements of a trait's protocol that give the glue of its associated type
    /// `declaration`, generic over parameters of its own, named `name`, and the witness of each
    /// of its bounds.
    pub(crate) fn erased_associated_requirements(
        &self,
        declaration: &AssociatedTypeDeclaration,
        name: &str,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let generics =
            self.erased_generics(&declaration.own_params, &declaration.own_bounds, place)?;
        let mut requirements = vec![Self::erased_requirement(
            erased_glue_requirement(name),
            self.erased_witnesses(&generics, 0, false, place)?,
            Runtime::DropGlue.ty(Vec::new()),
            None,
        )];
        for (position, bound) in declaration.bounds.iter().enumerate() {
            let Some(protocol) = self.erased_bound_protocol(bound, place)? else {
                continue;
            };
            requirements.push(Self::erased_requirement(
                erased_bound_requirement(name, position),
                self.erased_witnesses(&generics, 0, true, place)?,
                protocol,
                None,
            ));
        }
        Some(requirements)
    }

    /// The witness protocol of `bound`, a bound of such a type, where generic code is handed a
    /// witness of it, or an error where no erased witness of its trait forwards to the impl's.
    pub(crate) fn erased_bound_protocol(
        &self,
        bound: &TraitRef,
        place: SpanId,
    ) -> Option<Option<SwiftType>> {
        if !self.witnessed(bound) {
            return Some(None);
        }
        // A trait of the crate's is met by an enum of its own protocol (`forwarded.rs`).
        if let TraitId::Std(standard) = bound.trait_id
            && erasure(bound.trait_id).is_none()
        {
            return self.unsupported(
                Some(place),
                &format!(
                    "a bound of an associated type generic over parameters of its own by `{standard:?}`, reached through a type parameter"
                ),
            );
        }
        Some(Some(self.witness_protocol(bound.trait_id, place)?))
    }
}
