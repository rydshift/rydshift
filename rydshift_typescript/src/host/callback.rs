//! A Rust closure handed to the platform as a function: the platform calls it with values of
//! its own, which become the closure's arguments, and takes back what the closure gives.

use oxc_ast::ast::{Expression as JsExpression, TSType};
use rydshift_ir::host::CallbackKind;
use rydshift_ir::host::web::Conversion;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::BrowserFunction;
use super::conversions::{element_type, record_value_type, tuple_parts, type_argument};

impl<'a> TsCodegen<'_, 'a> {
    /// The parameters and result of the function inside a boxed callback type.
    fn callback_parts<'b>(&self, ty: &'b Type) -> Option<(&'b [Type], &'b Type)> {
        let function = match ty.peel_references() {
            Type::Std(StdType::Box, parts) => parts.first()?,
            other => other,
        };
        match function {
            Type::Function { params, output, .. } => Some((params, output)),
            _ => None,
        }
    }

    /// `Browser.callback(closure, adapt, kind)`: `adapt` makes of the closure the function the
    /// platform calls, which converts each argument the platform hands it and what it gives back.
    pub(super) fn callback_to_platform(
        &self,
        value: JsExpression<'a>,
        kind: CallbackKind,
        arguments: &[Conversion],
        output: &Conversion,
        ty: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        // A closure is boxed to be handed over; the box is the closure itself.
        let Some((params, returned)) = self.callback_parts(ty) else {
            return self.rejected(span, "rydshift: a callback that is not a function");
        };
        let closure = self.temp("closure");
        let parameters: Vec<String> = arguments.iter().map(|_| self.temp("argument")).collect();
        let called =
            js.call(
                js.ident(&closure),
                parameters.iter().zip(arguments).zip(params).map(
                    |((parameter, conversion), param)| {
                        self.received(js.ident(parameter), conversion, param, span)
                    },
                ),
            );
        let wrapper = js.arrow_expr(
            parameters
                .iter()
                .zip(arguments)
                .zip(params)
                .map(|((name, conversion), param)| JsParam {
                    name: name.clone(),
                    ty: Some(self.handed_type(conversion, param, span)),
                    optional: false,
                })
                .collect(),
            self.to_platform(called, output, returned, span),
        );
        let adapt = js.arrow_expr(
            vec![JsParam {
                name: closure.clone(),
                ty: Some(self.compile_type(ty)),
                optional: false,
            }],
            wrapper,
        );
        js.call(
            self.browser(BrowserFunction::Callback),
            [value, adapt, js.string(kind.as_str())],
        )
    }

    /// A function the platform gives as a Rust closure, adapting calls in the other direction.
    pub(super) fn callback_from_platform(
        &self,
        value: JsExpression<'a>,
        arguments: &[Conversion],
        output: &Conversion,
        ty: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some((params, returned)) = self.callback_parts(ty) else {
            return self.rejected(span, "rydshift: a callback that is not a function");
        };
        let js = &self.js;
        let parameters: Vec<String> = arguments.iter().map(|_| self.temp("argument")).collect();
        self.applied(BrowserFunction::Mapped, value, "function", |function| {
            let called = js.call(
                js.ident(function),
                parameters.iter().zip(arguments).zip(params).map(
                    |((parameter, conversion), param)| {
                        self.to_platform(js.ident(parameter), conversion, param, span)
                    },
                ),
            );
            js.arrow_expr(
                parameters
                    .iter()
                    .zip(params)
                    .map(|(name, param)| JsParam {
                        name: name.clone(),
                        ty: Some(self.compile_type(param)),
                        optional: false,
                    })
                    .collect(),
                self.received(called, output, returned, span),
            )
        })
    }

    /// The type of what the platform hands a callback for an argument of the Rust type `ty`:
    /// what `from_platform` takes to convert it.
    pub(super) fn handed_type(
        &self,
        conversion: &Conversion,
        ty: &Type,
        span: SpanId,
    ) -> TSType<'a> {
        let js = &self.js;
        let ty = ty.peel_references();
        match conversion {
            // A string the program holds as an object is the platform's text.
            Conversion::Same if self.is_string_object(ty) => js.ty_string(),
            Conversion::Same => self.compile_type(ty),
            Conversion::Char => js.ty_string(),
            Conversion::Unit => js.ty_undefined(),
            Conversion::Wide { .. } => js.ty_number(),
            Conversion::Bigint { .. } => js.ty_bigint(),
            Conversion::Tuple(parts) => js.ty_tuple(
                parts
                    .iter()
                    .zip(tuple_parts(ty))
                    .map(|(part, held)| self.handed_type(part, &held, span))
                    .collect(),
            ),
            Conversion::Optional(inner) => js.ty_union(vec![
                self.handed_type(inner, &type_argument(ty), span),
                js.ty_null(),
            ]),
            // A sequence the platform hands is an array.
            Conversion::Sequence(inner) => js.ty_ref(
                "ReadonlyArray",
                vec![self.handed_type(inner, &element_type(ty), span)],
            ),
            Conversion::Bytes => js.ty_union(vec![
                js.ty_ref("ArrayBuffer", Vec::new()),
                js.ty_ref("ArrayBufferView", Vec::new()),
            ]),
            Conversion::Record(inner) => js.ty_ref(
                "Record",
                vec![
                    js.ty_string(),
                    self.handed_type(inner, &record_value_type(ty), span),
                ],
            ),
            Conversion::Enumeration { .. } => js.ty_string(),
            // One of what each variant is handed, told apart by its tests.
            Conversion::Union { adt, variants } => {
                let Some(definitions) = self.variants(*adt) else {
                    self.error(span, "rydshift: a union without its variants");
                    return js.ty_never();
                };
                js.ty_union(
                    variants
                        .iter()
                        .zip(definitions)
                        .map(|(variant, definition)| {
                            let held = definition
                                .fields
                                .first()
                                .map_or(Type::Unit, |field| field.ty.clone());
                            self.handed_type(&variant.conversion, &held, span)
                        })
                        .collect(),
                )
            }
            Conversion::Detected { adt, value, .. } => {
                self.handed_type(value, &self.detected_type(*adt, ty), span)
            }
            Conversion::Token(_) => js.ty_unknown(),
            Conversion::Dictionary { adt, members } => {
                let signatures = members
                    .iter()
                    .filter_map(|member| {
                        if matches!(member.conversion, Conversion::Token(_)) {
                            return None;
                        }
                        let field_ty = self.field_type(*adt, member.field);
                        let member_ty = if member.optional {
                            type_argument(&field_ty)
                        } else {
                            field_ty
                        };
                        let handed = self.handed_type(&member.conversion, &member_ty, span);
                        if member.optional {
                            Some(js.optional_property_signature(&member.name, handed))
                        } else {
                            Some(js.property_signature(&member.name, handed, true))
                        }
                    })
                    .collect();
                js.ty_literal(signatures)
            }
            Conversion::Recursive { adt, value } => {
                self.recursive_handed_type(*adt, value, ty, span)
            }
            Conversion::Recurse(adt) => self.recursive_types.borrow().get(adt).map_or_else(
                || {
                    self.error(span, "rydshift: a recursive web type without its root");
                    js.ty_never()
                },
                |name| js.ty_ref(name, Vec::new()),
            ),
            Conversion::Callback {
                arguments, output, ..
            } => {
                let Some((params, returned)) = self.callback_parts(ty) else {
                    self.error(span, "rydshift: a callback that is not a function");
                    return js.ty_never();
                };
                let parameters = arguments
                    .iter()
                    .zip(params)
                    .enumerate()
                    .map(|(index, (conversion, param))| JsParam {
                        name: format!("arg{index}"),
                        ty: Some(self.handed_type(conversion, param, span)),
                        optional: false,
                    })
                    .collect();
                js.ty_function(parameters, self.handed_type(output, returned, span))
            }
            Conversion::Arguments { .. }
            | Conversion::Attempt { .. }
            | Conversion::Promise { .. }
            | Conversion::Present { .. }
            | Conversion::Future
            | Conversion::Entry(_) => {
                self.error(
                    span,
                    "rydshift: a callback argument the resolver never hands on",
                );
                js.ty_never()
            }
        }
    }
}
