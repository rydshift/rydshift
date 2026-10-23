//! Algebraic data type declarations and their associated functions.

use oxc_ast::ast::{Expression, Statement, TSType};
use oxc_span::SPAN;

use super::super::TsCodegen;
use super::super::runtime::dynamic::DestructorMember;
use super::super::runtime::javascript::{JavaScriptGlobal, ObjectMethod};
use super::super::runtime::{RuntimeType, RuntimeValue};
use crate::codegen::traits::Codegen;
use crate::ir::adt::{Adt, AdtKind, Fields, Representation};
use crate::ir::generics::{GenericParamKind, Generics};
use crate::ir::item::{Function, Item};
use crate::ir::types::Type;
use crate::translation::Fieldless;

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

    /// The fields of `adt`, whose values generated code builds or reads. A type whose
    /// values stay in an island has none: whatever reaches its representation is set aside
    /// with it, so reaching it here is a defect of the classifier, reported at the type.
    pub(in crate::codegen::typescript) fn built_fields(
        &self,
        adt: &'ir Adt,
    ) -> Option<&'ir Fields> {
        let fields = adt.fields();
        if fields.is_none()
            && let Some(symbol) = self.krate.symbols.get(adt.symbol)
        {
            let name = &symbol.name;
            self.error(
                symbol.span,
                format!("rydshift: translated code reaches the representation of `{name}`, whose values stay in an island: the classifier missed it"),
            );
        } else if fields.is_none() {
            self.error_unplaced("rydshift: an item the IR names has no symbol");
        }
        fields
    }

    /// The type of a value of the struct or enum `adt`: an object of its fields, of its
    /// variant's fields beside the variant's name for an enum, or only that name for an enum
    /// whose variants hold nothing. A value whose destructor is handed records keeps them.
    fn fields_type(&self, adt: &Adt, declared: &Fields) -> TSType<'a> {
        let symbol = adt.symbol;
        let keeps_records = !self.destructor_record_types(adt).is_empty();
        let variants: Vec<TSType<'a>> = declared
            .variants
            .iter()
            .enumerate()
            .map(|(variant_index, variant)| {
                if declared.is_fieldless_enum() {
                    return self.js.ty_string_literal(&variant.name);
                }
                let mut fields = Vec::new();
                if declared.kind == AdtKind::Enum {
                    fields.push((
                        self.naming.tag(symbol).to_string(),
                        self.js.ty_string_literal(&variant.name),
                        true,
                    ));
                }
                fields.extend(variant.fields.iter().enumerate().filter_map(
                    |(field_index, field)| {
                        self.naming
                            .fields
                            .get(&(symbol, variant_index, field_index))
                            .map(|key| (key.clone(), self.compile_type(&field.ty), false))
                    },
                ));
                if !keeps_records {
                    return self.js.ty_object(fields);
                }
                let mut members: Vec<_> = fields
                    .into_iter()
                    .map(|(key, ty, readonly)| self.js.property_signature(&key, ty, readonly))
                    .collect();
                members.push(self.js.computed_property_signature(
                    self.runtime_member(
                        RuntimeValue::Destructor,
                        DestructorMember::Records.as_str(),
                    ),
                    self.js.ty_tuple(self.destructor_record_types(adt)),
                ));
                self.js.ty_literal(members)
            })
            .collect();
        match variants.len() {
            0 => self.js.ty_never(),
            1 => variants
                .into_iter()
                .next()
                .unwrap_or_else(|| self.js.ty_never()),
            _ => self.js.ty_union(variants),
        }
    }

    pub fn adt_declarations(&self, adt: &'ir Adt) -> Vec<Statement<'a>> {
        let Some(name) = self.naming.symbols.get(&adt.symbol) else {
            return Vec::new();
        };
        let ty = match &adt.representation {
            Representation::Fields(fields) => self.fields_type(adt, fields),
            // A value that stays in an island is the handle generated code holds it by.
            Representation::Opaque(_) => self.runtime_type(RuntimeType::Handle),
        };
        let exported = self.naming.exports.contains(&adt.symbol);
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
                // A dependency's inherent impl is generated as far as it is reached.
                let reached = implementation
                    .functions
                    .iter()
                    .filter(|function| self.items().includes(function.symbol));
                Some(reached.flat_map(|function| {
                    self.method_members(function, &implementation.generics, &name.binding)
                }))
            })
            .flatten()
            .collect();
        // An enum whose variants hold nothing, written as an object, has its values among the
        // members of the type's object, frozen.
        let values: Vec<(String, Expression<'a>)> = match &adt.representation {
            Representation::Fields(fields)
                if fields.is_fieldless_enum()
                    && self.krate.decisions.at(Some(adt.symbol)).fieldless == Fieldless::Object =>
            {
                fields
                    .variants
                    .iter()
                    .map(|variant| {
                        let value = Expression::new_ts_satisfies_expression(
                            SPAN,
                            self.js.string(&variant.name),
                            self.js.ty_string_literal(&variant.name),
                            &self.js,
                        );
                        (variant.name.clone(), value)
                    })
                    .collect()
            }
            Representation::Fields(_) | Representation::Opaque(_) => Vec::new(),
        };
        let frozen = !values.is_empty();
        let members: Vec<(String, Expression<'a>)> = values.into_iter().chain(methods).collect();
        if !members.is_empty() {
            let object = self.js.object(members);
            let value = if frozen {
                self.js.call(
                    self.js.member(
                        self.js.ident(JavaScriptGlobal::Object.as_str()),
                        ObjectMethod::Freeze.as_str(),
                    ),
                    [object],
                )
            } else {
                object
            };
            statements.push(if exported {
                self.js.export_const(&name.binding, None, value)
            } else {
                self.js.let_decl(&name.binding, None, Some(value), true)
            });
        }
        statements
    }
}

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    /// The members of a type's object a method is: the method, and for one that gives a
    /// future, the member a JavaScript caller gets a promise from.
    fn method_members(
        &self,
        function: &'ir Function,
        generics: &Generics,
        object: &str,
    ) -> Vec<(String, Expression<'a>)> {
        let Some(member) = self
            .naming
            .symbols
            .get(&function.symbol)
            .and_then(|name| name.member.clone())
        else {
            return Vec::new();
        };
        let generated = self.function(function, Some(generics));
        let promised = self
            .naming
            .promised
            .get(&function.symbol)
            .and_then(|public| {
                let callee = self.js.member(self.js.ident(object), &member);
                let wrapper = self.promised_function(function, &generated, callee)?;
                Some((public.clone(), self.js.function_expr(wrapper)))
            });
        let mut members = vec![(member, self.js.function_expr(generated))];
        members.extend(promised);
        members
    }
}
