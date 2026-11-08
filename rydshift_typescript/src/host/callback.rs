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
use super::conversions::{element_type, record_value_type, type_argument};

impl<'a> TsCodegen<'_, 'a> {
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
        let function = match ty {
            Type::Std(StdType::Box, parts) => parts.first().unwrap_or(ty),
            other => other,
        };
        let Type::Function {
            params,
            output: returned,
            ..
        } = function
        else {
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

    /// The type of what the platform hands a callback for an argument of the Rust type `ty`:
    /// what `from_platform` takes to convert it.
    fn handed_type(&self, conversion: &Conversion, ty: &Type, span: SpanId) -> TSType<'a> {
        let js = &self.js;
        let ty = ty.peel_references();
        match conversion {
            Conversion::Same => self.compile_type(ty),
            Conversion::Char => js.ty_string(),
            Conversion::Unit => js.ty_undefined(),
            Conversion::Wide { .. } => js.ty_number(),
            Conversion::Optional(inner) => js.ty_union(vec![
                self.handed_type(inner, &type_argument(ty), span),
                js.ty_null(),
            ]),
            Conversion::Sequence(inner) => js.ty_ref(
                "ArrayLike",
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
            // Told apart by what the platform's value is, whatever it is.
            Conversion::Enumeration { .. } | Conversion::Union { .. } => js.ty_unknown(),
            Conversion::Detected { adt, value, .. } => {
                self.handed_type(value, &self.field_type(*adt, 1), span)
            }
            Conversion::Dictionary { .. }
            | Conversion::Arguments { .. }
            | Conversion::Callback { .. }
            | Conversion::Attempt { .. }
            | Conversion::Promise { .. }
            | Conversion::Present { .. }
            | Conversion::Future
            | Conversion::Token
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
