//! The destructor a value of a generic struct keeps, where its `Drop` impl is bounded by a trait
//! that is no marker: the impl's witness is generic at the witnesses of its bounds, which are
//! known only where a value is built, from the proofs the value records there. The value keeps a
//! closure made there, which calls the impl's `drop` at them, and its `_drop` calls that.

use rydshift_ir::adt::{Adt, AdtKind};
use rydshift_ir::call::Proof;
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::item::Impl;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::KEPT_DESTRUCTOR;
use crate::SwiftCodegen;
use crate::generics::callables::callable;
use crate::generics::{drop_function_type, type_params};
use crate::runtime::{Runtime, panic_type};
use crate::swift::{Argument, Expression, Statement, Type as SwiftType};
use crate::types::substituted;

impl SwiftCodegen<'_> {
    /// The `Drop` impl of `adt`, where a value of it keeps its destructor: a struct whose impl is
    /// handed the witness of a bound.
    pub(crate) fn kept_destructor_impl(&self, adt: &Adt) -> Option<&Impl> {
        let implementation = self.destructor_impl(adt.destructor?)?;
        let is_struct = adt
            .fields()
            .is_some_and(|fields| fields.kind == AdtKind::Struct);
        let witnessed = implementation
            .generics
            .bounds
            .iter()
            .any(|bound| self.witnessed(bound));
        (is_struct && witnessed).then_some(implementation)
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
        let found = if let Type::Adt(_, declared) = &implementation.self_ty {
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

    /// The type of the destructor a value of `adt`, whose impl is `implementation`, keeps: a
    /// function of a `&mut` of the value and of the function that drops a value of each of the
    /// impl's parameters whose values it may drop, at the type's own parameters.
    pub(crate) fn kept_destructor_type(
        &self,
        adt: &Adt,
        implementation: &Impl,
        span: SpanId,
    ) -> Option<SwiftType> {
        let own = Type::Adt(
            adt.symbol,
            type_params(&adt.generics)
                .map(|param| Type::Parameter(param.id.clone()))
                .collect(),
        );
        let mut params = vec![Runtime::MutRef.ty(vec![self.swift_type(&own, Some(span))?])];
        for param in self.type_dropped_params(&implementation.generics) {
            params.push(drop_function_type(&self.destructor_param(
                adt,
                implementation,
                &param.id,
                span,
            )?));
        }
        Some(SwiftType::Function {
            params,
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
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<Option<Argument>> {
        let Type::Adt(symbol, arguments) = ty else {
            return Some(None);
        };
        let Some(adt) = self.context.index.adt(*symbol) else {
            return Some(None);
        };
        let Some(implementation) = self.kept_destructor_impl(adt) else {
            return Some(None);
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
        for param in type_params(&implementation.generics).filter(|param| !param.id.is_self) {
            witness_arguments.push(self.swift_type(&at_value(&param.id)?, Some(span))?);
        }
        let witnessed = implementation
            .generics
            .bounds
            .iter()
            .filter(|bound| self.witnessed(bound))
            .count();
        let proofs: Vec<&Proof> = proofs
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
        let mut params = vec![(
            "place".to_owned(),
            Runtime::MutRef.ty(vec![self.swift_type(ty, Some(span))?]),
        )];
        let mut handed = vec![Expression::name("place")];
        for (position, param) in self
            .type_dropped_params(&implementation.generics)
            .into_iter()
            .enumerate()
        {
            let name = format!("drop{position}");
            params.push((
                name.clone(),
                SwiftType::Function {
                    params: vec![self.swift_type(&at_value(&param.id)?, Some(span))?],
                    throws: Some(Box::new(panic_type())),
                    output: Box::new(SwiftType::unit()),
                },
            ));
            handed.push(Expression::Name(name));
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
                throws: Some(panic_type()),
                output: SwiftType::unit(),
                body: vec![Statement::Expression(call)],
            },
        }))
    }
}
