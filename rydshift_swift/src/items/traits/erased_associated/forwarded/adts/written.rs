//! What a struct or an enum of the crate's is as Swift writes it, and what makes one of its values
//! again of the arm of the variant it is.

use rydshift_ir::adt::Adt;
use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::types::{Type, Tys};

use crate::SwiftCodegen;
use crate::items::adts::VARIANT;
use crate::swift::{Expression, Literal, Statement, Type as SwiftType};

/// What returns the value of the arm of the variant `held` is, the last one where it is none of
/// the others.
pub(super) fn arms_body(held: Expression, mut arms: Vec<Expression>) -> Option<Vec<Statement>> {
    let last = arms.pop()?;
    if arms.is_empty() {
        return Some(vec![Statement::Return(Some(last))]);
    }
    Some(vec![Statement::Switch {
        value: held.member(VARIANT),
        cases: (0_u128..)
            .zip(arms)
            .map(|(position, arm)| {
                (
                    Literal::Integer {
                        magnitude: position,
                        negative: false,
                    },
                    vec![Statement::Return(Some(arm))],
                )
            })
            .collect(),
        default: vec![Statement::Return(Some(last))],
    }])
}

impl<'ir> SwiftCodegen<'ir> {
    /// The struct or enum of the crate's Swift writes at `path`, and the names of the parameters
    /// it is generic at, in order: each type parameter it keeps, then each projection it holds. A
    /// value carries nothing of a constant it is generic at.
    pub(super) fn adt_written(&self, path: &[String]) -> Option<(&'ir Adt, Vec<String>)> {
        self.context.index.adts().find_map(|adt| {
            let mut parameters: Vec<Type> = adt
                .generics
                .params
                .iter()
                .filter(|param| matches!(param.kind, GenericParamKind::Type))
                .map(|param| Type::Parameter(param.id.clone()))
                .collect();
            let own = Type::Adt(adt.symbol, Tys::new(parameters.clone()), Box::default());
            if self
                .context
                .index
                .type_path(self.context.krate, &own)
                .as_deref()
                != Some(path)
            {
                return None;
            }
            parameters.extend(adt.projections.iter().cloned());
            let written = self.holding_projections(&adt.projections, || {
                self.swift_type(
                    &Type::Adt(adt.symbol, Tys::new(parameters), Box::default()),
                    None,
                )
            })?;
            let SwiftType::Named {
                path: at,
                arguments,
            } = written
            else {
                return None;
            };
            if at != path {
                return None;
            }
            let names = arguments
                .iter()
                .map(|argument| match argument {
                    SwiftType::Named { path, arguments } if arguments.is_empty() => {
                        path.first().cloned()
                    }
                    SwiftType::Named { .. }
                    | SwiftType::Member { .. }
                    | SwiftType::Tuple(_)
                    | SwiftType::Metatype(_)
                    | SwiftType::Function { .. }
                    | SwiftType::Conforming
                    | SwiftType::Any
                    | SwiftType::Existential(_)
                    | SwiftType::Opaque(_) => None,
                })
                .collect::<Option<Vec<String>>>()?;
            Some((adt, names))
        })
    }
}

/// `ty`, each of `names`, a type's parameters, the type at the same place among `arguments`.
pub(super) fn substituted(ty: &SwiftType, names: &[String], arguments: &[SwiftType]) -> SwiftType {
    let each = |parts: &[SwiftType]| -> Vec<SwiftType> {
        parts
            .iter()
            .map(|part| substituted(part, names, arguments))
            .collect()
    };
    match ty {
        SwiftType::Named {
            path,
            arguments: parts,
        } => match path.as_slice() {
            [name] if parts.is_empty() => names
                .iter()
                .position(|known| known == name)
                .and_then(|position| arguments.get(position))
                .cloned()
                .unwrap_or_else(|| ty.clone()),
            _ => SwiftType::Named {
                path: path.clone(),
                arguments: each(parts),
            },
        },
        SwiftType::Member {
            base,
            name,
            arguments: parts,
        } => SwiftType::Member {
            base: Box::new(substituted(base, names, arguments)),
            name: name.clone(),
            arguments: each(parts),
        },
        SwiftType::Tuple(parts) => SwiftType::Tuple(each(parts)),
        SwiftType::Opaque(parts) => SwiftType::Opaque(each(parts)),
        SwiftType::Metatype(inner) => {
            SwiftType::Metatype(Box::new(substituted(inner, names, arguments)))
        }
        SwiftType::Existential(inner) => {
            SwiftType::Existential(Box::new(substituted(inner, names, arguments)))
        }
        SwiftType::Function {
            params,
            throws,
            output,
        } => SwiftType::Function {
            params: each(params),
            throws: throws.clone(),
            output: Box::new(substituted(output, names, arguments)),
        },
        SwiftType::Conforming => SwiftType::Conforming,
        SwiftType::Any => SwiftType::Any,
    }
}
