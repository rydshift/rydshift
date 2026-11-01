//! Const parameters, which Swift has no generics of: a type keeps none, so a value of it carries
//! nothing of them, and a function of a module or of a type's own impl is handed the value of
//! each of its impl's and its own, after the witnesses of its bounds, which a call passes from
//! its const arguments, and a default of a trait generic over constants the trait's, which the
//! impl that takes it hands it. The witness of a trait impl generic over constants is generic at a
//! type that gives each, the runtime's `ConstValue`: a caseless enum of the module for a constant
//! a proof names, or the type the code naming it is generic at. A destructor's witness is named
//! at its type parameters alone, so a destructor that reads its impl's is refused.

use rydshift_ir::call::ConstArgument;
use rydshift_ir::expression::Literal;
use rydshift_ir::generics::{GenericParam, GenericParamId, GenericParamKind};
use rydshift_ir::item::Impl;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::paths;
use crate::runtime::Runtime;
use crate::swift::{
    Declaration, Expression as SwiftExpression, Function as SwiftFunction, Generic,
    Literal as SwiftLiteral, Param, Relation, Requirement, Statement, Type as SwiftType,
};
use crate::types::{integer, parameter};

/// What gives the value of a const parameter the code being generated reads.
#[derive(Clone, Debug)]
pub(crate) enum HeldConst {
    /// A parameter of the function, which holds the value.
    Value(String),
    /// A type parameter of the witness, the runtime's `ConstValue` that gives it.
    Kind(SwiftType),
}

/// The name of the type parameter of a witness that gives its const parameter `param`.
fn const_kind_name(param: &GenericParamId) -> String {
    format!("Const{}", parameter(param))
}

/// The type parameter of a witness that gives its const parameter `param`.
fn const_kind(param: &GenericParamId) -> SwiftType {
    SwiftType::Named {
        path: vec![const_kind_name(param)],
        arguments: Vec::new(),
    }
}

/// The enum of a module that gives the `index`th constant the module hands a witness.
fn const_value_enum(index: usize) -> String {
    format!("const_value_{index}")
}

/// `value`, of the scalar type `ty`, as a Swift literal of that type.
pub(crate) fn scalar_literal(value: &Literal, ty: &Type) -> Option<SwiftExpression> {
    match value {
        Literal::Bool(value) if *ty == Type::Bool => {
            Some(SwiftExpression::Literal(SwiftLiteral::Bool(*value)))
        }
        Literal::Char(character) if *ty == Type::Char => Some(SwiftExpression::Typed {
            literal: SwiftLiteral::Scalar(*character),
            ty: SwiftType::named("Swift", &["Unicode", "Scalar"]),
        }),
        Literal::Int {
            magnitude,
            negative,
        } => {
            let Type::Int(int) = ty else {
                return None;
            };
            Some(SwiftExpression::Typed {
                literal: SwiftLiteral::Integer {
                    magnitude: *magnitude,
                    negative: *negative,
                },
                ty: integer(*int),
            })
        }
        Literal::Unit
        | Literal::Bool(_)
        | Literal::Char(_)
        | Literal::Str(_)
        | Literal::Bytes(_)
        | Literal::Float(_)
        | Literal::Std(_)
        | Literal::ConstParameter(_) => None,
    }
}

