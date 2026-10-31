//! Const parameters, which Swift has no generics of: a type keeps none, so a value of it carries
//! nothing of them, and a function of a module or of a type's own impl is handed the value of
//! each of its impl's and its own, after the witnesses of its bounds, which a call passes from
//! its const arguments, and a default of a trait generic over constants the trait's, which the
//! impl that takes it hands it. A member of a witness is handed none, as a protocol's requirement
//! takes no more, so one that reads its impl's is refused.

use rydshift_ir::call::ConstArgument;
use rydshift_ir::generics::{GenericParam, GenericParamId, GenericParamKind};
use rydshift_ir::symbol::SpanId;

use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Param, Statement};
use crate::types::parameter;

impl SwiftCodegen<'_> {
    /// The value of the const parameter `id` where the function being generated is handed it.
    pub(crate) fn const_value(&self, id: &GenericParamId, span: SpanId) -> Option<SwiftExpression> {
        let handed = self
            .consts
            .borrow()
            .iter()
            .find(|(param, _)| param == id)
            .map(|(_, name)| name.clone());
        match handed {
            Some(name) => Some(SwiftExpression::Name(name)),
            None => self.unsupported(
                Some(span),
                "a const parameter outside a function of a module or of a type's own impl, \
                 which alone are handed one",
            ),
        }
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// The parameter of each const parameter of `params` the function is handed, in their
    /// order, each named as Rust names it unless the function already declares that name.
    pub(crate) fn const_params(
        &mut self,
        params: impl Iterator<Item = &'ir GenericParam>,
        span: SpanId,
    ) -> Option<Vec<Param>> {
        let mut declared = Vec::new();
        for param in params {
            let GenericParamKind::Const(ty) = &param.kind else {
                continue;
            };
            let name = self.fresh(&parameter(&param.id));
            self.module
                .consts
                .borrow_mut()
                .push((param.id.clone(), name.clone()));
            declared.push(Param {
                label: None,
                name,
                ty: self.ty(ty, span)?,
                inout: false,
            });
        }
        Some(declared)
    }

    /// The values a call passes for its callee's const parameters: the caller's own, a scalar,
    /// or a value built of parts.
    pub(crate) fn const_arguments(
        &mut self,
        arguments: &'ir [ConstArgument],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Vec<SwiftExpression>> {
        let mut values = Vec::new();
        for argument in arguments {
            values.push(match argument {
                ConstArgument::Parameter(id) => self.module.const_value(id, span)?,
                ConstArgument::Value { value, ty } => self.literal(value, ty, span)?,
                ConstArgument::Built(built) => self.value(built, out)?,
            });
        }
        Some(values)
    }
}
