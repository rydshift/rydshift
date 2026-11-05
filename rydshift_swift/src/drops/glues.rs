//! Drop glue as a type, the runtime's `DropGlue`: what generic code that may drop values of a type
//! parameter is handed, so a protocol's requirements and their implementations use one
//! representation. Other glue is a caseless enum of the module, generic at every type
//! parameter and projection its value names.

use std::cell::RefCell;

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParam, GenericParamId};
use rydshift_ir::item::{Function, Impl, Trait};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::Glue;
use crate::SwiftCodegen;
use crate::generics::{type_params, witness_parameter};
use crate::paths;
use crate::runtime::{Runtime, panics};
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Generic, Param, Relation, Requirement,
    Statement, Type as SwiftType,
};
use crate::types::parameter;
use crate::witnesses::associated::associated_drop;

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

/// Whether a default of `trait_item` may drop a value of its `Self`, as one it holds or hands
/// to code handed its drop: the impls' witnesses then drop one, which the trait's protocol
/// requires.
pub(crate) fn drops_self(trait_item: &Trait) -> bool {
    trait_item
        .methods
        .iter()
        .any(|method| method.default.is_some())
}

/// The enum beside the protocol `protocol` that drops a value of a witness of it.
fn default_glue_name(protocol: &str) -> String {
    format!("{protocol}_Glue")
}

/// The enum that drops a value of the `index`th type whose glue a module hands on.
fn drop_glue_enum(index: usize) -> String {
    format!("drop_glue_{index}")
}

