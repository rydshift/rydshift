//! The constants a module's enum of drop glue is generic at: each that a value it drops is at of
//! the code that names the enum.

use rydshift_ir::generics::{GenericParam, GenericParamKind};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::constants::HandedConstant;

use crate::SwiftCodegen;
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    /// The kinds code that names an enum of glue gives `constants` by.
    pub(crate) fn glue_constant_kinds(
        &self,
        constants: &[HandedConstant],
        span: SpanId,
    ) -> Option<Vec<SwiftType>> {
        constants
            .iter()
            .map(|constant| self.const_argument_kind(&constant.argument, span))
            .collect()
    }

    /// The const parameters an enum of glue declares for `constants`, each of the type the struct
    /// or enum it is an argument of declares.
    pub(super) fn glue_constant_params(
        &self,
        constants: &[HandedConstant],
        span: SpanId,
    ) -> Option<Vec<GenericParam>> {
        constants
            .iter()
            .map(|constant| {
                let declared = self.context.index.adt(constant.adt).and_then(|adt| {
                    adt.generics
                        .params
                        .iter()
                        .filter(|param| matches!(param.kind, GenericParamKind::Const(_)))
                        .nth(constant.position)
                });
                let Some(declared) = declared else {
                    self.error(
                        span,
                        "rydshift: a constant of a type that declares no const parameter for it",
                    );
                    return None;
                };
                Some(GenericParam {
                    id: constant.param.clone(),
                    ..declared.clone()
                })
            })
            .collect()
    }
}
