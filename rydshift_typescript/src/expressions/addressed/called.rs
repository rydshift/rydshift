//! What callables are called with: a reference of no place is refused by the callable that reads
//! its place, not where it is handed on.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::body::Body;
use rydshift_ir::call::{Call, CallItem, TraitId, TraitMethodId};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::item::{Code, Function, Item, Param};
use rydshift_ir::places::{Enclosing, Parameter, Receiving, bound_params};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::access::without_copy;
use crate::types::calls::CalledWith;

/// How an argument of a call is handed on, where the call says more than that it is.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Handed {
    /// To what reads no place of it, or refuses it itself where it does.
    Unread,
    /// To a parameter, which what is done with it decides for.
    To(Parameter),
}

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    /// `compile`, which compiles what is called with `arguments`, each and what it is made of
    /// handed as it says.
    pub(crate) fn calling_with<Made>(
        &self,
        arguments: Vec<(&Expression, Handed)>,
        compile: impl FnOnce() -> Made,
    ) -> Made {
        let before = self.called.borrow().len();
        let mut reached = arguments;
        while let Some((argument, handed)) = reached.pop() {
            let argument = without_copy(argument.unscoped());
            self.called.borrow_mut().push((argument.span, handed));
            match &argument.kind {
                ExpressionKind::Borrow { place, .. } => reached.push((place, handed)),
                ExpressionKind::Coerce { operand, .. }
                | ExpressionKind::Deref(operand)
                | ExpressionKind::Temporary { value: operand, .. } => {
                    reached.push((operand, handed));
                }
                ExpressionKind::Tuple(parts) => {
                    reached.extend(parts.iter().map(|part| (part, handed)));
                }
                _ => {}
            }
        }
        let made = compile();
        self.called.borrow_mut().truncate(before);
        made
    }

    /// `compile`, which compiles the call of the value `callee` with `arguments`: each goes to the
    /// parameter of the callable it names. What an island calls the program's callables with was
    /// refused where it was handed them.
    pub(crate) fn calling_value<Made>(
        &self,
        callee: &Expression,
        arguments: &[&Expression],
        compile: impl FnOnce() -> Made,
    ) -> Made {
        let handed = arguments
            .iter()
            .enumerate()
            .filter_map(|(position, argument)| {
                if self.forwarding.get() {
                    return Some((*argument, Handed::Unread));
                }
                let enclosing = self.enclosing.borrow();
                let parameter = enclosing.as_ref()?.called_parameter(callee, position)?;
                Some((*argument, Handed::To(parameter)))
            })
            .collect();
        self.calling_with(handed, compile)
    }

    /// The types of what `callable` is called with, where it is a callable. What is generated for an
    /// island is in no function's body, and names each by its type.
    fn called_params(&self, callable: &Type) -> Option<Vec<Type>> {
        if let Some(enclosing) = self.enclosing.borrow().as_ref() {
            return enclosing.callable_params(callable);
        }
        match callable.peel_references() {
            Type::Function { params, .. } => Some(params.to_vec()),
            _ => None,
        }
    }

    /// Whether `argument` is a callable.
    fn callable(&self, argument: &Expression) -> bool {
        self.called_params(&argument.ty).is_some()
            || matches!(
                argument.kind,
                ExpressionKind::Closure { .. } | ExpressionKind::Function(_)
            )
    }

    /// Notes each callable among `arguments` of `call`, where it is a standard call, with what its
    /// receiver yields or holds, which the call calls it with. Gives how many were noted before.
    /// One that comes first is what the call holds or makes something of, as `Box::new` does.
    pub(crate) fn feed_callables(&self, call: &Call, arguments: &[Expression]) -> usize {
        let before = self.fed_callables.borrow().len();
        let standard = matches!(
            call.item,
            CallItem::Std(_)
                | CallItem::TraitMethod {
                    method: TraitMethodId::Std(_),
                    ..
                }
        );
        let Some(receiver) = arguments.first().filter(|_| standard) else {
            return before;
        };
        let fed = self.yielded_item(&receiver.ty);
        self.fed_callables.borrow_mut().extend(
            arguments
                .iter()
                .skip(1)
                .filter(|argument| self.callable(argument))
                .map(|argument| (argument.span, fed.clone())),
        );
        before
    }

    /// The positions at which the standard library calls the callable `expression` with values where
    /// it takes `Ref`s: those it feeds other than what it takes.
    fn fed_other(&self, expression: &Expression) -> Vec<usize> {
        let Some(fed) = self.fed_at(expression.span) else {
            return Vec::new();
        };
        self.called_params(&expression.ty)
            .into_iter()
            .flatten()
            .enumerate()
            .filter(|(_, param)| self.addressed_reference(param) && fed.as_ref() != Some(param))
            .map(|(position, _)| position)
            .collect()
    }

    /// `write`, which writes the type of the callable `expression` is, as the standard library calls
    /// it.
    pub(crate) fn typed_as_fed<Made>(
        &self,
        expression: &Expression,
        write: impl FnOnce() -> Made,
    ) -> Made {
        let called = if self.fed_other(expression).is_empty() {
            self.valued_callables.borrow().clone()
        } else {
            CalledWith::Either
        };
        let outer = self.valued_callables.replace(called);
        let made = write();
        self.valued_callables.replace(outer);
        made
    }

    /// `made`, the callable `expression` is, as the standard library calls it where it feeds it other
    /// than the `Ref`s it takes: with the values. One written there takes either.
    pub(crate) fn fed_values(
        &self,
        made: JsExpression<'a>,
        expression: &Expression,
    ) -> JsExpression<'a> {
        let refs = self.fed_other(expression);
        if refs.is_empty() {
            return made;
        }
        let ty = self.typed_as_fed(expression, || self.compile_type(&expression.ty));
        if matches!(
            expression.kind,
            ExpressionKind::Closure { .. } | ExpressionKind::Function(_)
        ) {
            let either = self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "takesEither"),
                [made],
            );
            return self.js.as_type(either, ty);
        }
        self.adapted_callable(made, (&[], &refs), ty)
    }

    /// `called` as code that calls it otherwise takes it, of type `ty`: with the values at `valued`
    /// read through, and those at `refs` made `Ref`s.
    pub(crate) fn adapted_callable(
        &self,
        called: JsExpression<'a>,
        (valued, refs): (&[usize], &[usize]),
        ty: oxc_ast::ast::TSType<'a>,
    ) -> JsExpression<'a> {
        let positions = |positions: &[usize]| {
            self.js.array(
                positions
                    .iter()
                    .map(|position| self.js.number(crate::index_number(*position))),
            )
        };
        let adapted = self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "adapted"),
            [
                called,
                positions(valued),
                positions(refs),
                self.js.bool(false),
            ],
        );
        self.js.as_type(adapted, ty)
    }

    /// What the standard call being generated that is handed the callable at `span` calls it with:
    /// what its receiver yields or holds, or, for none, values. `None` where other code calls it,
    /// which hands it what it is given.
    pub(crate) fn fed_at(&self, span: SpanId) -> Option<Option<Type>> {
        self.fed_callables
            .borrow()
            .iter()
            .rev()
            .find_map(|(at, fed)| (*at == span).then(|| fed.clone()))
    }

    /// How the argument at `span` of the call being generated is handed on.
    pub(super) fn handed_on(&self, span: SpanId) -> Option<Handed> {
        self.called
            .borrow()
            .iter()
            .rev()
            .find_map(|(at, handed)| (*at == span).then_some(*handed))
            .or_else(|| {
                self.unread
                    .borrow()
                    .contains(&span)
                    .then_some(Handed::Unread)
            })
    }

    /// Starts `function`, of `body`, which takes `params`.
    pub(crate) fn enter_function(
        &self,
        function: &'ir Function,
        (params, body): (&'ir [Param], &'ir Body),
    ) {
        let parent = self
            .index
            .function(function.symbol)
            .and_then(|declaration| declaration.parent_generics);
        self.enclosing.replace(Some(Enclosing {
            item: function.symbol,
            params,
            body,
            bounds: parent
                .into_iter()
                .flat_map(|generics| &generics.bounds)
                .chain(&function.generics.bounds)
                .collect(),
            through_trait: match self.index.item_of(function.symbol) {
                Some(Item::Trait(_)) => true,
                Some(Item::Impl(implementation)) => implementation.trait_ref.is_some(),
                _ => false,
            },
        }));
        self.call_with(
            params
                .get(1)
                .filter(|_| self.called_through(function.symbol)),
        );
    }

    /// Ends the function being generated: records what its closures do with what they are handed.
    pub(crate) fn leave_function(&self) {
        let Some(enclosing) = self.enclosing.take() else {
            return;
        };
        for (parameter, uses) in enclosing.closure_uses(&self.addressed_locals.borrow()) {
            self.addresses.borrow_mut().parameter(parameter, uses);
        }
    }

    /// `callable`, where it is one, is handed at `span` to the function and as the parameter at the
    /// position `taking` says, or to a trait's method (`Enclosing::hand`).
    pub(super) fn called_by(
        &self,
        taking: Option<(SymbolId, usize)>,
        callable: &Expression,
        span: SpanId,
    ) {
        let enclosing = self.enclosing.borrow();
        let Some(enclosing) = enclosing.as_ref() else {
            return;
        };
        let Some(params) = enclosing.callable_params(&callable.ty) else {
            return;
        };
        let mut receiving = Receiving {
            parameter: None,
            declared: None,
            copies: false,
        };
        if let Some((function, position)) = taking
            && let Some(declaration) = self.index.function(function)
        {
            receiving.parameter = Some(Parameter::Function { function, position });
            receiving.copies = matches!(declaration.function.code, Code::Island(_));
            let types = declaration.function.parameter_types();
            receiving.declared = types.get(position).and_then(|callable| {
                let bounds = declaration
                    .parent_generics
                    .into_iter()
                    .flat_map(|generics| &generics.bounds)
                    .chain(&declaration.function.generics.bounds);
                bound_params(bounds, callable.peel_references())
            });
        }
        enclosing.hand(
            &receiving,
            (callable, &params),
            span,
            &|pointee| self.addressed_pointee(pointee),
            &mut self.addresses.borrow_mut(),
        );
    }

    /// Whether the function `item` calls reads no place of what it is handed, or refuses what it
    /// reads one of itself: an island's that reads no address, which is handed copies, and a
    /// method of an impl of a function trait.
    pub(crate) fn reads_no_place(&self, item: &CallItem) -> bool {
        let CallItem::Function(function) = item else {
            return false;
        };
        self.called_through(*function)
            || self.index.function(*function).is_some_and(|callee| {
                matches!(&callee.function.code, Code::Island(island) if !island.reads_addresses())
            })
    }

    /// Whether `function` is a method of an impl of a function trait.
    pub(crate) fn called_through(&self, function: SymbolId) -> bool {
        matches!(
            self.index.item_of(function),
            Some(Item::Impl(implementation)) if implementation.trait_ref.as_ref().is_some_and(|trait_ref| {
                matches!(
                    trait_ref.trait_id,
                    TraitId::Std(StdTrait::Fn | StdTrait::FnMut | StdTrait::FnOnce)
                )
            })
        )
    }

    /// `called` is the tuple an impl of a function trait is called with: each reference it holds,
    /// and each its pattern binds, may have no place.
    fn call_with(&self, called: Option<&Param>) {
        self.called_with.set(called.map(|called| called.local));
        if let Some(pattern) = called.and_then(|called| called.pattern.as_ref()) {
            for (local, _) in pattern.bound_locals() {
                self.taint_addressed(local);
            }
        }
    }
}
