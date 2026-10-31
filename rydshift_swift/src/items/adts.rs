//! Structs and enums: a struct is a Swift struct of its fields, an enum a Swift enum whose
//! cases hold each variant's fields. An enum has, beside its cases, which variant a value is
//! (`_variant`) and each field of each variant, to read and to write (`_Variant_field`), which
//! what is generated from the IR reaches its values through.

use rydshift_ir::adt::{Adt, AdtKind, Field, Variant};
use rydshift_ir::types::IntType;

use crate::SwiftCodegen;
use crate::drops::KEPT_DESTRUCTOR;
use crate::generics::type_params;
use crate::runtime::Runtime;
use crate::swift::{
    Argument, Case, Declaration, Expression, Literal, Param, Statement, Type as SwiftType,
};
use crate::types::{integer, parameter};

/// The Swift name of the field `index` of a variant: its Rust name, or its position.
pub(crate) fn field_name(field: &Field, index: usize) -> String {
    field.name.clone().unwrap_or_else(|| format!("_{index}"))
}

/// The property of an enum that says which variant a value is.
pub(crate) const VARIANT: &str = "_variant";

/// The property of an enum that gives a value's discriminant, as `discriminant_value` reads it.
pub(crate) const DISCRIMINANT: &str = "_discriminant";

/// The property of an enum that reads and writes the field `index` of `variant`.
pub(crate) fn accessor(variant: &Variant, index: usize) -> String {
    let field = variant
        .fields
        .get(index)
        .map_or_else(|| format!("_{index}"), |field| field_name(field, index));
    format!("_{}_{}", variant.name, field.trim_start_matches('_'))
}

/// `case .name(field: value, ...)`: a value of a variant, each field labelled as its case is.
fn case_value(variant: &Variant, values: Vec<Expression>) -> Expression {
    if variant.fields.is_empty() {
        return Expression::Implicit(variant.name.clone());
    }
    Expression::Call {
        callee: Box::new(Expression::Implicit(variant.name.clone())),
        arguments: variant
            .fields
            .iter()
            .zip(values)
            .map(|(field, value)| Argument {
                label: field.name.clone(),
                value,
            })
            .collect(),
    }
}

impl<'ir> SwiftCodegen<'ir> {
    /// A struct or an enum of the module.
    pub(crate) fn adt(&self, adt: &'ir Adt) -> Option<Declaration> {
        let span = self.symbol_span(adt.symbol);
        let Some(fields) = adt.fields() else {
            return self.unsupported(span, "a type whose values stay in an island");
        };
        // A value carries nothing of a const parameter: the type's functions are handed it.
        let generics: Vec<String> = type_params(&adt.generics)
            .map(|param| parameter(&param.id))
            .collect();
        let Some(name) = self.context.index.item_name(self.context.krate, adt.symbol) else {
            self.error_unplaced("rydshift: a type the symbol table does not name");
            return None;
        };
        let mut declaration = match fields.kind {
            AdtKind::Struct => {
                let Some(variant) = fields.variants.first() else {
                    self.error_at(span, "rydshift: a struct with no variant");
                    return None;
                };
                self.structure(adt, name, generics, variant, span)?
            }
            AdtKind::Enum => {
                self.enumeration(name, generics, fields.discriminant, &fields.variants, span)?
            }
        };
        // A type with drop glue has a `_drop` that runs it.
        if let Some(place) = span
            && let Some(dropped) = self.type_drop(adt, place)?
            && let Declaration::Struct { members, .. } | Declaration::Enum { members, .. } =
                &mut declaration
        {
            members.push(dropped);
        }
        Some(declaration)
    }

