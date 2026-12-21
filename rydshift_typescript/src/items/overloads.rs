//! A generic island function a bound fixes a parameter of, as `A` of `unzip` on an iterator of
//! `(u8, u8)` pairs: the island writes the parameter as its type, so the records its proxies'
//! forwarding is handed are that type's. Its declaration is written at the fixed types, and its
//! callers see its own generics as an overload, which the declaration implements: TypeScript
//! cannot state that the bound makes the two the same.

use rydshift_ir::generics::{GenericArgument, GenericParamId, Generics, TraitRef};
use rydshift_ir::island::home::Proxied;
use rydshift_ir::item::{Code, Function};

use super::super::TsCodegen;
use super::super::js::{Function as JsFunction, Param as JsParam};
use super::super::names::value_case;

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    /// `function`'s bounds with each parameter a bound fixes written as the type it is fixed to,
    /// where a bound fixes one.
    pub(crate) fn fixed_bounds(
        &self,
        function: &Function,
        proxied: &Proxied,
    ) -> Option<Vec<TraitRef>> {
        if proxied.fixed.is_empty() {
            return None;
        }
        let replace = |parameter: &GenericParamId| {
            proxied
                .fixed
                .iter()
                .find(|fixed| fixed.parameter == *parameter)
                .map(|fixed| GenericArgument::Type(fixed.ty.clone()))
        };
        Some(
            function
                .generics
                .bounds
                .iter()
                .map(|bound| bound.with_arguments(&replace))
                .collect(),
        )
    }

    /// The signature `function`'s callers see where a bound fixes one of its parameters: its
    /// own generics, before the declaration written at the fixed types.
    pub(super) fn fixed_overload(
        &self,
        function: &'ir Function,
        parent: Option<&Generics>,
    ) -> Option<JsFunction<'a>> {
        let Code::Island(island) = &function.code else {
            return None;
        };
        if island.proxied()?.fixed.is_empty() {
            return None;
        }
        self.within_item(function.symbol, || {
            self.start_function_names();
            let outer = self.island_signature.replace(true);
            let unresolved = self.enter_generics(
                function,
                parent,
                island
                    .params
                    .iter()
                    .map(|param| &param.ty)
                    .chain(std::iter::once(&function.output)),
            );
            let mut params: Vec<JsParam<'a>> = island
                .params
                .iter()
                .map(|param| {
                    // The name is taken before the type, which may take names of its own.
                    let name = self.names.borrow_mut().fresh(&value_case(&param.name));
                    JsParam {
                        name,
                        ty: Some(self.compile_type(&param.ty)),
                        optional: false,
                    }
                })
                .collect();
            self.generic_params(function, parent, &mut params);
            let overload = JsFunction {
                type_params: self.generic_type_params(function, parent, unresolved.len()),
                params,
                return_type: self.compile_type(&function.output),
                body: Vec::new(),
            };
            self.island_signature.set(outer);
            Some(overload)
        })
    }
}
