//! Const parameters, which Swift has no value generics for, are represented by generic types
//! conforming to the runtime's `ConstValue`. Calls hand their metatypes, so a function can both
//! read a constant and hand it on to a witness. Types likewise hand those metatypes to drop glue,
//! allowing a destructor to read the const arguments of the value being dropped.

use rydshift_ir::call::ConstArgument;
use rydshift_ir::expression::{Expression, ExpressionKind, Literal};
use rydshift_ir::generics::{GenericParam, GenericParamId, GenericParamKind};
use rydshift_ir::item::Impl;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::body::adts::built;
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
    /// A type parameter of the witness, the runtime's `ConstValue` that gives it.
    Kind(SwiftType),
}

/// The name of the type parameter of a witness that gives its const parameter `param`.
pub(crate) fn const_kind_name(param: &GenericParamId) -> String {
    format!("Const{}", parameter(param))
}

/// The type parameter of a witness that gives its const parameter `param`.
pub(crate) fn const_kind(param: &GenericParamId) -> SwiftType {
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
        Literal::Str(text)
            if matches!(
                ty,
                Type::Reference {
                    mutable: false,
                    pointee
                } if **pointee == Type::Str
            ) =>
        {
            Some(
                Runtime::Str
                    .value()
                    .call(vec![SwiftExpression::Literal(SwiftLiteral::String(
                        text.clone(),
                    ))]),
            )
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
            Some(HeldConst::Kind(kind)) => Some(
                SwiftExpression::TypeName(kind)
                    .member("value")
                    .call(Vec::new()),
            ),
            None => {
                self.error(
                    span,
                    "rydshift: const parameter read outside its generic scope",
                );
                None
            }
        }
    }

    /// The const parameters of `implementation` its witness is generic at.
    fn witness_const_params<'held>(&self, implementation: &'held Impl) -> Vec<&'held GenericParam> {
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
        self.const_generics(self.witness_const_params(implementation).into_iter(), place)
    }

    /// The generic `ConstValue` kinds that carry `params`, and their value-type requirements.
    pub(crate) fn const_generics<'held>(
        &self,
        params: impl Iterator<Item = &'held GenericParam>,
        place: SpanId,
    ) -> Option<(Vec<Generic>, Vec<Requirement>)> {
        let mut generics = Vec::new();
        let mut requirements = Vec::new();
        for param in params {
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
        Self::held_consts(self.witness_const_params(implementation).into_iter())
    }

    /// What code generic at `params` reads each constant from.
    pub(crate) fn held_consts<'held>(
        params: impl Iterator<Item = &'held GenericParam>,
    ) -> Vec<(GenericParamId, HeldConst)> {
        params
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
        self.const_argument_kinds(given, span)
    }

    /// The `ConstValue` kind that gives each const argument.
    pub(crate) fn const_argument_kinds(
        &self,
        arguments: &[ConstArgument],
        span: SpanId,
    ) -> Option<Vec<SwiftType>> {
        let mut kinds = Vec::new();
        for argument in arguments {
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
                        None => {
                            self.error(span, "rydshift: const argument outside its generic scope");
                            return None;
                        }
                    }
                }
                ConstArgument::Value { value, ty } => self.const_value_type(value, ty, span)?,
                ConstArgument::Built { expression, key } => {
                    let value = self.structural_const_expression(expression, span)?;
                    self.const_expression_type(key, Vec::new(), value, &expression.ty, span)?
                }
            });
        }
        Some(kinds)
    }

    /// The enum of the module that gives `value`, of `ty`, declared the first time it is named.
    pub(crate) fn const_value_type(
        &self,
        value: &Literal,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftType> {
        let literal = scalar_literal(value, ty).or_else(|| {
            self.error(
                span,
                "rydshift: a witness's scalar const argument has a type rustc forbids for const parameters",
            );
            None
        })?;
        self.const_expression_type(&format!("{value:?}"), Vec::new(), literal, ty, span)
    }

    /// The enum that gives a scalar or structural const expression to generic Swift code.
    pub(crate) fn const_expression_type(
        &self,
        key: &str,
        mut body: Vec<Statement>,
        value: SwiftExpression,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftType> {
        let known = self
            .const_values
            .borrow()
            .iter()
            .position(|(held, held_ty, _)| held == key && held_ty == ty);
        let index = match known {
            Some(index) => index,
            None => {
                let index = self.const_values.borrow().len();
                let given = self.swift_type(ty, Some(span))?;
                body.push(Statement::Return(Some(value)));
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
                            body: Some(body),
                        }),
                    ],
                };
                self.const_values
                    .borrow_mut()
                    .push((key.to_owned(), ty.clone(), declaration));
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

    /// A structural const expression, which rustc restricts to literals and products of them.
    fn structural_const_expression(
        &self,
        expression: &Expression,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if let ExpressionKind::Literal(literal) = &expression.kind {
            let Some(value) = scalar_literal(literal, &expression.ty) else {
                self.error(
                    span,
                    "rydshift: structural const contains a non-scalar leaf",
                );
                return None;
            };
            return Some(value);
        }
        if let ExpressionKind::Tuple(parts) = &expression.kind {
            let values: Vec<SwiftExpression> = parts
                .iter()
                .map(|part| self.structural_const_expression(part, span))
                .collect::<Option<Vec<_>>>()?;
            return match values.as_slice() {
                [] => Some(SwiftExpression::Tuple(Vec::new())),
                [_] => Some(Runtime::Tuple1.value().call(values)),
                [_, _, ..] => Some(SwiftExpression::Tuple(values)),
            };
        }
        if let ExpressionKind::Array(parts) = &expression.kind {
            return Some(SwiftExpression::Array(
                parts
                    .iter()
                    .map(|part| self.structural_const_expression(part, span))
                    .collect::<Option<Vec<_>>>()?,
            ));
        }
        if let ExpressionKind::Borrow { place, .. }
        | ExpressionKind::Coerce { operand: place, .. } = &expression.kind
        {
            return self.structural_const_expression(place, span);
        }
        if let ExpressionKind::Adt {
            symbol,
            variant,
            fields,
            ..
        } = &expression.kind
        {
            let declared = self
                .context
                .index
                .adt(*symbol)
                .and_then(|adt| adt.fields())
                .and_then(|fields| {
                    fields
                        .variants
                        .get(*variant)
                        .map(|variant| (fields.kind, variant))
                });
            let Some((kind, declared)) = declared else {
                self.error(
                    span,
                    "rydshift: structural const has an undeclared ADT variant",
                );
                return None;
            };
            let values = fields
                .iter()
                .map(|(index, field)| {
                    Some((*index, self.structural_const_expression(field, span)?))
                })
                .collect::<Option<Vec<_>>>()?;
            return Some(built(
                kind,
                declared,
                self.swift_type(&expression.ty, Some(span))?,
                values,
                None,
            ));
        }
        self.error(
            span,
            "rydshift: structural const contains a non-structural expression",
        );
        None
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
    /// The generic kind and metatype parameter for each const parameter of `params`.
    pub(crate) fn const_params(
        &mut self,
        params: impl Iterator<Item = &'ir GenericParam>,
        span: SpanId,
    ) -> Option<(Vec<Generic>, Vec<Requirement>, Vec<Param>)> {
        let mut generics = Vec::new();
        let mut requirements = Vec::new();
        let mut declared = Vec::new();
        for param in params {
            let GenericParamKind::Const(ty) = &param.kind else {
                continue;
            };
            let name = self.fresh(&parameter(&param.id));
            let kind = const_kind(&param.id);
            self.module
                .consts
                .borrow_mut()
                .push((param.id.clone(), HeldConst::Kind(kind.clone())));
            generics.push(Generic {
                name: const_kind_name(&param.id),
                conforms: Some(Runtime::ConstValue.ty(Vec::new())),
            });
            requirements.push(Requirement {
                left: kind.clone().member("Value", Vec::new()),
                relation: Relation::Same,
                right: self.ty(ty, span)?,
            });
            declared.push(Param {
                escaping: true,
                label: None,
                name,
                ty: SwiftType::Metatype(Box::new(kind)),
                inout: false,
            });
        }
        Some((generics, requirements, declared))
    }

    /// The values a call passes for its callee's const parameters: the caller's own, a scalar,
    /// or a value built of parts.
    pub(crate) fn const_arguments(
        &mut self,
        arguments: &'ir [ConstArgument],
        span: SpanId,
        _out: &mut Vec<Statement>,
    ) -> Option<Vec<SwiftExpression>> {
        let mut values = Vec::new();
        for argument in arguments {
            values.push(match argument {
                ConstArgument::Parameter(id) => {
                    let held = self
                        .module
                        .consts
                        .borrow()
                        .iter()
                        .find(|(param, _)| param == id)
                        .map(|(_, held)| held.clone());
                    match held {
                        Some(HeldConst::Kind(kind)) => SwiftExpression::Metatype(kind),
                        None => {
                            self.module
                                .error(span, "rydshift: const argument outside its generic scope");
                            return None;
                        }
                    }
                }
                ConstArgument::Value { value, ty } => {
                    SwiftExpression::Metatype(self.module.const_value_type(value, ty, span)?)
                }
                ConstArgument::Built { expression, key } => {
                    let value = self.module.structural_const_expression(expression, span)?;
                    SwiftExpression::Metatype(self.module.const_expression_type(
                        key,
                        Vec::new(),
                        value,
                        &expression.ty,
                        span,
                    )?)
                }
            });
        }
        Some(values)
    }
}
