//! Values of structs and enums, of the crate's and of the standard library's (`standard.rs`):
//! building them, reading their fields, and the patterns that take them apart.

mod fields;
mod path_patterns;
pub(super) mod process_output;
pub(crate) mod standard;
mod standard_names;
mod standard_patterns;

use std::borrow::Cow;

use rydshift_ir::adt::{AdtKind, Variant};
use rydshift_ir::call::ConstArgument;
use rydshift_ir::expression::{Destructor, Expression, ExpressionKind};
use rydshift_ir::pattern::Pattern;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::Lowering;
use super::patterns::Matched;
use crate::generics::crossed::lent_places::names_generic_place;
use crate::items::{VARIANT, accessor, field_name};
use crate::runtime::thrown::panics;
use crate::swift::{Argument, Expression as SwiftExpression, Statement, Type as SwiftType};

/// The value of `declared`, a variant of a type of `kind` written `swift_type`, made of `fields`,
/// each its index among the variant's and its value, in their declared order, then what it
/// `kept` for its destructor.
pub(crate) fn built(
    kind: AdtKind,
    declared: &Variant,
    swift_type: SwiftType,
    fields: Vec<(usize, SwiftExpression)>,
    kept: Option<Argument>,
) -> SwiftExpression {
    let arguments: Vec<Argument> = fields
        .into_iter()
        .map(|(index, value)| Argument {
            label: declared
                .fields
                .get(index)
                .and_then(|field| field.name.clone()),
            value,
        })
        .chain(kept)
        .collect();
    let callee = match kind {
        AdtKind::Struct => SwiftExpression::TypeName(swift_type),
        AdtKind::Enum if arguments.is_empty() => {
            return SwiftExpression::TypeName(swift_type).member(&declared.name);
        }
        AdtKind::Enum => SwiftExpression::TypeName(swift_type).member(&declared.name),
    };
    SwiftExpression::Call {
        callee: Box::new(callee),
        arguments,
    }
}

/// A variant of a struct or an enum of the crate's: the type, and which of its variants.
#[derive(Clone, Copy)]
pub(crate) struct VariantOf {
    pub(crate) symbol: SymbolId,
    pub(crate) variant: usize,
}

