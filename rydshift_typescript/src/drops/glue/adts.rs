//! The glue of a struct or an enum: its destructor, then each field in declaration order.

use crate::runtime::dynamic::UnsizedMethod;
use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, Statement, TSType};
use rydshift_ir::adt::{Adt, AdtKind, Representation, Variant};
use rydshift_ir::call::ConstArgument;
use rydshift_ir::call::TraitId;
use rydshift_ir::expression::Destructor;
use rydshift_ir::generics::{GenericParamId, GenericParamKind, TraitRef};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use crate::calls::records::members::runtime_dictionary;
use crate::runtime::RuntimeValue;
use crate::runtime::dynamic::DestructorMember;
use crate::runtime::island::IslandMember;
use crate::runtime::javascript::AdtField;
use crate::{TsCodegen, index_number};

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn adt_drops(
        &self,
        symbol: SymbolId,
        (arguments, constants): (&[Type], &[ConstArgument]),
        value: &str,
    ) -> Vec<Statement<'a>> {
        let Some(adt) = self.index.adt(symbol) else {
            return Vec::new();
        };
        let fields = match &adt.representation {
            Representation::Fields(fields) => fields,
            // The island runs the destructor and drops the fields, inside itself.
            // A value of a `Copy` type is let go of when nothing reaches it.
            Representation::Opaque(opaque) => {
                return opaque
                    .drop
                    .iter()
                    .filter(|_| opaque.copy.is_none())
                    .map(|export| {
                        let release = self
                            .runtime_member(RuntimeValue::Island, IslandMember::Release.as_str());
                        self.js.expr_stmt(self.js.call(
                            release,
                            [
                                self.island_of(symbol),
                                self.js.string(export),
                                self.js.ident(value),
                            ],
                        ))
                    })
                    .collect();
            }
        };
        let mut body = Vec::new();
        if let Some(destructor) = adt.destructor
            && let Some(span) = self.symbol_span(destructor)
        {
            // A struct that holds a trait object is destroyed as the one it was made of.
            let unsizes = fields.kind == AdtKind::Struct && may_unsize(adt);
            let held = if unsizes {
                let source = self.js.call(
                    self.runtime_member(RuntimeValue::Unsized, UnsizedMethod::Source.as_str()),
                    [self.js.ident(value)],
                );
                self.spill_inferred("source", source)
            } else {
                value.to_owned()
            };
            let mut values = vec![self.js.ident(&held)];
            values.extend(
                self.destructor_constants(destructor, constants)
                    .iter()
                    .map(|constant| self.const_argument(constant, span)),
            );
            values.extend(self.destructor_arguments(adt, destructor, &held));
            let glue = self.destructor_glue(destructor, arguments);
            values.extend(glue.into_iter().map(|glue| {
                if !unsizes {
                    return glue;
                }
                self.js.call(
                    self.runtime_member(RuntimeValue::Unsized, UnsizedMethod::Glue.as_str()),
                    [self.js.ident(value), glue],
                )
            }));
            let call = self.js.call(self.symbol(destructor, span), values);
            body.push(self.js.expr_stmt(call));
        }
        match fields.kind {
            AdtKind::Struct => {
                if let Some(variant) = fields.variants.first() {
                    body.extend(self.variant_field_drops(
                        adt,
                        (arguments, constants),
                        variant,
                        0,
                        value,
                    ));
                }
                // The fields drop after the destructor however it ends, and each whatever the
                // ones before it did.
                body = self.continuing(body);
            }
            AdtKind::Enum => {
                for (variant_index, variant) in fields.variants.iter().enumerate() {
                    let fields = self.continuing(self.variant_field_drops(
                        adt,
                        (arguments, constants),
                        variant,
                        variant_index,
                        value,
                    ));
                    if !fields.is_empty() {
                        let tag = self.js.member(self.js.ident(value), AdtField::Tag.as_str());
                        let test = self.js.binary(
                            tag,
                            BinaryOperator::StrictEquality,
                            self.js.string(&variant.name),
                        );
                        body.push(self.js.if_stmt(test, fields, None));
                    }
                }
                body = self.continuing(body);
            }
        }
        body
    }

    /// The records of the bounds of `destructor`'s impl a value keeps, as the property of a
    /// literal that builds it: one per bound the destructor is handed a dictionary for, made
    /// from `proofs`, those of its impl's bounds at the value's type. None where it is handed
    /// none.
    pub(crate) fn destructor_kept(
        &self,
        destructor: &Option<Destructor>,
        span: SpanId,
    ) -> Vec<(JsExpression<'a>, JsExpression<'a>)> {
        let Some(destructor) = destructor else {
            return Vec::new();
        };
        let records: Vec<_> = destructor
            .proofs
            .iter()
            .filter(|proof| runtime_dictionary(proof.trait_ref.trait_id))
            .filter_map(|proof| self.trait_record(proof, span))
            .collect();
        let mut kept = Vec::new();
        if !records.is_empty() {
            kept.push((
                self.runtime_member(RuntimeValue::Destructor, DestructorMember::Records.as_str()),
                self.js.array(records),
            ));
        }
        let layouts = self.site_layouts(Some(destructor.layouts), span);
        if !layouts.is_empty() {
            kept.push((
                self.runtime_member(RuntimeValue::Destructor, DestructorMember::Layouts.as_str()),
                self.js.array(layouts),
            ));
        }
        kept
    }

    /// The types of the records a value of `adt` keeps for its destructor, in terms of the
    /// type's own parameters: the dictionaries the destructor is handed, in order.
    pub(crate) fn destructor_record_types(&self, adt: &Adt) -> Vec<TSType<'a>> {
        let Some(implementation) = adt
            .destructor
            .and_then(|destructor| self.index.implementation_of(destructor))
        else {
            return Vec::new();
        };
        let Type::Adt(_, declared, _) = &implementation.self_ty else {
            return Vec::new();
        };
        let own: Vec<Type> = adt
            .generics
            .params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .map(|param| Type::Parameter(param.id.clone()))
            .collect();
        // The impl names the type's parameters by its own.
        let of_type = |parameter: &GenericParamId| {
            declared
                .iter()
                .position(|ty| *ty == Type::Parameter(parameter.clone()))
                .and_then(|position| own.get(position))
                .cloned()
        };
        implementation
            .generics
            .bounds
            .iter()
            .enumerate()
            .filter_map(|(index, bound)| {
                let bound = TraitRef {
                    trait_id: bound.trait_id,
                    self_ty: bound.self_ty.with_parameters(&of_type),
                    arguments: bound
                        .arguments
                        .iter()
                        .map(|argument| {
                            argument.map_type(|argument| argument.with_parameters(&of_type))
                        })
                        .collect(),
                };
                self.bound_dictionary(index, &bound)?.ty
            })
            .collect()
    }

    /// What a destructor is handed for its impl: the records `value` keeps of the impl's bounds,
    /// and the layouts.
    fn destructor_arguments(
        &self,
        adt: &Adt,
        destructor: SymbolId,
        value: &str,
    ) -> Vec<JsExpression<'a>> {
        let kept = || {
            self.js.index(
                self.js.ident(value),
                self.runtime_member(RuntimeValue::Destructor, DestructorMember::Records.as_str()),
            )
        };
        let mut handed: Vec<JsExpression<'a>> = (0..self.destructor_record_types(adt).len())
            .map(|index| self.js.index(kept(), self.js.number(index_number(index))))
            .collect();
        let layouts = || {
            self.js.index(
                self.js.ident(value),
                self.runtime_member(RuntimeValue::Destructor, DestructorMember::Layouts.as_str()),
            )
        };
        handed.extend(
            self.needed_layouts(destructor)
                .iter()
                .enumerate()
                .map(|(index, _)| {
                    self.js
                        .index(layouts(), self.js.number(index_number(index)))
                }),
        );
        handed
    }

    /// The constants a destructor is handed for the const parameters of its impl, which may list
    /// them in another order than the type does.
    fn destructor_constants(
        &self,
        destructor: SymbolId,
        constants: &[ConstArgument],
    ) -> Vec<ConstArgument> {
        let Some(implementation) = self.index.implementation_of(destructor) else {
            return Vec::new();
        };
        let Type::Adt(_, _, declared) = &implementation.self_ty else {
            return Vec::new();
        };
        implementation
            .generics
            .params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Const(_)))
            .filter_map(|param| {
                declared
                    .iter()
                    .position(|constant| *constant == ConstArgument::Parameter(param.id.clone()))
                    .and_then(|position| constants.get(position))
                    .cloned()
            })
            .collect()
    }

    /// What a destructor is handed for the type parameters of its impl: the glue of the
    /// arguments the dropped type gives them.
    fn destructor_glue(&self, destructor: SymbolId, arguments: &[Type]) -> Vec<JsExpression<'a>> {
        let (Some(implementation), Some(declaration)) = (
            self.index.implementation_of(destructor),
            self.index.function(destructor),
        ) else {
            return Vec::new();
        };
        let Type::Adt(_, declared, _) = &implementation.self_ty else {
            return Vec::new();
        };
        // The impl may list its parameters in another order than the type does.
        let selected: Vec<Type> = implementation
            .generics
            .params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .map(|param| {
                declared
                    .iter()
                    .position(|ty| *ty == Type::Parameter(param.id.clone()))
                    .and_then(|position| arguments.get(position))
                    .cloned()
                    .unwrap_or(Type::Never)
            })
            .collect();
        self.glue_arguments(
            Some(&implementation.generics),
            &declaration.function.generics,
            &selected,
        )
    }

    fn variant_field_drops(
        &self,
        adt: &Adt,
        (arguments, constants): (&[Type], &[ConstArgument]),
        variant: &Variant,
        variant_index: usize,
        value: &str,
    ) -> Vec<Statement<'a>> {
        let js = &self.js;
        variant
            .fields
            .iter()
            .enumerate()
            .filter_map(|(field_index, field)| {
                let ty = adt.field_type(&field.ty, arguments, constants);
                let key = self
                    .naming
                    .fields
                    .get(&(adt.symbol, variant_index, field_index))?;
                self.drop_call(&ty, js.member(js.ident(value), key))
            })
            .collect()
    }
}

/// Whether the last field of `adt`, a struct, may hold a trait object: its type names a parameter
/// that may be unsized.
fn may_unsize(adt: &Adt) -> bool {
    adt.fields()
        .and_then(|fields| fields.variants.first()?.fields.last())
        .is_some_and(|last| {
            let mut named = Vec::new();
            last.ty.collect_parameters(&mut named);
            named.into_iter().any(|param| {
                let parameter = Type::Parameter(param);
                let sized = adt.generics.bounds.iter().any(|bound| {
                    bound.trait_id == TraitId::Std(StdTrait::Sized) && bound.self_ty == parameter
                });
                !sized
            })
        })
}
