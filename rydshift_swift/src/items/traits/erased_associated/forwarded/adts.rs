//! A value of a struct or an enum of the crate's that a forwarding enum's requirement takes or
//! gives, of the protocol's associated types as the enum declares them on one side and as the
//! opened witness does on the other: made again of each of its fields as the other side's, as a
//! move of it moves each field, an enum's of the variant it is.

use std::cell::RefCell;

use rydshift_ir::adt::{Adt, AdtKind, Variant};
use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::body::adts::built;
use crate::items::adts::{VARIANT, accessor};
use crate::items::field_name;
use crate::items::recast::{Leaf, Remade, recast_through};
use crate::swift::{Expression, Literal, Statement, Type as SwiftType};

/// What makes a struct or an enum of the crate's of the other side's, each of its fields
/// recast, where it holds no destructor of its own and does not hold itself.
pub(super) struct Adts<'codegen, 'ir> {
    pub(super) codegen: &'codegen SwiftCodegen<'ir>,
    pub(super) visiting: RefCell<Vec<SymbolId>>,
}

impl Remade for Adts<'_, '_> {
    fn remade(
        &self,
        value: Expression,
        from: &SwiftType,
        to: &SwiftType,
        leaf: Leaf<'_>,
    ) -> Option<Expression> {
        let (
            SwiftType::Named {
                path: from_path,
                arguments: from_arguments,
            },
            SwiftType::Named {
                path: to_path,
                arguments: to_arguments,
            },
        ) = (from, to)
        else {
            return None;
        };
        if from_path != to_path || from_arguments.len() != to_arguments.len() {
            return None;
        }
        let (adt, names) = self.codegen.adt_written(from_path)?;
        if names.len() != from_arguments.len()
            || self.codegen.kept_destructor_impl(adt).is_some()
            || self.visiting.borrow().contains(&adt.symbol)
        {
            return None;
        }
        let shape = adt.fields()?;
        self.visiting.borrow_mut().push(adt.symbol);
        let made = self.made(
            value,
            shape.kind,
            &shape.variants,
            (&names, from_arguments, to_arguments),
            to,
            leaf,
        );
        self.visiting.borrow_mut().pop();
        made
    }
}

impl Adts<'_, '_> {
    /// `value`, a struct or an enum of `variants`, made again as `to`, each field read as the type
    /// the type's parameters, `names`, are `from` and made the type they are `to`.
    fn made(
        &self,
        value: Expression,
        kind: AdtKind,
        variants: &[Variant],
        (names, from, to_arguments): (&[String], &[SwiftType], &[SwiftType]),
        to: &SwiftType,
        leaf: Leaf<'_>,
    ) -> Option<Expression> {
        let mut arms = Vec::new();
        let held = Expression::name("held");
        for variant in variants {
            let mut fields = Vec::new();
            for (index, field) in variant.fields.iter().enumerate() {
                let declared = self.codegen.swift_type(&field.ty, None)?;
                let from_field = substituted(&declared, names, from);
                let to_field = substituted(&declared, names, to_arguments);
                let member = match kind {
                    AdtKind::Struct => field_name(field, index),
                    AdtKind::Enum => accessor(variant, index),
                };
                fields.push((
                    index,
                    recast_through(
                        held.clone().member(&member),
                        &from_field,
                        &to_field,
                        leaf,
                        self,
                    )?,
                ));
            }
            arms.push(built(kind, variant, to.clone(), fields, None));
        }
        let last = arms.pop()?;
        let body = if arms.is_empty() {
            vec![Statement::Return(Some(last))]
        } else {
            vec![Statement::Switch {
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
            }]
        };
        let from_type = SwiftType::Named {
            path: match to {
                SwiftType::Named { path, .. } => path.clone(),
                SwiftType::Member { .. }
                | SwiftType::Tuple(_)
                | SwiftType::Metatype(_)
                | SwiftType::Function { .. }
                | SwiftType::Conforming
                | SwiftType::Existential(_)
                | SwiftType::Opaque(_) => return None,
            },
            arguments: from.to_vec(),
        };
        Some(
            Expression::Closure {
                params: vec![("held".to_owned(), from_type)],
                throws: None,
                output: to.clone(),
                body,
            }
            .call(vec![value]),
        )
    }
}

impl<'ir> SwiftCodegen<'ir> {
    /// The struct or enum of the crate's Swift writes at `path`, and the names of the parameters
    /// it is generic at, in order: none where it is generic at a constant or names a projection,
    /// whose Swift type is generic at more than its type parameters.
    fn adt_written(&self, path: &[String]) -> Option<(&'ir Adt, Vec<String>)> {
        self.context.index.adts().find_map(|adt| {
            if !adt.projections.is_empty()
                || adt
                    .generics
                    .params
                    .iter()
                    .any(|param| matches!(param.kind, GenericParamKind::Const(_)))
            {
                return None;
            }
            let parameters: Vec<Type> = adt
                .generics
                .params
                .iter()
                .filter(|param| matches!(param.kind, GenericParamKind::Type))
                .map(|param| Type::Parameter(param.id.clone()))
                .collect();
            let written =
                self.swift_type(&Type::Adt(adt.symbol, parameters, Box::default()), None)?;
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
                    | SwiftType::Existential(_)
                    | SwiftType::Opaque(_) => None,
                })
                .collect::<Option<Vec<String>>>()?;
            Some((adt, names))
        })
    }
}

/// `ty`, each of `names`, a type's parameters, the type at the same place among `arguments`.
fn substituted(ty: &SwiftType, names: &[String], arguments: &[SwiftType]) -> SwiftType {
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
    }
}
