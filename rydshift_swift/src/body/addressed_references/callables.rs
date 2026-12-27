//! The callables a body calls and hands on: which of their parameters each reference they are
//! called with goes to, and whether what takes them calls them with values of no place.

use rydshift_ir::call::ProvidedCall;
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::Generics;
use rydshift_ir::item::Code;
use rydshift_ir::places::{Enclosing, Parameter, Receiving, bound_params, referred_in_bounds};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::super::Lowering;
use crate::index::Owner;
use crate::types::Addressing;

impl<'ir> Lowering<'ir, '_> {
    /// The item being lowered, whose body calls callables and hands them on.
    pub(crate) fn enclosing(&self) -> Option<Enclosing<'ir>> {
        let (owner, function) = self.module.context.index.function(self.item)?;
        let parent = owner_generics(owner);
        Some(Enclosing {
            item: self.item,
            params: self.entered,
            body: self.body,
            bounds: parent
                .into_iter()
                .flat_map(|generics| &generics.bounds)
                .chain(&function.generics.bounds)
                .collect(),
            through_trait: matches!(owner, Owner::TraitImpl(_) | Owner::Trait(_)),
        })
    }

    /// `callable`, where it is one, is handed at `span` to the function and as the parameter at the
    /// position `taking` says, or to a trait's method (`Enclosing::hand`).
    pub(crate) fn called_by(
        &self,
        taking: Option<(SymbolId, usize)>,
        callable: &Expression,
        span: SpanId,
    ) {
        let mut receiving = Receiving {
            parameter: None,
            declared: None,
            copies: false,
        };
        if let Some((function, position)) = taking
            && let Some((owner, declaration)) = self.module.context.index.function(function)
        {
            receiving.parameter = Some(Parameter::Function { function, position });
            receiving.copies = matches!(declaration.code, Code::Island(_));
            let types = declaration.parameter_types();
            receiving.declared = types.get(position).and_then(|callable| {
                let bounds = owner_generics(owner)
                    .into_iter()
                    .flat_map(|generics| &generics.bounds)
                    .chain(&declaration.generics.bounds);
                bound_params(bounds, callable.peel_references())
            });
        }
        self.handed_on(&receiving, callable, span);
    }

    /// `callable`, where it is one, is handed at `span` as the parameter at `position` of the method
    /// of a standard trait `provided` is a call of, which its trait declares.
    pub(crate) fn called_by_provided(
        &self,
        provided: &ProvidedCall,
        position: usize,
        callable: &Expression,
        span: SpanId,
    ) {
        let declared = provided.params.get(position).and_then(|declared| {
            bound_params(&provided.declared.bounds, declared.peel_references())
        });
        let receiving = Receiving {
            parameter: None,
            declared,
            copies: false,
        };
        self.handed_on(&receiving, callable, span);
    }

    /// Has the crate keep the places of references to what `arguments` instance the type parameters
    /// of the function `symbol` at, where the function keeps those of one that its bounds name inside
    /// what it is handed (`referred_in_bounds`), which passes as the caller holds it.
    pub(crate) fn keeps_bound_references(&self, symbol: SymbolId, arguments: &[Type]) {
        let context = self.module.context;
        if arguments.is_empty() || !context.addressed.alike(symbol.krate) {
            return;
        }
        let Some((owner, callee)) = context.index.function(symbol) else {
            return;
        };
        let generics: Vec<&Generics> = owner_generics(owner)
            .into_iter()
            .chain([&callee.generics])
            .collect();
        for (position, param) in referred_in_bounds(&generics) {
            let Some(instance) = arguments.get(position) else {
                continue;
            };
            let parameter = Type::Parameter(param.id.clone());
            if context.addressed.own().holds(&parameter)
                && !matches!(instance, Type::Parameter(_) | Type::Projection { .. })
                && self.module.pointer_addressing(instance) == Some(Addressing::Valued)
                && !self.module.addressed_pointee(instance)
            {
                context
                    .addresses
                    .borrow_mut()
                    .through(instance.clone(), parameter);
            }
        }
    }

    /// `callable`, where it is one, is handed on at `span` as `receiving` says.
    fn handed_on(&self, receiving: &Receiving, callable: &Expression, span: SpanId) {
        let Some(enclosing) = self.enclosing() else {
            return;
        };
        let Some(params) = enclosing.callable_params(&callable.ty) else {
            return;
        };
        enclosing.hand(
            receiving,
            (callable, &params),
            span,
            &|pointee| self.module.addressed_pointee(pointee),
            &mut self.module.context.addresses.borrow_mut(),
        );
    }

    /// Where the call of `callee` at each position hands what it is given, for those the crate
    /// reads the addresses of references to: to the parameter of the callable it names.
    pub(crate) fn callable_operands(
        &mut self,
        callee: &'ir Expression,
        arguments: &'ir [Expression],
    ) -> Vec<&'ir Expression> {
        let enclosing = self.enclosing();
        let mut kept = Vec::new();
        for (position, argument) in arguments.iter().enumerate() {
            if !self.module.held_reference(&argument.ty) {
                continue;
            }
            if let Some(parameter) = enclosing
                .as_ref()
                .and_then(|enclosing| enclosing.called_parameter(callee, position))
            {
                self.operand_parameters.push((argument, parameter));
            }
            kept.push(argument);
        }
        kept
    }
}

/// The generics of what `owner` is, which a function of it may name.
fn owner_generics<'ir>(owner: Owner<'ir>) -> Option<&'ir Generics> {
    match owner {
        Owner::Module => None,
        Owner::Inherent(implementation) | Owner::TraitImpl(implementation) => {
            Some(&implementation.generics)
        }
        Owner::Trait(trait_item) => Some(&trait_item.generics),
    }
}