impl SwiftCodegen<'_> {
    /// The value of the const parameter `id` where the code being generated is handed it.
    pub(crate) fn const_value(&self, id: &GenericParamId, span: SpanId) -> Option<SwiftExpression> {
        let handed = self
            .consts
            .borrow()
            .iter()
            .find(|(param, _)| param == id)
            .map(|(_, held)| held.clone());
        match handed {
            Some(HeldConst::Value(name)) => Some(SwiftExpression::Name(name)),
            Some(HeldConst::Kind(kind)) => Some(
                SwiftExpression::TypeName(kind)
                    .member("value")
                    .call(Vec::new()),
            ),
            None => self.unsupported(
                Some(span),
                "a const parameter nothing hands the code that reads it, such as a destructor's",
            ),
        }
    }

    /// The const parameters of `implementation` its witness is generic at: none of a witness
    /// named at its type parameters and the witnesses of its bounds alone.
    fn witness_const_params<'held>(&self, implementation: &'held Impl) -> Vec<&'held GenericParam> {
        if self.named_plainly(implementation) {
            return Vec::new();
        }
        implementation
            .generics
            .params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Const(_)))
            .collect()
    }

    /// The type parameters of the witness of `implementation` that give its constants, each of
    /// the value's type.
    pub(crate) fn witness_const_generics(
        &self,
        implementation: &Impl,
        place: SpanId,
    ) -> Option<(Vec<Generic>, Vec<Requirement>)> {
        let mut generics = Vec::new();
        let mut requirements = Vec::new();
        for param in self.witness_const_params(implementation) {
            let GenericParamKind::Const(ty) = &param.kind else {
                continue;
            };
            requirements.push(Requirement {
                left: const_kind(&param.id).member("Value", Vec::new()),
                relation: Relation::Same,
                right: self.swift_type(ty, Some(place))?,
            });
            generics.push(Generic {
                name: const_kind_name(&param.id),
                conforms: Some(Runtime::ConstValue.ty(Vec::new())),
            });
        }
        Some((generics, requirements))
    }

    /// What the members of the witness of `implementation` read each of its constants from.
    pub(crate) fn witness_consts(&self, implementation: &Impl) -> Vec<(GenericParamId, HeldConst)> {
        self.witness_const_params(implementation)
            .into_iter()
            .map(|param| (param.id.clone(), HeldConst::Kind(const_kind(&param.id))))
            .collect()
    }

    /// The type that gives each constant of the witness of `implementation`, of `arguments`,
    /// the impl's const arguments first.
    pub(crate) fn witness_const_kinds(
        &self,
        implementation: &Impl,
        arguments: &[ConstArgument],
        span: SpanId,
    ) -> Option<Vec<SwiftType>> {
        let params = self.witness_const_params(implementation);
        if params.is_empty() {
            return Some(Vec::new());
        }
        let Some(given) = arguments.get(..params.len()) else {
            self.error(
                span,
                "rydshift: the witness of an impl named without the constants it is generic at",
            );
            return None;
        };
        let mut kinds = Vec::new();
        for argument in given {
            kinds.push(match argument {
                ConstArgument::Parameter(id) => {
                    let held = self
                        .consts
                        .borrow()
                        .iter()
                        .find(|(param, _)| param == id)
                        .map(|(_, held)| held.clone());
                    match held {
                        Some(HeldConst::Kind(kind)) => kind,
                        Some(HeldConst::Value(_)) | None => {
                            return self.unsupported(
                                Some(span),
                                "a const parameter of a function handed on as a witness's",
                            );
                        }
                    }
                }
                ConstArgument::Value { value, ty } => self.const_value_type(value, ty, span)?,
                ConstArgument::Built(_) => {
                    return self.unsupported(
                        Some(span),
                        "a constant built of parts handed on as a witness's",
                    );
                }
            });
        }
        Some(kinds)
    }

    /// The enum of the module that gives `value`, of `ty`, declared the first time it is named.
    fn const_value_type(&self, value: &Literal, ty: &Type, span: SpanId) -> Option<SwiftType> {
        let known = self
            .const_values
            .borrow()
            .iter()
            .position(|(held, held_ty, _)| held == value && held_ty == ty);
        let index = match known {
            Some(index) => index,
            None => {
                let index = self.const_values.borrow().len();
                let Some(literal) = scalar_literal(value, ty) else {
                    return self.unsupported(
                        Some(span),
                        "a constant of this type handed on as a witness's",
                    );
                };
                let given = self.swift_type(ty, Some(span))?;
                let declaration = Declaration::Witness {
                    name: const_value_enum(index),
                    generics: Vec::new(),
                    conforms: vec![Runtime::ConstValue.ty(Vec::new())],
                    requirements: Vec::new(),
                    members: vec![
                        Declaration::TypeAlias {
                            name: "Value".to_owned(),
                            ty: given.clone(),
                        },
                        Declaration::Function(SwiftFunction {
                            name: "value".to_owned(),
                            is_static: true,
                            generics: Vec::new(),
                            params: Vec::new(),
                            throws: None,
                            output: given,
                            requirements: Vec::new(),
                            body: Some(vec![Statement::Return(Some(literal))]),
                        }),
                    ],
                };
                self.const_values
                    .borrow_mut()
                    .push((value.clone(), ty.clone(), declaration));
                index
            }
        };
        let mut path = paths::namespace(self.module);
        path.push(const_value_enum(index));
        Some(SwiftType::Named {
            path,
            arguments: Vec::new(),
        })
    }

    /// The enums of the constants this module hands its witnesses.
    pub(crate) fn const_value_declarations(&self) -> Vec<Declaration> {
        self.const_values
            .take()
            .into_iter()
            .map(|(_, _, declaration)| declaration)
            .collect()
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// The parameter of each const parameter of `params` the function is handed, in their
    /// order, each named as Rust names it unless the function already declares that name.
    pub(crate) fn const_params(
        &mut self,
        params: impl Iterator<Item = &'ir GenericParam>,
        span: SpanId,
    ) -> Option<Vec<Param>> {
        let mut declared = Vec::new();
        for param in params {
            let GenericParamKind::Const(ty) = &param.kind else {
                continue;
            };
            let name = self.fresh(&parameter(&param.id));
            self.module
                .consts
                .borrow_mut()
                .push((param.id.clone(), HeldConst::Value(name.clone())));
            declared.push(Param {
                label: None,
                name,
                ty: self.ty(ty, span)?,
                inout: false,
            });
        }
        Some(declared)
    }

    /// The values a call passes for its callee's const parameters: the caller's own, a scalar,
    /// or a value built of parts.
    pub(crate) fn const_arguments(
        &mut self,
        arguments: &'ir [ConstArgument],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Vec<SwiftExpression>> {
        let mut values = Vec::new();
        for argument in arguments {
            values.push(match argument {
                ConstArgument::Parameter(id) => self.module.const_value(id, span)?,
                ConstArgument::Value { value, ty } => self.literal(value, ty, span)?,
                ConstArgument::Built(built) => self.value(built, out)?,
            });
        }
        Some(values)
    }
}
