//! A value of a struct or an enum of the crate's that a forwarding enum's requirement takes or
//! gives, of the protocol's associated types as the enum declares them on one side and as the
//! opened witness does on the other: made again of each of its fields as the other side's, as a
//! move of it moves each field, an enum's of the variant it is, by a function of the type's.

use std::cell::RefCell;

use rydshift_ir::adt::{Adt, AdtKind};
use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::body::adts::built;
use crate::items::adts::{VARIANT, accessor};
use crate::items::field_name;
use crate::items::recast::{Leaf, Remade, recast_through};
use crate::swift::{
    Declaration, Expression, Function, Generic, Literal, Param, Statement, Type as SwiftType,
};

/// What makes a struct or an enum of the crate's of the other side's, where it keeps no
/// destructor: a function of the type's declared beside the enum `prefix`, generic at what each of
/// the type's parameters is on either side and handed what makes one of the other, which makes
/// each field again and calls itself where the type holds itself.
pub(super) struct Adts<'codegen, 'ir> {
    pub(super) codegen: &'codegen SwiftCodegen<'ir>,
    pub(super) prefix: String,
    /// The function of each type declared so far, by the type's path.
    pub(super) declared: RefCell<Vec<(Vec<String>, String)>>,
    pub(super) functions: RefCell<Vec<Declaration>>,
}

/// The paths and arguments of `from` and `to`, where both are the same named type.
fn same_named<'ty>(
    from: &'ty SwiftType,
    to: &'ty SwiftType,
) -> Option<(&'ty [String], &'ty [SwiftType], &'ty [SwiftType])> {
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
    (from_path == to_path && from_arguments.len() == to_arguments.len()).then_some((
        from_path.as_slice(),
        from_arguments.as_slice(),
        to_arguments.as_slice(),
    ))
}

/// A call of `function` with `value`, of a type whose parameters are `from` on its side and `to`
/// on the other, handed for each what makes one of the other, by `recast` through `remade`.
fn called(
    function: &str,
    value: Expression,
    (from, to): (&[SwiftType], &[SwiftType]),
    leaf: Leaf<'_>,
    remade: &dyn Remade,
) -> Option<Expression> {
    let mut arguments = vec![value];
    for (from, to) in from.iter().zip(to) {
        arguments.push(Expression::Closure {
            params: vec![("part".to_owned(), from.clone())],
            throws: None,
            output: to.clone(),
            body: vec![Statement::Return(Some(recast_through(
                Expression::name("part"),
                from,
                to,
                leaf,
                remade,
            )?))],
        });
    }
    Some(Expression::name(function).call(arguments))
}

/// A leaf no value is cast at: what a type's function makes of its parameters it is handed
/// closures for.
fn no_leaf(_: &SwiftType, _: &SwiftType) -> bool {
    false
}

impl Remade for Adts<'_, '_> {
    fn remade(
        &self,
        value: Expression,
        from: &SwiftType,
        to: &SwiftType,
        leaf: Leaf<'_>,
    ) -> Option<Expression> {
        let (path, from_arguments, to_arguments) = same_named(from, to)?;
        let function = self.function(path)?;
        called(&function, value, (from_arguments, to_arguments), leaf, self)
    }
}

/// Where a type's function is written: its parameters, `From{n}` and `To{n}`, are made one of
/// the other by the closure `part{n}` it is handed, and any type of the crate's by its function.
struct Within<'adts, 'codegen, 'ir> {
    adts: &'adts Adts<'codegen, 'ir>,
    from: Vec<SwiftType>,
    to: Vec<SwiftType>,
}

impl Remade for Within<'_, '_, '_> {
    fn remade(
        &self,
        value: Expression,
        from: &SwiftType,
        to: &SwiftType,
        leaf: Leaf<'_>,
    ) -> Option<Expression> {
        if let Some(position) = self.from.iter().position(|known| known == from)
            && self.to.get(position) == Some(to)
        {
            return Some(Expression::name(&format!("part{position}")).call(vec![value]));
        }
        let (path, from_arguments, to_arguments) = same_named(from, to)?;
        let function = self.adts.function(path)?;
        called(&function, value, (from_arguments, to_arguments), leaf, self)
    }
}

impl Adts<'_, '_> {
    /// The function that makes the struct or enum of the crate's at `path` of the other side's,
    /// declared where it is not yet: none for a type that keeps a destructor.
    fn function(&self, path: &[String]) -> Option<String> {
        if let Some((_, name)) = self
            .declared
            .borrow()
            .iter()
            .find(|(known, _)| known.as_slice() == path)
        {
            return Some(name.clone());
        }
        let (adt, names) = self.codegen.adt_written(path)?;
        if self.codegen.kept_destructor_impl(adt).is_some() {
            return None;
        }
        let shape = adt.fields()?;
        let name = format!("{}_recast_{}", self.prefix, path.join("_"));
        // Declared before its body, which calls it where the type holds itself.
        self.declared
            .borrow_mut()
            .push((path.to_vec(), name.clone()));
        let from: Vec<SwiftType> = (0..names.len())
            .map(|position| SwiftType::named(&format!("From{position}"), &[]))
            .collect();
        let to: Vec<SwiftType> = (0..names.len())
            .map(|position| SwiftType::named(&format!("To{position}"), &[]))
            .collect();
        let within = Within {
            adts: self,
            from: from.clone(),
            to: to.clone(),
        };
        let to_type = SwiftType::Named {
            path: path.to_vec(),
            arguments: to.clone(),
        };
        let held = Expression::name("held");
        let mut arms = Vec::new();
        for variant in &shape.variants {
            let mut fields = Vec::new();
            for (index, field) in variant.fields.iter().enumerate() {
                let declared = self.codegen.swift_type(&field.ty, None)?;
                let member = match shape.kind {
                    AdtKind::Struct => field_name(field, index),
                    AdtKind::Enum => accessor(variant, index),
                };
                fields.push((
                    index,
                    recast_through(
                        held.clone().member(&member),
                        &substituted(&declared, &names, &from),
                        &substituted(&declared, &names, &to),
                        &no_leaf,
                        &within,
                    )?,
                ));
            }
            arms.push(built(shape.kind, variant, to_type.clone(), fields, None));
        }
        let body = arms_body(held, arms)?;
        let mut generics = Vec::new();
        let mut params = vec![Param {
            label: None,
            name: "held".to_owned(),
            ty: SwiftType::Named {
                path: path.to_vec(),
                arguments: from.clone(),
            },
            inout: false,
            escaping: false,
        }];
        for (position, (from, to)) in from.iter().zip(&to).enumerate() {
            generics.push(Generic {
                name: format!("From{position}"),
                conforms: None,
            });
            generics.push(Generic {
                name: format!("To{position}"),
                conforms: None,
            });
            params.push(Param {
                label: None,
                name: format!("part{position}"),
                ty: SwiftType::Function {
                    params: vec![from.clone()],
                    throws: None,
                    output: Box::new(to.clone()),
                },
                inout: false,
                escaping: true,
            });
        }
        self.functions
            .borrow_mut()
            .push(Declaration::Function(Function {
                name: name.clone(),
                is_static: false,
                generics,
                params,
                throws: None,
                output: to_type,
                requirements: Vec::new(),
                body: Some(body),
            }));
        Some(name)
    }
}

/// What returns the value of the arm of the variant `held` is, the last one where it is none of
/// the others.
fn arms_body(held: Expression, mut arms: Vec<Expression>) -> Option<Vec<Statement>> {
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