    /// A struct of the fields of `variant`, and the destructor a value keeps where its `Drop` impl
    /// is handed witnesses, which its initializer takes last.
    fn structure(
        &self,
        adt: &'ir Adt,
        name: String,
        generics: Vec<String>,
        variant: &'ir Variant,
        span: Option<rydshift_ir::symbol::SpanId>,
    ) -> Option<Declaration> {
        let mut members = Vec::new();
        let mut params = Vec::new();
        let mut body = Vec::new();
        for (index, field) in variant.fields.iter().enumerate() {
            let field_name = field_name(field, index);
            let ty = self.swift_type(&field.ty, span)?;
            members.push(Declaration::Stored {
                name: field_name.clone(),
                ty: ty.clone(),
            });
            params.push(Param {
                label: field.name.clone(),
                name: field_name.clone(),
                ty,
                inout: false,
            });
            body.push(Statement::Assign {
                target: Expression::SelfValue.member(&field_name),
                value: Expression::Name(field_name),
            });
        }
        if let Some(implementation) = self.kept_destructor_impl(adt)
            && let Some(place) = span
        {
            let ty = self.kept_destructor_type(adt, implementation, place)?;
            members.push(Declaration::Stored {
                name: KEPT_DESTRUCTOR.to_owned(),
                ty: ty.clone(),
            });
            params.push(Param {
                label: Some(KEPT_DESTRUCTOR.to_owned()),
                name: KEPT_DESTRUCTOR.to_owned(),
                ty,
                inout: false,
            });
            body.push(Statement::Assign {
                target: Expression::SelfValue.member(KEPT_DESTRUCTOR),
                value: Expression::name(KEPT_DESTRUCTOR),
            });
        }
        members.push(Declaration::Initializer { params, body });
        Some(Declaration::Struct {
            name,
            generics,
            members,
        })
    }

    fn enumeration(
        &self,
        name: String,
        generics: Vec<String>,
        discriminant: IntType,
        variants: &'ir [Variant],
        span: Option<rydshift_ir::symbol::SpanId>,
    ) -> Option<Declaration> {
        let mut cases = Vec::new();
        let mut members = Vec::new();
        let mut which = Vec::new();
        let mut discriminants = Vec::new();
        for (position, variant) in variants.iter().enumerate() {
            let mut fields = Vec::new();
            for (index, field) in variant.fields.iter().enumerate() {
                let ty = self.swift_type(&field.ty, span)?;
                fields.push((field.name.clone(), ty.clone()));
                members.push(self.field_accessor(variant, index, ty));
            }
            cases.push(Case {
                name: variant.name.clone(),
                fields,
            });
            which.push(Statement::IfCase {
                case: variant.name.clone(),
                bindings: Vec::new(),
                value: Expression::SelfValue,
                then: vec![Statement::Return(Some(Expression::index(position)))],
            });
            discriminants.push(Statement::IfCase {
                case: variant.name.clone(),
                bindings: Vec::new(),
                value: Expression::SelfValue,
                then: vec![Statement::Return(Some(Expression::Typed {
                    literal: Literal::Integer {
                        magnitude: variant.discriminant.magnitude,
                        negative: variant.discriminant.negative,
                    },
                    ty: integer(discriminant),
                }))],
            });
        }
        which.push(unmatched());
        discriminants.push(unmatched());
        members.insert(
            0,
            Declaration::Computed {
                name: DISCRIMINANT.to_owned(),
                ty: integer(discriminant),
                get: discriminants,
                set: None,
            },
        );
        members.insert(
            0,
            Declaration::Computed {
                name: VARIANT.to_owned(),
                ty: SwiftType::named("Swift", &["Int"]),
                get: which,
                set: None,
            },
        );
        Some(Declaration::Enum {
            name,
            generics,
            cases,
            members,
        })
    }

    /// The property that reads and writes the field `index` of `variant`, of a value Rust has
    /// seen is of the variant.
    fn field_accessor(&self, variant: &'ir Variant, index: usize, ty: SwiftType) -> Declaration {
        let count = variant.fields.len();
        let read: Vec<Option<String>> = (0..count)
            .map(|position| (position == index).then(|| "field".to_owned()))
            .collect();
        let kept: Vec<Option<String>> = (0..count)
            .map(|position| (position != index).then(|| format!("field{position}")))
            .collect();
        let values: Vec<Expression> = (0..count)
            .map(|position| {
                if position == index {
                    Expression::name("newValue")
                } else {
                    Expression::Name(format!("field{position}"))
                }
            })
            .collect();
        Declaration::Computed {
            name: accessor(variant, index),
            ty,
            get: vec![
                Statement::IfCase {
                    case: variant.name.clone(),
                    bindings: read,
                    value: Expression::SelfValue,
                    then: vec![Statement::Return(Some(Expression::name("field")))],
                },
                unmatched(),
            ],
            set: Some(vec![Statement::IfCase {
                case: variant.name.clone(),
                bindings: kept,
                value: Expression::SelfValue,
                then: vec![Statement::Assign {
                    target: Expression::SelfValue,
                    value: case_value(variant, values),
                }],
            }]),
        }
    }
}

/// Where a value would be of no variant, which Rust has checked never happens.
fn unmatched() -> Statement {
    Statement::Expression(Runtime::Panics.value().member("unmatched").call(Vec::new()))
}
