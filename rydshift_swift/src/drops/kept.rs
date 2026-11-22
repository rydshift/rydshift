//! The destructor a value of a generic struct or enum keeps, where its `Drop` impl is bounded by a
//! trait that is no marker: the impl's witness is generic at the witnesses of its bounds, which
//! are known only where a value is built, from the proofs the value records there. The value keeps
//! a closure made there, which calls the impl's `drop` at them, and its `_drop` calls that.

use rydshift_ir::adt::Adt;
use rydshift_ir::call::ConstArgument;
use rydshift_ir::expression::Destructor;
use rydshift_ir::generics::{GenericParamId, GenericParamKind};
use rydshift_ir::item::Impl;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::KEPT_DESTRUCTOR;
use crate::SwiftCodegen;
use crate::generics::callables::{callable, erased_by};
use crate::generics::type_params;
use crate::items::inout::member_place;
use crate::runtime::Runtime;
use crate::runtime::thrown::{panic_type, panics};
use crate::swift::{Argument, Expression, Statement, Type as SwiftType};
use crate::types::substituted::substituted;

impl SwiftCodegen<'_> {
    /// The `Drop` impl of `adt`, where a value of it keeps its destructor: one whose impl is
    /// handed a witness or a layout captured where the value is built.
    pub(crate) fn kept_destructor_impl(&self, adt: &Adt) -> Option<&Impl> {
        let implementation = self.destructor_impl(adt.destructor?)?;
        let witnessed = implementation
            .generics
            .bounds
            .iter()
            .any(|bound| self.witnessed(bound));
        let laid = adt
            .destructor
            .is_some_and(|destructor| !self.needed_layouts(destructor).is_empty());
        (witnessed || laid).then_some(implementation)
    }

    /// The parameter of `adt` the parameter `param` of its destructor's impl, `implementation`,
    /// stands for: the impl may name the type's parameters in another order than the type does.
    pub(super) fn destructor_param(
        &self,
        adt: &Adt,
        implementation: &Impl,
        param: &GenericParamId,
        span: SpanId,
    ) -> Option<GenericParamId> {
        let found = if let Type::Adt(_, declared, _) = &implementation.self_ty {
            declared
                .iter()
                .position(|ty| *ty == Type::Parameter(param.clone()))
                .and_then(|position| type_params(&adt.generics).nth(position))
        } else {
            None
        };
        let Some(own) = found else {
            self.error(
                span,
                "rydshift: a destructor's impl of a parameter its type does not take",
            );
            return None;
        };
        Some(own.id.clone())
    }

    /// The const parameter of `adt` that the const parameter `param` of its destructor impl
    /// stands for.
    pub(super) fn destructor_const_param(
        &self,
        adt: &Adt,
        implementation: &Impl,
        param: &GenericParamId,
        span: SpanId,
    ) -> Option<GenericParamId> {
        let found = if let Type::Adt(_, _, declared) = &implementation.self_ty {
            declared
                .iter()
                .position(|argument| *argument == ConstArgument::Parameter(param.clone()))
                .and_then(|position| {
                    adt.generics
                        .params
                        .iter()
                        .filter(|own| matches!(own.kind, GenericParamKind::Const(_)))
                        .nth(position)
                })
        } else {
            None
        };
        let Some(own) = found else {
            self.error(
                span,
                "rydshift: a destructor's impl of a const parameter its type does not take",
            );
            return None;
        };
        Some(own.id.clone())
    }

    /// The type of the destructor a value of `adt`, whose impl is `implementation`, keeps: a
    /// function of a `&mut` of the value. The closure captures the glue types its impl needs where
    /// the value is built.
    pub(crate) fn kept_destructor_type(&self, adt: &Adt, span: SpanId) -> Option<SwiftType> {
        let own = Type::Adt(
            adt.symbol,
            type_params(&adt.generics)
                .map(|param| Type::Parameter(param.id.clone()))
                .collect(),
            Box::new(
                adt.generics
                    .params
                    .iter()
                    .filter(|param| {
                        matches!(
                            param.kind,
                            rydshift_ir::generics::GenericParamKind::Const(_)
                        )
                    })
                    .map(|param| ConstArgument::Parameter(param.id.clone()))
                    .collect(),
            ),
        );
        Some(SwiftType::Function {
            params: vec![Runtime::MutRef.ty(vec![self.swift_type(&own, Some(span))?])],
            throws: Some(Box::new(panic_type())),
            output: Box::new(SwiftType::unit()),
        })
    }

    /// The destructor a value of `ty` keeps, made where the value is built from `proofs`, the
    /// proofs of the bounds of its destructor's impl: the argument its initializer takes it as,
    /// a closure that calls the impl's `drop` at the witnesses they select. Nothing where the
    /// type keeps none.
    pub(crate) fn kept_destructor(
        &self,
        ty: &Type,
        destructor: &Option<Destructor>,
        span: SpanId,
    ) -> Option<Option<Argument>> {
        let Type::Adt(symbol, arguments, const_arguments) = ty else {
            return Some(None);
        };
        let Some(adt) = self.context.index.adt(*symbol) else {
            return Some(None);
        };
        let Some(implementation) = self.kept_destructor_impl(adt) else {
            return Some(None);
        };
        let Some(destructor) = destructor else {
            self.error(
                span,
                "rydshift: a value with a kept destructor has no captured values",
            );
            return None;
        };
        let Some(path) = adt
            .destructor
            .and_then(|destructor| self.context.index.path(self.context.krate, destructor))
        else {
            self.error(span, "rydshift: a destructor the crate does not have");
            return None;
        };
        let Some((method, witness)) = path.split_last() else {
            self.error(span, "rydshift: a destructor the crate does not have");
            return None;
        };
        // What the impl's parameter stands for, at the value's arguments.
        let at_value = |param: &GenericParamId| -> Option<Type> {
            let own = self.destructor_param(adt, implementation, param, span)?;
            Some(substituted(
                &Type::Parameter(own),
                &adt.generics.params,
                arguments,
            ))
        };
        let mut witness_arguments = Vec::new();
        for param in type_params(&implementation.generics)
            .filter(|param| !param.id.is_self)
            .filter(|param| !erased_by(param, implementation.generics.bounds.iter()))
        {
            witness_arguments.push(self.swift_type(&at_value(&param.id)?, Some(span))?);
        }
        let witnessed = implementation
            .generics
            .bounds
            .iter()
            .filter(|bound| self.witnessed(bound))
            .count();
        let proofs: Vec<_> = destructor
            .proofs
            .iter()
            .filter(|proof| !callable(proof.trait_ref.trait_id))
            .collect();
        let Some(selected) = proofs.get(..witnessed) else {
            self.error(
                span,
                "rydshift: a value whose destructor is handed witnesses built without their proofs",
            );
            return None;
        };
        for proof in selected {
            witness_arguments.push(self.witness_type(proof, span)?);
        }
        for param in implementation
            .generics
            .params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Const(_)))
        {
            let own = self.destructor_const_param(adt, implementation, &param.id, span)?;
            let position = adt
                .generics
                .params
                .iter()
                .filter(|param| matches!(param.kind, GenericParamKind::Const(_)))
                .position(|param| param.id == own);
            let Some(argument) = position.and_then(|position| const_arguments.get(position)) else {
                self.error(
                    span,
                    "rydshift: a value lacks a const argument of its destructor impl",
                );
                return None;
            };
            let mut kind = self.const_argument_kinds(std::slice::from_ref(argument), span)?;
            let Some(kind) = kind.pop() else {
                self.error(span, "rydshift: a destructor's const argument has no kind");
                return None;
            };
            witness_arguments.push(kind);
        }
        witness_arguments.extend(self.called_witness_layouts(
            implementation.symbol,
            Some(destructor.layouts),
            span,
        )?);
        let params = vec![(
            "place".to_owned(),
            Runtime::MutRef.ty(vec![self.swift_type(ty, Some(span))?]),
        )];
        // The destructor takes the value's place `inout` where it can, and the reference otherwise.
        let takes_place = adt.destructor.is_some_and(|destructor| {
            self.context
                .index
                .function(destructor)
                .is_some_and(|(_, function)| member_place(self.context, function, 0).is_some())
        });
        let mut handed = vec![if takes_place {
            Expression::InOut(Box::new(Expression::name("place").member("value")))
        } else {
            Expression::name("place")
        }];
        for param in self.type_dropped_params(&implementation.generics) {
            handed.push(Expression::Metatype(
                self.drop_glue_type(&at_value(&param.id)?, span)?,
            ));
        }
        let call = Expression::TypeName(SwiftType::Named {
            path: witness.to_vec(),
            arguments: witness_arguments,
        })
        .member(method)
        .call(handed)
        .tried();
        Some(Some(Argument {
            label: Some(KEPT_DESTRUCTOR.to_owned()),
            value: Expression::Closure {
                params,
                throws: Some(panics()),
                output: SwiftType::unit(),
                body: vec![Statement::Expression(call)],
            },
        }))
    }
}
