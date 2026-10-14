//! Algebraic data type declarations and their associated functions.

use oxc_ast::ast::{Expression, Statement, TSType};
use oxc_span::SPAN;

use super::super::TsCodegen;
use super::super::runtime::javascript::AdtField;
use crate::codegen::traits::Codegen;
use crate::ir::adt::{Adt, AdtKind};
use crate::ir::generics::GenericParamKind;
use crate::ir::item::Item;
use crate::ir::types::Type;

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    pub(in crate::codegen::typescript) fn checked_adt_literal(
        &self,
        literal: Expression<'a>,
        ty: &Type,
        widen: bool,
    ) -> Expression<'a> {
        let checked =
            Expression::new_ts_satisfies_expression(SPAN, literal, self.compile_type(ty), &self.js);
        if widen {
            Expression::new_ts_as_expression(SPAN, checked, self.compile_type(ty), &self.js)
        } else {
            checked
        }
    }

    pub fn adt_declarations(&self, adt: &'ir Adt) -> Vec<Statement<'a>> {
        let Some(name) = self.naming.symbols.get(&adt.symbol) else {
            return Vec::new();
        };
        let variants: Vec<TSType<'a>> = adt
            .variants
            .iter()
            .enumerate()
            .map(|(variant_index, variant)| {
                if adt.kind == AdtKind::Enum
                    && adt
                        .variants
                        .iter()
                        .all(|candidate| candidate.fields.is_empty())
                {
                    return self.js.ty_string_literal(&variant.name);
                }
                let mut fields = Vec::new();
                if adt.kind == AdtKind::Enum {
                    fields.push((
                        AdtField::Tag.as_str().to_string(),
                        self.js.ty_string_literal(&variant.name),
                        true,
                    ));
                }
                fields.extend(variant.fields.iter().enumerate().filter_map(
                    |(field_index, field)| {
                        self.naming
                            .fields
                            .get(&(adt.symbol, variant_index, field_index))
                            .map(|key| (key.clone(), self.compile_type(&field.ty), false))
                    },
                ));
                self.js.ty_object(fields)
            })
            .collect();
        let ty = match variants.len() {
            0 => self.js.ty_never(),
            1 => variants
                .into_iter()
                .next()
                .unwrap_or_else(|| self.js.ty_never()),
            _ => self.js.ty_union(variants),
        };
        let exported = self.naming.exports.contains(&adt.symbol);
        let _has_bounds = !adt.generics.bounds.is_empty();
        let type_params: Vec<String> = adt
            .generics
            .params
            .iter()
            .filter_map(|param| match param.kind {
                GenericParamKind::Type => Some(self.generic_parameter(&param.id)),
                GenericParamKind::Const(_) => None,
            })
            .collect();
        let mut statements = vec![
            self.js
                .type_alias(&name.binding, exported, &type_params, ty),
        ];
        // The methods of a type are members of one object beside it, whichever module each of
        // its impls is written in.
        let methods: Vec<(String, Expression<'a>)> = self
            .krate
            .modules
            .iter()
            .flat_map(|module| &module.items)
            .filter_map(|item| {
                let Item::Impl(implementation) = item else {
                    return None;
                };
                let Type::Adt(host, _) = implementation.self_ty.peel_references() else {
                    return None;
                };
                if implementation.trait_ref.is_some() || *host != adt.symbol {
                    return None;
                }
                Some(implementation.functions.iter().filter_map(|function| {
                    let member = self.naming.symbols.get(&function.symbol)?.member.clone()?;
                    self.generate_function_value(function, Some(&implementation.generics))
                        .map(|value| (member, value))
                }))
            })
            .flatten()
            .collect();
        if !methods.is_empty() {
            let value = self.js.object(methods);
            statements.push(if exported {
                self.js.export_const(&name.binding, None, value)
            } else {
                self.js.let_decl(&name.binding, None, Some(value), true)
            });
        }
        statements
    }
}
