//! Drop glue as a type, the runtime's `DropGlue`: what generic code that may drop values of a type
//! parameter is handed, so a protocol's requirements and their implementations use one
//! representation. Other glue is a caseless enum of the module, generic at every type
//! parameter and projection its value names.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParam, GenericParamId};
use rydshift_ir::item::{Function, Impl};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::constants::HandedConstant;
use rydshift_ir::types::{AssociatedTypeId, Type};

use super::Glue;
use crate::SwiftCodegen;
use crate::generics::callables::{ErasedOf, erased};
use crate::generics::{type_params, witness_parameter};
use crate::paths;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Generic, Param, Relation, Requirement,
    Type as SwiftType,
};
use crate::types::parameter;

mod associated;
mod constants;
pub(crate) mod defaults;
mod shape;

pub(crate) use shape::{glue_shape, projected_parameter};

pub(crate) use defaults::{drops_self, drops_trait_parameter};

/// What drops a value of a type parameter of the code being generated.
#[derive(Clone, Debug)]
pub(crate) enum HeldGlue {
    /// A type parameter of a witness: the runtime's `DropGlue` of its values, a type parameter of
    /// the witness too; or `Self` of a trait's default, the trait's glue of the impl's witness,
    /// which drops through its `_dropValue` (`default_glue`).
    Kind(SwiftType),
    /// `Self` of a default of a trait whose impls' witnesses drop none of its values.
    Unhanded,
}

impl HeldGlue {
    /// What drops a value, called with it: none for glue nothing hands.
    pub(crate) fn callee(&self) -> Option<Expression> {
        match self {
            HeldGlue::Kind(kind) => Some(Expression::TypeName(kind.clone()).member("drop")),
            HeldGlue::Unhanded => None,
        }
    }
}

/// The name a trait's protocol gives its `Self`, whose values a witness drops in `_dropValue`.
pub(crate) const VALUE: &str = "Value";

/// The enum that drops a value of the `index`th type whose glue a module hands on.
fn drop_glue_enum(index: usize) -> String {
    format!("drop_glue_{index}")
}

/// The name of the type parameter of a witness that is the glue of its type parameter `param`.
pub(crate) fn drop_glue_name(param: &GenericParamId) -> String {
    format!("Drop{}", parameter(param))
}

/// The type parameter of a witness that is the glue of its type parameter `param`.
pub(crate) fn drop_glue_parameter(param: &GenericParamId) -> SwiftType {
    SwiftType::Named {
        path: vec![drop_glue_name(param)],
        arguments: Vec::new(),
    }
}

/// The generic and requirement that hand code the glue of `param` as a type.
pub(crate) fn drop_glue_generic(param: &GenericParamId) -> (Generic, Requirement) {
    let glue = drop_glue_parameter(param);
    (
        Generic {
            name: drop_glue_name(param),
            conforms: Some(Runtime::DropGlue.ty(Vec::new())),
        },
        Requirement {
            left: glue.member("Value", Vec::new()),
            relation: Relation::Same,
            right: SwiftType::Named {
                path: vec![parameter(param)],
                arguments: Vec::new(),
            },
        },
    )
}

