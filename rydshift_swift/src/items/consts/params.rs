//! The kinds code generic at const parameters declares, and what reads a constant of them.

use rydshift_ir::generics::{GenericParam, GenericParamId, GenericParamKind};
use rydshift_ir::item::Impl;
use rydshift_ir::symbol::SpanId;

use super::{HeldConst, const_kind, const_kind_name};
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{
    Expression as SwiftExpression, Generic, Param, Relation, Requirement, Type as SwiftType,
};
use crate::types::parameter;
use crate::types::passed::WrittenFor;

impl SwiftCodegen<'_> {
    /// The value of the const parameter `id` where the code being generated is handed it.
    pub(crate) fn const_value(&self, id: &GenericParamId, span: SpanId) -> Option<SwiftExpression> {
        let handed = self
            .consts
            .borrow()
            .iter()
            .find(|(param, _)| param == id)
            .map(|(_, held)| held.clone());
        match handed {
            Some(HeldConst::Kind { kind, .. }) => Some(
                SwiftExpression::TypeName(kind)
                    .member("value")
                    .call(Vec::new()),
            ),
            None => {
                self.error(
                    span,
                    "rydshift: const parameter read outside its generic scope",
                );
                None
            }
        }
    }

    /// The const parameters of `implementation` its witness is generic at.
    pub(super) fn witness_const_params<'held>(
        &self,
        implementation: &'held Impl,
    ) -> Vec<&'held GenericParam> {
        implementation
            .generics
            .params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Const(_)))
            .collect()
    }

    /// The type parameters of the witness of `implementation` that give its constants, each of
    /// the value's type.
    pub(crate) fn witness_const_generics(
        &self,
        implementation: &Impl,
        place: SpanId,
    ) -> Option<(Vec<Generic>, Vec<Requirement>)> {
        self.const_generics(self.witness_const_params(implementation).into_iter(), place)
    }

    /// The generic `ConstValue` kinds that carry `params`, and their value-type requirements.
    pub(crate) fn const_generics<'held>(
        &self,
        params: impl Iterator<Item = &'held GenericParam>,
        place: SpanId,
    ) -> Option<(Vec<Generic>, Vec<Requirement>)> {
        let mut generics = Vec::new();
        let mut requirements = Vec::new();
        for param in params {
            let GenericParamKind::Const(ty) = &param.kind else {
                continue;
            };
            requirements.push(Requirement {
                left: const_kind(&param.id).member("Value", Vec::new()),
                relation: Relation::Same,
                // A const argument is a value of the program's text, whose place nothing reads.
                right: self.written_for(WrittenFor::Values, || self.swift_type(ty, Some(place)))?,
            });
            generics.push(Generic {
                name: const_kind_name(&param.id),
                conforms: Some(Runtime::ConstValue.ty(Vec::new())),
            });
        }
        Some((generics, requirements))
    }

    /// What the members of the witness of `implementation` read each of its constants from.
    pub(crate) fn witness_consts(&self, implementation: &Impl) -> Vec<(GenericParamId, HeldConst)> {
        Self::held_consts(self.witness_const_params(implementation).into_iter())
    }

    /// What code generic at `params` reads each constant from.
    pub(crate) fn held_consts<'held>(
        params: impl Iterator<Item = &'held GenericParam>,
    ) -> Vec<(GenericParamId, HeldConst)> {
        params
            .filter_map(|param| match &param.kind {
                GenericParamKind::Const(ty) => Some((
                    param.id.clone(),
                    HeldConst::Kind {
                        kind: const_kind(&param.id),
                        ty: ty.clone(),
                    },
                )),
                GenericParamKind::Type => None,
            })
            .collect()
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// The generic kind and metatype parameter for each const parameter of `params`.
    pub(crate) fn const_params(
        &mut self,
        params: impl Iterator<Item = &'ir GenericParam>,
        span: SpanId,
    ) -> Option<(Vec<Generic>, Vec<Requirement>, Vec<Param>)> {
        let mut generics = Vec::new();
        let mut requirements = Vec::new();
        let mut declared = Vec::new();
        for param in params {
            let GenericParamKind::Const(ty) = &param.kind else {
                continue;
            };
            let name = self.fresh(&parameter(&param.id));
            let kind = const_kind(&param.id);
            self.module.consts.borrow_mut().push((
                param.id.clone(),
                HeldConst::Kind {
                    kind: kind.clone(),
                    ty: ty.clone(),
                },
            ));
            generics.push(Generic {
                name: const_kind_name(&param.id),
                conforms: Some(Runtime::ConstValue.ty(Vec::new())),
            });
            requirements.push(Requirement {
                left: kind.clone().member("Value", Vec::new()),
                relation: Relation::Same,
                right: self.module.written_for(WrittenFor::Values, || {
                    self.module.swift_type(ty, Some(span))
                })?,
            });
            declared.push(Param {
                escaping: true,
                label: None,
                name,
                ty: SwiftType::Metatype(Box::new(kind)),
                inout: false,
            });
        }
        Some((generics, requirements, declared))
    }
}
