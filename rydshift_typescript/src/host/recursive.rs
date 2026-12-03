//! Named TypeScript shapes and conversion functions for recursive web values.

use oxc_ast::ast::{Expression as JsExpression, TSType};
use rydshift_ir::host::web::Conversion;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::{Function as JsFunction, Param as JsParam, Visibility};

impl<'a> TsCodegen<'_, 'a> {
    /// The named platform shape of a recursive value handed to a callback.
    pub(super) fn recursive_handed_type(
        &self,
        adt: SymbolId,
        value: &Conversion,
        ty: &Type,
        span: SpanId,
    ) -> TSType<'a> {
        if let Some(name) = self.recursive_types.borrow().get(&adt) {
            return self.js.ty_ref(name, Vec::new());
        }
        let name = self.temp("platform_value");
        self.recursive_types.borrow_mut().insert(adt, name.clone());
        let handed = self.handed_type(value, ty, span);
        self.recursive_statements
            .borrow_mut()
            .push(self.js.type_alias(&name, false, Vec::new(), handed));
        self.js.ty_ref(&name, Vec::new())
    }

    /// Calls the module's named function that recursively converts `value` to the platform.
    pub(super) fn recursive_to_platform(
        &self,
        value: JsExpression<'a>,
        adt: SymbolId,
        conversion: &Conversion,
        ty: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let name = if let Some(name) = self.recursive_to_platform.borrow().get(&adt) {
            name.clone()
        } else {
            let name = self.temp("to_platform");
            self.recursive_to_platform
                .borrow_mut()
                .insert(adt, name.clone());
            let parameter = self.temp("value");
            let output = self.recursive_handed_type(adt, conversion, ty, span);
            let body = self.to_platform(self.js.ident(&parameter), conversion, ty, span);
            self.recursive_statements
                .borrow_mut()
                .push(self.js.function_decl(
                    &name,
                    Visibility::Local,
                    JsFunction {
                        type_params: Vec::new(),
                        params: vec![JsParam {
                            name: parameter,
                            ty: Some(self.compile_type(ty)),
                            optional: false,
                        }],
                        return_type: output,
                        body: vec![self.js.ret(Some(body))],
                    },
                ));
            name
        };
        self.js.call(self.js.ident(&name), [value])
    }

    /// Calls the module's named function that recursively converts `value` from the platform.
    pub(super) fn recursive_from_platform(
        &self,
        value: JsExpression<'a>,
        adt: SymbolId,
        conversion: &Conversion,
        ty: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let name = if let Some(name) = self.recursive_from_platform.borrow().get(&adt) {
            name.clone()
        } else {
            let name = self.temp("from_platform");
            self.recursive_from_platform
                .borrow_mut()
                .insert(adt, name.clone());
            let parameter = self.temp("value");
            let input = self.recursive_handed_type(adt, conversion, ty, span);
            let body = self.received(self.js.ident(&parameter), conversion, ty, span);
            self.recursive_statements
                .borrow_mut()
                .push(self.js.function_decl(
                    &name,
                    Visibility::Local,
                    JsFunction {
                        type_params: Vec::new(),
                        params: vec![JsParam {
                            name: parameter,
                            ty: Some(input),
                            optional: false,
                        }],
                        return_type: self.compile_type(ty),
                        body: vec![self.js.ret(Some(body))],
                    },
                ));
            name
        };
        self.js.call(self.js.ident(&name), [value])
    }
}
