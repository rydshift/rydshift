//! The constants a type's glue function is handed: those of the type itself, under the names its
//! own declaration gives them, and each that a value inside it is at of the code that names it.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::ConstArgument;
use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::constants::HandedConstant;
use rydshift_ir::types::{Type, Tys};

use crate::TsCodegen;
use crate::js::Param as JsParam;

impl<'a> TsCodegen<'_, 'a> {
    /// `ty` as its glue function is written of it, and the constants the function is handed. A
    /// struct's or an enum's own are its parameters, which its fields' types are written in.
    pub(super) fn glue_shape(&self, ty: &Type) -> (Type, Vec<HandedConstant>) {
        let mut inner = Vec::new();
        if let Type::Adt(symbol, arguments, constants) = ty
            && let Some(adt) = self.index.adt(*symbol)
        {
            let arguments = arguments
                .iter()
                .map(|argument| argument.with_constants_handed(&mut inner))
                .collect();
            let mut handed: Vec<HandedConstant> = adt
                .generics
                .params
                .iter()
                .filter(|param| matches!(param.kind, GenericParamKind::Const(_)))
                .zip(constants.iter())
                .enumerate()
                .map(|(position, (param, argument))| HandedConstant {
                    param: param.id.clone(),
                    argument: argument.clone(),
                    adt: *symbol,
                    position,
                })
                .collect();
            let own = handed
                .iter()
                .map(|constant| ConstArgument::Parameter(constant.param.clone()))
                .collect();
            handed.append(&mut inner);
            return (
                Type::Adt(*symbol, Tys::new(arguments), Box::new(own)),
                handed,
            );
        }
        let shape = ty.with_constants_handed(&mut inner);
        (shape, inner)
    }

    /// What a call of a type's glue function hands it for `constants`.
    pub(super) fn glue_constants(&self, constants: &[HandedConstant]) -> Vec<JsExpression<'a>> {
        constants
            .iter()
            .filter_map(|constant| {
                let span = self.symbol_span(constant.adt)?;
                Some(self.const_argument(&constant.argument, span))
            })
            .collect()
    }

    /// The parameters a type's glue function declares for `constants`.
    pub(super) fn glue_constant_parameters(
        &self,
        constants: &[HandedConstant],
    ) -> Vec<JsParam<'a>> {
        constants
            .iter()
            .map(|constant| JsParam {
                name: self.const_parameter(&constant.param),
                ty: self
                    .glue_constant_type(constant.adt, constant.position)
                    .map(|ty| self.compile_type(ty)),
                optional: false,
            })
            .collect()
    }

    /// The type `symbol` declares its const parameter at `position` among them of.
    fn glue_constant_type(&self, symbol: SymbolId, position: usize) -> Option<&Type> {
        self.index
            .adt(symbol)?
            .generics
            .params
            .iter()
            .filter_map(|parameter| match &parameter.kind {
                GenericParamKind::Const(ty) => Some(ty),
                GenericParamKind::Type => None,
            })
            .nth(position)
    }
}