impl SwiftCodegen<'_> {
    /// Whether the witness of `implementation` is named at its type parameters and the witnesses
    /// of its bounds alone: a destructor's, which its type's drop names and hands functions, and
    /// one of a trait whose adapters conform to a protocol of Swift's, which the platform's code
    /// names.
    pub(crate) fn named_plainly(&self, implementation: &Impl) -> bool {
        match implementation
            .trait_ref
            .as_ref()
            .map(|trait_ref| trait_ref.trait_id)
        {
            Some(TraitId::Std(std_trait)) => std_trait == StdTrait::Drop,
            Some(TraitId::User(symbol)) => {
                self.context
                    .index
                    .trait_item(symbol)
                    .is_some_and(|trait_item| {
                        trait_item.host.is_some() && self.direct_conformance_of(symbol).is_none()
                    })
            }
            None => true,
        }
    }

    /// The type parameters of `implementation` its witness is handed the glue of: those whose
    /// values its methods may drop.
    pub(crate) fn witness_dropped<'held>(
        &self,
        implementation: &'held Impl,
    ) -> Vec<&'held GenericParam> {
        if self.named_plainly(implementation) {
            return Vec::new();
        }
        self.dropped_params(
            implementation.generics.params.iter(),
            implementation.generics.bounds.iter(),
        )
    }

    /// The glue of each type parameter of `implementation` its witness is handed, as the witness
    /// declares it: a type parameter of the runtime's `DropGlue` of values of the parameter.
    pub(crate) fn witness_drop_generics(
        &self,
        implementation: &Impl,
    ) -> (Vec<Generic>, Vec<Requirement>) {
        let mut generics = Vec::new();
        let mut requirements = Vec::new();
        for param in self.witness_dropped(implementation) {
            let (generic, mut requirement) = drop_glue_generic(&param.id);
            requirement.right = SwiftType::Named {
                path: vec![self.parameter_name(&param.id)],
                arguments: Vec::new(),
            };
            generics.push(generic);
            requirements.push(requirement);
        }
        (generics, requirements)
    }

    /// What the members of the witness of `implementation` drop a value of each of its type
    /// parameters with: the glue the witness is handed of it.
    pub(crate) fn witness_glues(&self, implementation: &Impl) -> Vec<(GenericParamId, HeldGlue)> {
        self.witness_dropped(implementation)
            .into_iter()
            .map(|param| {
                (
                    param.id.clone(),
                    HeldGlue::Kind(drop_glue_parameter(&param.id)),
                )
            })
            .collect()
    }

    /// What `function`, a member of the witness of `implementation`, drops the iterator or the
    /// iterable it takes with, where it is `Sum::sum`, `Product::product`,
    /// `FromIterator::from_iter` or `Extend::extend`: the runtime's protocol hands it no glue type,
    /// so it drops one through the witness of its bound by `Iterator` or `IntoIterator`.
    pub(crate) fn iterated_glues(
        implementation: &Impl,
        function: &Function,
    ) -> Vec<(GenericParamId, HeldGlue)> {
        let Some(trait_ref) = &implementation.trait_ref else {
            return Vec::new();
        };
        let (stepping, glue) = if matches!(
            trait_ref.trait_id,
            TraitId::Std(StdTrait::Sum | StdTrait::Product)
        ) {
            (StdTrait::Iterator, Runtime::IteratedGlue)
        } else if matches!(
            trait_ref.trait_id,
            TraitId::Std(StdTrait::FromIterator | StdTrait::Extend)
        ) {
            (StdTrait::IntoIterator, Runtime::IntoIteratedGlue)
        } else {
            return Vec::new();
        };
        let offset = implementation.generics.bounds.len();
        function
            .generics
            .bounds
            .iter()
            .enumerate()
            .filter(|(_, bound)| bound.trait_id == TraitId::Std(stepping))
            .filter_map(|(position, bound)| {
                let Type::Parameter(param) = &bound.self_ty else {
                    return None;
                };
                let witness =
                    SwiftType::named(&witness_parameter(offset.saturating_add(position)), &[]);
                Some((param.clone(), HeldGlue::Kind(glue.ty(vec![witness]))))
            })
            .collect()
    }

    /// The glues a witness of `implementation` is handed at `arguments`, its type arguments, one
    /// for each type parameter whose values it may drop. A parameter it is handed none for, but
    /// one it takes as a function, may not be of a type with glue.
    pub(crate) fn handed_glues(
        &self,
        implementation: &Impl,
        arguments: &[Type],
        span: SpanId,
    ) -> Option<Vec<SwiftType>> {
        let dropped = self.witness_dropped(implementation);
        let owning = erased(&implementation.generics, ErasedOf::Parent);
        let mut glues = Vec::new();
        for (param, argument) in type_params(&implementation.generics).zip(arguments) {
            if dropped.iter().any(|held| held.id == param.id) {
                glues.push(self.drop_glue_type(argument, span)?);
            } else if param.may_need_drop
                && !owning.iter().any(|known| known.param == param.id)
                && self.glue(argument) != Glue::Nothing
            {
                self.error(
                    span,
                    "rydshift: a plainly named witness was requested with an unhanded drop glue",
                );
                return None;
            }
        }
        Some(glues)
    }

    /// The glue of `ty` as a type: the runtime's of nothing where it has none, the one this code
    /// is handed of a type parameter, and the module's enum of a type of no type parameter.
    pub(crate) fn drop_glue_type(&self, ty: &Type, span: SpanId) -> Option<SwiftType> {
        if !self.has_glue(ty, span)? {
            return Some(Runtime::NoGlue.ty(vec![self.swift_type(ty, Some(span))?]));
        }
        if let Some(glue) = self.projected_drop_glue(ty) {
            return Some(glue);
        }
        // What a bound of the standard library's gives that the code's bounds pin, or that the
        // standard library fixes, is dropped as that type, as the analysis of its glue reads it.
        if let Type::Projection {
            associated: AssociatedTypeId::Std(_),
            ..
        } = ty
            && let Some(known) = self.known_projection(ty)
        {
            return self.drop_glue_type(&known, span);
        }
        if let Type::Projection {
            trait_ref,
            associated,
        } = ty
            && let Some(glue) = self.associated_glue_type(trait_ref, associated, span)?
        {
            return Some(glue);
        }
        if let Type::Parameter(param) = ty {
            return self.parameter_drop_glue_type(param, span);
        }
        // What a bound of the standard library's gives is dropped by its witness.
        if let Type::Projection {
            trait_ref,
            associated: AssociatedTypeId::Std(associated),
        } = ty
        {
            // An iterator's item, of a value generic code holds as `Any`, by the glue its impl
            // gives.
            if let Some(glue) = self.erased_item_glue(trait_ref, *associated, span)? {
                return Some(glue);
            }
            // What a bound a trait declares of its associated type gives, by the glue beside the
            // trait's protocol.
            if let Some(glue) = self.declared_bound_glue(trait_ref, *associated, span)? {
                return Some(glue);
            }
            return self.witness_glue_type(trait_ref, *associated, span);
        }
        let (shape, projections, parameters) = glue_shape(ty);
        let mut constants = Vec::new();
        let shape = shape.with_constants_handed(&mut constants);
        let mut arguments = Vec::new();
        for param in &parameters {
            match projections
                .iter()
                .enumerate()
                .find(|(position, _)| projected_parameter(*position) == *param)
            {
                Some((_, projection)) => {
                    arguments.push(self.swift_type(projection, Some(span))?);
                    arguments.push(self.drop_glue_type(projection, span)?);
                }
                // A parameter as this code writes it: one it takes as a function is its `Owning`.
                None => {
                    arguments.push(self.swift_type(&Type::Parameter(param.clone()), Some(span))?);
                    arguments.push(self.parameter_drop_glue_type(param, span)?);
                }
            }
        }
        arguments.extend(self.glue_constant_kinds(&constants, span)?);
        Some(SwiftType::Named {
            path: self.glue_enum(&shape, (&parameters, &constants), span)?,
            arguments,
        })
    }

    /// The path of the module's enum that drops a value of `shape`, generic at each of
    /// `parameters` and at the kind of each of `constants`, declared the first time.
    pub(crate) fn glue_enum(
        &self,
        shape: &Type,
        (parameters, constants): (&[GenericParamId], &[HandedConstant]),
        span: SpanId,
    ) -> Option<Vec<String>> {
        let index = {
            let known = self
                .drop_glues
                .borrow()
                .iter()
                .position(|(glued, _)| glued == shape);
            match known {
                Some(index) => index,
                None => {
                    // Reserve the name before building the declaration: dropping this value may
                    // recursively declare glue for a field, which must receive the next name.
                    let index = self.drop_glues.borrow().len();
                    self.drop_glues.borrow_mut().push((shape.clone(), None));
                    let declaration =
                        self.drop_glue_declaration(shape, (parameters, constants), span)?;
                    let mut glues = self.drop_glues.borrow_mut();
                    let Some((_, reserved)) = glues.get_mut(index) else {
                        self.error(span, "rydshift: reserved drop glue has no declaration slot");
                        return None;
                    };
                    *reserved = Some(declaration);
                    index
                }
            }
        };
        let mut path = paths::namespace(self.module);
        path.push(drop_glue_enum(index));
        Some(path)
    }

    /// The glue type in scope for a type parameter: a witness's, a function's, or no glue.
    fn parameter_drop_glue_type(&self, param: &GenericParamId, span: SpanId) -> Option<SwiftType> {
        if self.owning_erased(param) {
            let ty = Type::Parameter(param.clone());
            let SwiftType::Named { arguments, .. } = self.swift_type(&ty, Some(span))? else {
                self.error(
                    span,
                    "rydshift: a type parameter taken as `Owning` is no named type",
                );
                return None;
            };
            return Some(Runtime::OwningGlue.ty(arguments));
        }
        if let Some((_, HeldGlue::Kind(glue))) = self
            .held_glues
            .borrow()
            .iter()
            .find(|(held, _)| held == param)
        {
            return Some(glue.clone());
        }
        if self
            .dropping
            .borrow()
            .iter()
            .any(|(dropped, _)| dropped == param)
        {
            return Some(drop_glue_parameter(param));
        }
        let ty = Type::Parameter(param.clone());
        if !self.has_glue(&ty, span)? {
            return Some(Runtime::NoGlue.ty(vec![self.swift_type(&ty, Some(span))?]));
        }
        self.error(
            span,
            "rydshift: the drop glue of a type parameter is not declared",
        );
        None
    }

    /// The enum that drops a value of `ty`, generic at each type parameter it names, named as the
    /// next the module declares.
    fn drop_glue_declaration(
        &self,
        ty: &Type,
        (parameters, constants): (&[GenericParamId], &[HandedConstant]),
        span: SpanId,
    ) -> Option<Declaration> {
        let constants = self.glue_constant_params(constants, span)?;
        // The enum is generic at each parameter, whatever the code that names it takes it as.
        let outer_dropping = self.dropping.replace(
            parameters
                .iter()
                .map(|param| (param.clone(), parameter(param)))
                .collect(),
        );
        let outer_erased = self.erased.take();
        let outer_renamed = self.renamed.take();
        let outer_consts = self.consts.replace(Self::held_consts(constants.iter()));
        let declared = self.shaped_glue_declaration(ty, (parameters, &constants), span);
        self.consts.replace(outer_consts);
        self.dropping.replace(outer_dropping);
        self.erased.replace(outer_erased);
        self.renamed.replace(outer_renamed);
        declared
    }

    fn shaped_glue_declaration(
        &self,
        ty: &Type,
        (parameters, constants): (&[GenericParamId], &[GenericParam]),
        span: SpanId,
    ) -> Option<Declaration> {
        let index = self.drop_glues.borrow().len().saturating_sub(1);
        let value = self.swift_type(ty, Some(span))?;
        let held = parameters
            .iter()
            .map(|param| (param.clone(), HeldGlue::Kind(drop_glue_parameter(param))))
            .collect();
        let outer = self.held_glues.replace(held);
        let body = self.drop_value(ty, Expression::name("value"), span);
        self.held_glues.replace(outer);
        let body = body?;
        let mut generics = Vec::new();
        let mut requirements = self.content_requirements(ty, parameter, span)?;
        for param in parameters {
            generics.push(Generic {
                name: parameter(param),
                conforms: None,
            });
            let (glue, requirement) = drop_glue_generic(param);
            generics.push(glue);
            requirements.push(requirement);
        }
        let (kinds, values) = self.const_generics(constants.iter(), span)?;
        generics.extend(kinds);
        requirements.extend(values);
        Some(Declaration::Witness {
            name: drop_glue_enum(index),
            generics,
            conforms: vec![Runtime::DropGlue.ty(Vec::new())],
            requirements,
            members: vec![
                Declaration::TypeAlias {
                    name: "Value".to_owned(),
                    ty: value.clone(),
                },
                Declaration::Function(SwiftFunction {
                    name: "drop".to_owned(),
                    is_static: true,
                    generics: Vec::new(),
                    params: vec![Param {
                        escaping: true,
                        label: None,
                        name: "value".to_owned(),
                        ty: value,
                        inout: false,
                    }],
                    throws: Some(panics()),
                    output: SwiftType::unit(),
                    requirements: Vec::new(),
                    body: Some(body),
                }),
            ],
        })
    }
}
