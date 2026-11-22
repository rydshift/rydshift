//! An associated type generic over parameters of its own, which a protocol declares no associated
//! type of. Generic code holds a value of it as `Any`, and finds its glue and the witness of each
//! of its bounds through the impl's witness: a requirement gives each at the type's arguments,
//! generic at them, their glue and the witnesses of the bounds the type declares of them, and an
//! enum beside the protocol is the runtime's erased glue or witness that forwards to it
//! (`lang/ErasedAssociated.swift`). The impl's witness meets each requirement
//! (`impls/erased_associated.rs`).

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{
    GenericParam, GenericParamId, GenericParamKind, Generics, ParamOwner, Placeholder, TraitRef,
};
use rydshift_ir::item::{AssociatedTypeDeclaration, Trait};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::drops::glues::defaults::member_glue_name;
use crate::drops::glues::drop_glue_parameter;
use crate::generics::{Witnesses, drop_glue_value_name};
use crate::runtime::Runtime;
use crate::swift::{
    Declaration, Expression, Function, Generic, Param, Statement, Type as SwiftType,
};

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

/// The runtime's erased witness of a bound by `trait_id` of a value held as `Any`, where there is
/// one.
pub(crate) fn erased_witness(trait_id: TraitId) -> Option<Runtime> {
    match trait_id {
        TraitId::Std(StdTrait::Clone) => Some(Runtime::ErasedClone),
        TraitId::Std(StdTrait::Fmt(FmtTrait::Debug)) => Some(Runtime::ErasedDebug),
        TraitId::Std(StdTrait::Fmt(FmtTrait::Display)) => Some(Runtime::ErasedDisplay),
        TraitId::Std(_) | TraitId::User(_) => None,
    }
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

/// The member of an erased witness or glue that names the impl's.
const ERASED: &str = "erased";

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
    /// `offset`.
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
            if generics.bounds.iter().any(names_others) {
                return self.unsupported(
                    Some(place),
                    "a bound an associated type generic over parameters of its own declares of the trait's parameters, reached through a type parameter",
                );
            }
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
    /// witness of it, or an error where the runtime erases no witness of its trait.
    pub(crate) fn erased_bound_protocol(
        &self,
        bound: &TraitRef,
        place: SpanId,
    ) -> Option<Option<SwiftType>> {
        if !self.witnessed(bound) {
            return Some(None);
        }
        if erased_witness(bound.trait_id).is_none() {
            return self.unsupported(
                Some(place),
                "a bound of an associated type generic over parameters of its own by a trait other than `Clone`, `Debug` or `Display`, reached through a type parameter",
            );
        }
        Some(Some(self.witness_protocol(bound.trait_id, place)?))
    }

    /// The enums beside the protocol of `trait_item`, named `protocol`, that are the glue and the
    /// witnesses of the bounds of each of its associated types generic over parameters of their
    /// own.
    pub(crate) fn erased_associated_enums(
        &self,
        protocol: &str,
        trait_item: &Trait,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let mut enums = Vec::new();
        for declaration in &trait_item.associated_types {
            if !declaration.has_own_generics {
                continue;
            }
            let Some(name) = self.associated_name(&declaration.id) else {
                self.error(
                    place,
                    "rydshift: an associated type the symbol table does not name",
                );
                return None;
            };
            let generics =
                self.erased_generics(&declaration.own_params, &declaration.own_bounds, place)?;
            let glue = self.erased_witnesses(&generics, 0, false, place)?;
            enums.push(erased_enum(
                protocol,
                member_glue_name(protocol, &name),
                glue,
                (
                    Runtime::ErasedGlue,
                    Runtime::DropGlue.ty(Vec::new()),
                    erased_glue_requirement(&name),
                ),
            ));
            for (position, bound) in declaration.bounds.iter().enumerate() {
                let Some(witness_protocol) = self.erased_bound_protocol(bound, place)? else {
                    continue;
                };
                let Some(runtime) = erased_witness(bound.trait_id) else {
                    continue;
                };
                enums.push(erased_enum(
                    protocol,
                    erased_bound_enum(protocol, &name, position),
                    self.erased_witnesses(&generics, 0, true, place)?,
                    (
                        runtime,
                        witness_protocol,
                        erased_bound_requirement(&name, position),
                    ),
                ));
            }
        }
        Some(enums)
    }
}

/// Whether `bound` names a parameter that is no placeholder of an associated type's own.
fn names_others(bound: &TraitRef) -> bool {
    let mut named = Vec::new();
    bound.self_ty.collect_parameters(&mut named);
    for argument in &bound.arguments {
        argument.collect_parameters(&mut named);
    }
    named
        .iter()
        .any(|param| param.owner != ParamOwner::Placeholder(Placeholder::AssociatedOwn))
}

/// The enum `name` beside `protocol`, generic at an impl's witness and at what `witnesses`
/// declare, which is the runtime's `erased` protocol whose `erased` the impl's witness gives by
/// `requirement`, a value of `witness_protocol`.
fn erased_enum(
    protocol: &str,
    name: String,
    witnesses: Witnesses,
    (erased, witness_protocol, requirement): (Runtime, SwiftType, String),
) -> Declaration {
    let witness = SwiftType::named("Witness", &[]);
    let mut generics = vec![Generic {
        name: "Witness".to_owned(),
        conforms: Some(SwiftType::named(protocol, &[])),
    }];
    let handed = witnesses
        .params
        .iter()
        .map(|param| match &param.ty {
            SwiftType::Metatype(ty) => Expression::Metatype((**ty).clone()),
            other => Expression::Metatype(other.clone()),
        })
        .collect();
    generics.extend(witnesses.generics);
    Declaration::Witness {
        name,
        generics,
        conforms: vec![erased.ty(Vec::new())],
        requirements: witnesses.requirements,
        members: vec![Declaration::StaticComputed {
            name: ERASED.to_owned(),
            ty: erased_result(witness_protocol),
            get: vec![Statement::Return(Some(
                Expression::TypeName(witness)
                    .member(&requirement)
                    .call(handed),
            ))],
        }],
    }
}