/// The type parameter a module's enum of drop glue is generic at for the projection at `index`
/// among those the type it drops holds: past every parameter an item declares, told apart by name.
fn projected_parameter(index: usize) -> GenericParamId {
    GenericParamId {
        index: u32::MAX,
        name: format!("Projected{index}"),
        is_self: false,
    }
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
    /// one of a trait that stands for a protocol of Swift's, which the platform's code names.
    pub(crate) fn named_plainly(&self, implementation: &Impl) -> bool {
        match implementation
            .trait_ref
            .as_ref()
            .map(|trait_ref| trait_ref.trait_id)
        {
            Some(TraitId::Std(std_trait)) => std_trait == StdTrait::Drop,
            Some(TraitId::User(symbol)) => self
                .context
                .index
                .trait_item(symbol)
                .is_some_and(|trait_item| trait_item.host.is_some()),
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
            let (generic, requirement) = drop_glue_generic(&param.id);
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

    /// What a default of `trait_item` drops a value of its `Self` with: the impl's witness, where
    /// its defaults take one by value, and nothing otherwise, where it may have glue.
    pub(crate) fn default_glues(&self, trait_item: &Trait) -> Vec<(GenericParamId, HeldGlue)> {
        trait_item
            .generics
            .params
            .iter()
            .filter(|param| param.id.is_self && param.may_need_drop)
            .map(|param| {
                let glue = match self.default_glue(trait_item) {
                    Some(glue) => HeldGlue::Kind(glue),
                    None => HeldGlue::Unhanded,
                };
                (param.id.clone(), glue)
            })
            .collect()
    }

    /// The glue a default of `trait_item` drops a value of `Self` with, where its impls' witnesses
    /// drop one: the enum beside the trait's protocol (`default_glue_declaration`) of `Self`.
    fn default_glue(&self, trait_item: &Trait) -> Option<SwiftType> {
        if !drops_self(trait_item) {
            return None;
        }
        let mut path = self
            .context
            .index
            .path(self.context.krate, trait_item.symbol)?;
        let last = path.pop()?;
        path.push(default_glue_name(&last));
        Some(SwiftType::Named {
            path,
            arguments: vec![SwiftType::Conforming],
        })
    }

    /// The enum beside the protocol `protocol` of a trait whose impls' witnesses drop a value of
    /// `Self`: the glue of a witness's values, which its `_dropValue` drops.
    pub(crate) fn default_glue_declaration(protocol: &str) -> Declaration {
        let witness = SwiftType::named("Witness", &[]);
        let value = witness.clone().member(VALUE, Vec::new());
        Declaration::Witness {
            name: default_glue_name(protocol),
            generics: vec![Generic {
                name: "Witness".to_owned(),
                conforms: Some(SwiftType::named(protocol, &[])),
            }],
            conforms: vec![Runtime::DropGlue.ty(Vec::new())],
            requirements: Vec::new(),
            members: vec![
                Declaration::TypeAlias {
                    name: VALUE.to_owned(),
                    ty: value.clone(),
                },
                Declaration::Function(SwiftFunction {
                    name: "drop".to_owned(),
                    is_static: true,
                    generics: Vec::new(),
                    params: vec![Param {
                        label: None,
                        name: "value".to_owned(),
                        ty: value,
                        inout: false,
                    }],
                    throws: Some(panics()),
                    output: SwiftType::unit(),
                    requirements: Vec::new(),
                    body: Some(vec![Statement::Expression(
                        Expression::TypeName(witness)
                            .member(&associated_drop(VALUE))
                            .call(vec![Expression::name("value")])
                            .tried(),
                    )]),
                }),
            ],
        }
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
        let mut glues = Vec::new();
        for (param, argument) in type_params(&implementation.generics).zip(arguments) {
            if dropped.iter().any(|held| held.id == param.id) {
                glues.push(self.drop_glue_type(argument, span)?);
            } else if param.may_need_drop && self.glue(argument) != Glue::Nothing {
                return self
                    .unsupported(Some(span), "generic code handed a type with a destructor");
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
        if let Type::Parameter(param) = ty {
            return self.parameter_drop_glue_type(param, span);
        }
        // The module's enum names no projection, which only the code it is in can: it is generic
        // at each, as at each type parameter.
        let projected = RefCell::new(Vec::new());
        let shape = ty.replaced(&|part| {
            let Type::Projection { .. } = part else {
                return None;
            };
            let mut projections = projected.borrow_mut();
            let position = projections
                .iter()
                .position(|known| known == part)
                .unwrap_or_else(|| {
                    projections.push(part.clone());
                    projections.len().saturating_sub(1)
                });
            Some(Type::Parameter(projected_parameter(position)))
        });
        let projections = projected.into_inner();
        let mut named = Vec::new();
        shape.collect_parameters(&mut named);
        let mut parameters = Vec::new();
        for param in named {
            if parameters.contains(&param) {
                continue;
            }
            parameters.push(param);
        }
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
                None => {
                    arguments.push(SwiftType::Named {
                        path: vec![parameter(param)],
                        arguments: Vec::new(),
                    });
                    arguments.push(self.parameter_drop_glue_type(param, span)?);
                }
            }
        }
        let index = {
            let known = self
                .drop_glues
                .borrow()
                .iter()
                .position(|(glued, _)| *glued == shape);
            match known {
                Some(index) => index,
                None => {
                    let declaration = self.drop_glue_declaration(&shape, &parameters, span)?;
                    let mut glues = self.drop_glues.borrow_mut();
                    glues.push((shape, declaration));
                    glues.len().saturating_sub(1)
                }
            }
        };
        let mut path = paths::namespace(self.module);
        path.push(drop_glue_enum(index));
        Some(SwiftType::Named { path, arguments })
    }

    /// The glue type in scope for a type parameter: a witness's, a function's, or no glue.
    fn parameter_drop_glue_type(&self, param: &GenericParamId, span: SpanId) -> Option<SwiftType> {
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
        parameters: &[GenericParamId],
        span: SpanId,
    ) -> Option<Declaration> {
        let index = self.drop_glues.borrow().len();
        let value = self.swift_type(ty, Some(span))?;
        let outer = self.held_glues.borrow().clone();
        let mut held = outer.clone();
        for param in parameters {
            held.push((param.clone(), HeldGlue::Kind(drop_glue_parameter(param))));
        }
        self.held_glues.replace(held);
        let body = self.drop_value(ty, Expression::name("value"), span);
        self.held_glues.replace(outer);
        let body = body?;
        let mut generics = Vec::new();
        let mut requirements = Vec::new();
        for param in parameters {
            generics.push(Generic {
                name: parameter(param),
                conforms: None,
            });
            let (glue, requirement) = drop_glue_generic(param);
            generics.push(glue);
            requirements.push(requirement);
        }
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