impl<'ir> Lowering<'ir, '_> {
    /// The Swift member of the field `field` of `variant` of the type `symbol`: a struct's
    /// property, or the accessor of an enum's variant.
    pub(crate) fn field_member(
        &self,
        symbol: SymbolId,
        variant: usize,
        field: usize,
        span: SpanId,
    ) -> Option<String> {
        let found = self.module.context.index.adt(symbol).and_then(|adt| {
            let fields = adt.fields()?;
            let declared = fields.variants.get(variant)?;
            let member = match fields.kind {
                AdtKind::Struct => field_name(declared.fields.get(field)?, field),
                AdtKind::Enum => accessor(declared, field),
            };
            Some(member)
        });
        if found.is_none() {
            self.module.error(
                span,
                "rydshift: a field of a type the crate does not declare",
            );
        }
        found
    }

    /// `made`, a value of a variant of a type of the crate, its fields evaluated in Rust's order;
    /// with a base, the rest of it taken from that value.
    pub(crate) fn construct(
        &mut self,
        made: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let span = made.span;
        let ExpressionKind::Adt {
            symbol,
            variant,
            destructor,
            fields,
            base,
            proofs,
            ..
        } = &made.kind
        else {
            self.module.error(
                span,
                "rydshift: a construction of what is no type of the crate",
            );
            return None;
        };
        let (symbol, variant, base) = (*symbol, *variant, base.as_deref());
        let (kind, declared) = self.declared_variant(VariantOf { symbol, variant }, span)?;
        let kept = self.module.kept_destructor(&made.ty, destructor, span)?;
        let swift_type = self.ty(&made.ty, span)?;
        self.keep_held(fields.iter().map(|(_, value)| value));
        let mut values = self.operands(fields.iter().map(|(_, value)| value), out)?;
        // A type generic over a callable holds each field of one in the form its declaration
        // erases it to, as a call of a function generic over one hands it.
        if let (Some(adt), Type::Adt(_, type_arguments, _)) =
            (self.module.context.index.adt(symbol), &made.ty)
        {
            let declared_fields = fields
                .iter()
                .map(|(index, _)| {
                    declared
                        .fields
                        .get(*index)
                        .map(|field| Cow::Borrowed(&field.ty))
                })
                .collect::<Option<Vec<_>>>()?;
            let argument_types: Vec<&Type> = fields.iter().map(|(_, value)| &value.ty).collect();
            self.fields_handed(
                &mut values,
                &argument_types,
                (declared_fields, &adt.generics, proofs),
                type_arguments,
                span,
                out,
            )?;
        }
        // Swift builds a value from its fields in their declared order, and Rust evaluates them
        // in the order they are written: each is held first, where those differ.
        let in_order = fields.windows(2).all(|pair| match pair {
            [first, second] => first.0 < second.0,
            _ => true,
        });
        if !in_order || base.is_some() {
            for value in &mut values {
                if !self.settled(value) {
                    *value = self.spill(value.clone(), out);
                }
            }
        }
        if let Some(base) = base {
            let base = self.value(base, out)?;
            let name = self.fresh("updated");
            out.push(Statement::Var {
                name: name.clone(),
                ty: Some(swift_type),
                value: Some(base),
            });
            for ((index, _), value) in fields.iter().zip(values) {
                let field = declared.fields.get(*index)?;
                out.push(Statement::Assign {
                    target: SwiftExpression::name(&name).member(&field_name(field, *index)),
                    value,
                });
            }
            return Some(SwiftExpression::Name(name));
        }
        let mut ordered: Vec<(usize, SwiftExpression)> =
            fields.iter().map(|(index, _)| *index).zip(values).collect();
        ordered.sort_by_key(|(index, _)| *index);
        Some(built(kind, declared, swift_type, ordered, kept))
    }

    /// The constructor of the variant `variant` of the type `symbol` as a value of `ty`, a
    /// function of its fields in their declared order: a closure that builds the variant.
    pub(crate) fn constructor_value(
        &mut self,
        variant: VariantOf,
        destructor: &Option<Destructor>,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Type::Function { params, output, .. } = ty else {
            self.module.error(
                span,
                "rydshift: a constructor as a value of no function's type",
            );
            return None;
        };
        let (kind, declared) = self.declared_variant(variant, span)?;
        let mut taken = Vec::new();
        let mut fields = Vec::new();
        for (index, param) in params.iter().enumerate() {
            let name = self.fresh(&format!("field{index}"));
            taken.push((name.clone(), self.ty(param, span)?));
            fields.push(SwiftExpression::Name(name));
        }
        let mut body = Vec::new();
        let declared_fields = declared.fields.iter().map(|field| &field.ty);
        if let (Some(adt), Type::Adt(_, type_arguments, _)) =
            (self.module.context.index.adt(variant.symbol), &**output)
            && declared_fields.clone().any(names_generic_place)
        {
            self.fields_handed(
                &mut fields,
                &params.iter().collect::<Vec<_>>(),
                (
                    declared_fields.map(Cow::Borrowed).collect(),
                    &adt.generics,
                    &[],
                ),
                type_arguments,
                span,
                &mut body,
            )?;
        }
        let kept = self.module.kept_destructor(output, destructor, span)?;
        let output = self.ty(output, span)?;
        body.push(Statement::Return(Some(built(
            kind,
            declared,
            output.clone(),
            fields.into_iter().enumerate().collect(),
            kept,
        ))));
        Some(SwiftExpression::Closure {
            params: taken,
            throws: Some(panics()),
            body,
            output,
        })
    }

    /// The kind of the type `symbol` and its variant `variant`, as the crate declares them.
    pub(super) fn declared_variant(
        &self,
        VariantOf { symbol, variant }: VariantOf,
        span: SpanId,
    ) -> Option<(AdtKind, &'ir Variant)> {
        let declared = self
            .module
            .context
            .index
            .adt(symbol)
            .and_then(|adt| adt.fields())
            .and_then(|adt_fields| Some((adt_fields.kind, adt_fields.variants.get(variant)?)));
        if declared.is_none() {
            self.module.error(
                span,
                "rydshift: a value of a type the crate does not declare",
            );
        }
        declared
    }

    /// What a pattern of a struct or an enum of the crate's asks of `place`, a value of `ty`.
    pub(crate) fn adt_pattern(
        &mut self,
        VariantOf { symbol, variant }: VariantOf,
        fields: &'ir [(usize, Pattern)],
        ty: &Type,
        place: SwiftExpression,
        span: SpanId,
        matched: &mut Matched,
    ) -> Option<()> {
        let Some(adt) = self.module.context.index.adt(symbol) else {
            self.module.error(
                span,
                "rydshift: a pattern of a type the crate does not declare",
            );
            return None;
        };
        let Some((kind, declared, variants)) = adt.fields().and_then(|adt_fields| {
            Some((
                adt_fields.kind,
                adt_fields.variants.get(variant)?,
                adt_fields.variants.len(),
            ))
        }) else {
            // The classifier sets every function that reaches such a value aside in the island.
            self.module.error(
                span,
                "rydshift: translated code matches a pattern of a type whose values stay in an island: the classifier missed it",
            );
            return None;
        };
        let (arguments, constants): (&[Type], &[ConstArgument]) =
            if let Type::Adt(_, arguments, constants) = ty.peel_references() {
                (arguments, constants)
            } else {
                (&[], &[])
            };
        // An enum of one variant is always it.
        if kind == AdtKind::Enum && variants > 1 {
            matched.condition(SwiftExpression::Binary {
                operator: "==",
                lhs: Box::new(place.clone().member(VARIANT)),
                rhs: Box::new(SwiftExpression::index(variant)),
            });
        }
        for (index, pattern) in fields {
            let Some(field) = declared.fields.get(*index) else {
                self.module.error(
                    span,
                    "rydshift: a pattern of a field its type does not declare",
                );
                return None;
            };
            let member = match kind {
                AdtKind::Struct => field_name(field, *index),
                AdtKind::Enum => accessor(declared, *index),
            };
            let field_type = adt.field_type(&field.ty, arguments, constants);
            let held = self.matched_field(
                place.clone().member(&member),
                VariantOf { symbol, variant },
                (*index, &field.ty, pattern),
                ty,
                span,
            )?;
            self.pattern(pattern, held, &field_type, span, matched)?;
        }
        Some(())
    }
}
