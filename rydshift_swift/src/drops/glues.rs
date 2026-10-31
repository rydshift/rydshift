//! Drop glue as a type, the runtime's `DropGlue`: what a witness generic at a type parameter whose
//! values it drops is handed for it, since its members, a protocol's requirements, are handed no
//! function that drops one. The glue of a type of no type parameter is a caseless enum of the
//! module that drops a value of it, one per type the module hands on.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParam, GenericParamId};
use rydshift_ir::item::{Code, Impl, Trait};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::Glue;
use crate::SwiftCodegen;
use crate::generics::type_params;
use crate::paths;
use crate::runtime::{Runtime, panic_type};
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Generic, Param, Relation, Requirement,
    Type as SwiftType,
};
use crate::types::parameter;
use crate::witnesses::associated::associated_drop;

/// What drops a value of a type parameter of the code being generated, where it is handed no
/// function that does.
#[derive(Clone, Debug)]
pub(crate) enum HeldGlue {
    /// A type parameter of a witness: the runtime's `DropGlue` of its values, a type parameter of
    /// the witness too.
    Kind(SwiftType),
    /// `Self` of a trait's default: the impl's witness, through its `_dropValue`.
    Witness,
    /// `Self` of a default of a trait whose impls' witnesses drop none of its values.
    Unhanded,
}

impl HeldGlue {
    /// What drops a value, called with it: none for glue nothing hands.
    pub(crate) fn callee(&self) -> Option<Expression> {
        match self {
            HeldGlue::Kind(kind) => Some(Expression::TypeName(kind.clone()).member("drop")),
            HeldGlue::Witness => {
                Some(Expression::TypeName(SwiftType::Conforming).member(&associated_drop(VALUE)))
            }
            HeldGlue::Unhanded => None,
        }
    }
}

/// The name a trait's protocol gives its `Self`, whose values a witness drops in `_dropValue`.
pub(crate) const VALUE: &str = "Value";

/// Whether a default of `trait_item` holds a value of its `Self`, other than behind a reference,
/// in a parameter or a local: the impls' witnesses then drop one, which the trait's protocol
/// requires.
pub(crate) fn drops_self(trait_item: &Trait) -> bool {
    let holds_self = |ty: &Type| {
        if let Type::Reference { .. } = ty {
            return false;
        }
        let mut named = Vec::new();
        ty.collect_parameters(&mut named);
        named.iter().any(|param| param.is_self)
    };
    trait_item
        .methods
        .iter()
        .filter_map(|method| method.default.as_ref())
        .any(|default| match &default.code {
            Code::Body { body, .. } => body.locals.iter().any(|local| holds_self(&local.ty)),
            Code::Island(_) => false,
        })
}

/// The enum that drops a value of the `index`th type whose glue a module hands on.
fn drop_glue_enum(index: usize) -> String {
    format!("drop_glue_{index}")
}

/// The name of the type parameter of a witness that is the glue of its type parameter `param`.
fn drop_glue_name(param: &GenericParamId) -> String {
    format!("Drop{}", parameter(param))
}

/// The type parameter of a witness that is the glue of its type parameter `param`.
fn drop_glue_parameter(param: &GenericParamId) -> SwiftType {
    SwiftType::Named {
        path: vec![drop_glue_name(param)],
        arguments: Vec::new(),
    }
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
            let glue = drop_glue_parameter(&param.id);
            requirements.push(Requirement {
                left: glue.clone().member("Value", Vec::new()),
                relation: Relation::Same,
                right: SwiftType::Named {
                    path: vec![parameter(&param.id)],
                    arguments: Vec::new(),
                },
            });
            generics.push(Generic {
                name: drop_glue_name(&param.id),
                conforms: Some(Runtime::DropGlue.ty(Vec::new())),
            });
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

    /// What a default of `trait_item` drops a value of its `Self` with: the impl's witness, where
    /// its defaults take one by value, and nothing otherwise, where it may have glue.
    pub(crate) fn default_glues(&self, trait_item: &Trait) -> Vec<(GenericParamId, HeldGlue)> {
        trait_item
            .generics
            .params
            .iter()
            .filter(|param| param.id.is_self && param.may_need_drop)
            .map(|param| {
                let glue = if drops_self(trait_item) {
                    HeldGlue::Witness
                } else {
                    HeldGlue::Unhanded
                };
                (param.id.clone(), glue)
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
        if let Type::Parameter(param) = ty
            && let Some((_, HeldGlue::Kind(glue))) = self
                .held_glues
                .borrow()
                .iter()
                .find(|(held, _)| held == param)
        {
            return Some(glue.clone());
        }
        let mut named = Vec::new();
        ty.collect_parameters(&mut named);
        if !named.is_empty() {
            return self.unsupported(
                Some(span),
                "the drop of a type of a type parameter handed on as a witness's",
            );
        }
        let index = {
            let known = self
                .drop_glues
                .borrow()
                .iter()
                .position(|(glued, _)| glued == ty);
            match known {
                Some(index) => index,
                None => {
                    let declaration = self.drop_glue_declaration(ty, span)?;
                    let mut glues = self.drop_glues.borrow_mut();
                    glues.push((ty.clone(), declaration));
                    glues.len().saturating_sub(1)
                }
            }
        };
        let mut path = paths::namespace(self.module);
        path.push(drop_glue_enum(index));
        Some(SwiftType::Named {
            path,
            arguments: Vec::new(),
        })
    }

    /// The enum that drops a value of `ty`, a type of no type parameter, named as the next the
    /// module declares.
    fn drop_glue_declaration(&self, ty: &Type, span: SpanId) -> Option<Declaration> {
        let index = self.drop_glues.borrow().len();
        let value = self.swift_type(ty, Some(span))?;
        let body = self.drop_value(ty, Expression::name("value"), span)?;
        Some(Declaration::Witness {
            name: drop_glue_enum(index),
            generics: Vec::new(),
            conforms: vec![Runtime::DropGlue.ty(Vec::new())],
            requirements: Vec::new(),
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
                    throws: Some(panic_type()),
                    output: SwiftType::unit(),
                    requirements: Vec::new(),
                    body: Some(body),
                }),
            ],
        })
    }

    /// The enums of the glues this module hands on.
    pub(crate) fn drop_glue_declarations(&self) -> Vec<Declaration> {
        self.drop_glues
            .take()
            .into_iter()
            .map(|(_, declaration)| declaration)
            .collect()
    }
}
