//! The glue of a struct or an enum: its destructor, then each field in declaration order.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, Statement, TSType};
use rydshift_ir::adt::{Adt, AdtKind, Representation, Variant};
use rydshift_ir::call::ConstArgument;
use rydshift_ir::expression::Destructor;
use rydshift_ir::generics::{GenericParamId, GenericParamKind, TraitRef};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{Type, Tys};

use crate::calls::records::members::runtime_dictionary;
use crate::js::{Accessor, Param as JsParam};
use crate::runtime::RuntimeValue;
use crate::runtime::dynamic::{DestructorMember, DynField};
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
            // A struct that holds a trait object is the data of its pair with the vtable. Its
            // destructor, generic over what that field holds, takes a view of the struct, and the
            // records it keeps are the data's.
            let unsized_struct = match fields.kind {
                AdtKind::Struct => self
                    .unsized_field(&Type::Adt(
                        adt.symbol,
                        Tys::new(arguments.to_vec()),
                        Box::new(constants.to_vec()),
                    ))
                    .and(fields.variants.first()),
                AdtKind::Enum => None,
            };
            let holder = || match unsized_struct {
                Some(_) => self
                    .js
                    .member(self.js.ident(value), DynField::Data.as_str()),
                None => self.js.ident(value),
            };
            let mut values = vec![match unsized_struct {
                Some(variant) => self.unsized_view(adt, (arguments, constants), variant, &|| {
                    self.js.ident(value)
                }),
                None => self.js.ident(value),
            }];
            values.extend(
                self.destructor_constants(destructor, constants)
                    .iter()
                    .map(|constant| self.const_argument(constant, span)),
            );
            values.extend(self.destructor_arguments(adt, destructor, arguments, &holder));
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

    /// What a destructor is handed for its impl: the records `holder` keeps of the impl's
    /// bounds, then the glue of the arguments the dropped type gives its parameters.
    fn destructor_arguments(
        &self,
        adt: &Adt,
        destructor: SymbolId,
        arguments: &[Type],
        holder: &dyn Fn() -> JsExpression<'a>,
    ) -> Vec<JsExpression<'a>> {
        let kept = || {
            self.js.index(
                holder(),
                self.runtime_member(RuntimeValue::Destructor, DestructorMember::Records.as_str()),
            )
        };
        let mut handed: Vec<JsExpression<'a>> = (0..self.destructor_record_types(adt).len())
            .map(|index| self.js.index(kept(), self.js.number(index_number(index))))
            .collect();
        let layouts = || {
            self.js.index(
                holder(),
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
        handed.extend(self.destructor_glue(destructor, arguments));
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

    /// `fat`, the pair of a struct whose last field holds a trait object with its vtable, as the
    /// struct its destructor takes: each sized field read and written in the pair's data, and the
    /// last, which nothing assigns, the pair of what it holds with the vtable, or the view of
    /// such a struct in turn.
    pub(crate) fn unsized_view(
        &self,
        adt: &Adt,
        (arguments, constants): (&[Type], &[ConstArgument]),
        variant: &Variant,
        fat: &dyn Fn() -> JsExpression<'a>,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let data = || js.member(fat(), DynField::Data.as_str());
        let last = variant.fields.len().saturating_sub(1);
        let accessors = variant
            .fields
            .iter()
            .enumerate()
            .filter_map(|(field_index, field)| {
                let key = self
                    .naming
                    .fields
                    .get(&(adt.symbol, 0, field_index))?
                    .clone();
                let ty = adt.field_type(&field.ty, arguments, constants);
                if field_index != last {
                    let written = "written";
                    return Some(Accessor {
                        read: js.member(data(), &key),
                        write: Some((
                            JsParam {
                                name: written.to_string(),
                                ty: Some(self.compile_type(&ty)),
                                optional: false,
                            },
                            js.assign(js.target_member(data(), &key), js.ident(written)),
                        )),
                        key,
                    });
                }
                let pair = || {
                    js.object([
                        (DynField::Data.as_str().to_string(), js.member(data(), &key)),
                        (
                            DynField::Layout.as_str().to_string(),
                            js.member(fat(), DynField::Layout.as_str()),
                        ),
                        (
                            DynField::Vtable.as_str().to_string(),
                            js.member(fat(), DynField::Vtable.as_str()),
                        ),
                    ])
                };
                let nested = match &ty {
                    Type::Adt(symbol, held, held_constants) => self
                        .index
                        .adt(*symbol)
                        .and_then(|inner| Some((inner, inner.fields()?.variants.first()?)))
                        .map(|(inner, inner_variant)| {
                            (
                                inner,
                                (held.as_slice(), held_constants.as_slice()),
                                inner_variant,
                            )
                        }),
                    _ => None,
                };
                let read = match nested {
                    Some((inner, parts, inner_variant)) => {
                        self.unsized_view(inner, parts, inner_variant, &pair)
                    }
                    None => pair(),
                };
                Some(Accessor {
                    key,
                    read,
                    write: None,
                })
            })
            .collect();
        js.accessor_object(accessors)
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
        // A struct that holds a trait object is the data of its pair with the vtable, and that
        // trait object a pair of its own.
        let unsized_field = self.unsized_field(&Type::Adt(
            adt.symbol,
            Tys::new(arguments.to_vec()),
            Box::new(constants.to_vec()),
        ));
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
                let data = || js.member(js.ident(value), DynField::Data.as_str());
                let read = match &unsized_field {
                    None => js.member(js.ident(value), key),
                    Some(held) if *held == ty => js.object([
                        (DynField::Data.as_str().to_string(), js.member(data(), key)),
                        (
                            DynField::Layout.as_str().to_string(),
                            js.member(js.ident(value), DynField::Layout.as_str()),
                        ),
                        (
                            DynField::Vtable.as_str().to_string(),
                            js.member(js.ident(value), DynField::Vtable.as_str()),
                        ),
                    ]),
                    Some(_) => js.member(data(), key),
                };
                self.drop_call(&ty, read)
            })
            .collect()
    }
}
