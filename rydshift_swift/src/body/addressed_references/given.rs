//! What calls give and are handed of addressed references: the `MutRef` a call gives back where
//! it is handed it, or where it is a function of the crate that keeps the place; the value code
//! that holds it as one gives; the calls refused for giving, nested in what they give, one made
//! of no place the back end names; and the items a consumer reads as values.

use rydshift_ir::call::{Call, CallItem, TraitId, TraitMethodId};
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::pattern::Pattern;
use rydshift_ir::places::{Callable, Parameter, Use, carried_back, named_callable};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Ty, Type};

use super::super::Lowering;
use super::signatures::Slot;

impl<'ir> Lowering<'ir, '_> {
    /// Whether the call `call` gives the addressed reference `output` as its `MutRef`.
    pub(crate) fn gives_ref(
        &self,
        call: &Call,
        arguments: &[Expression],
        output: &Type,
        span: SpanId,
    ) -> bool {
        let Type::Reference { pointee, .. } = output else {
            return false;
        };
        match &call.item {
            CallItem::Function(symbol) => {
                self.module
                    .context
                    .index
                    .function(*symbol)
                    .is_some_and(|(_, callee)| {
                        let declared = &callee.output;
                        self.module.signature_ref(callee, Slot::Output, declared)
                            || matches!(declared, Type::Parameter(_) | Type::Projection { .. })
                    })
            }
            CallItem::TraitMethod {
                method: TraitMethodId::User(method),
                ..
            } => self.module.requirement_ref(*method, Slot::Output, output),
            CallItem::Std(_)
            | CallItem::Host(_)
            | CallItem::TraitMethod {
                method: TraitMethodId::Std(_),
                ..
            } => self.handed_reference(pointee, arguments, span),
        }
    }

    /// Whether a call at `span` is handed a shared reference to `pointee` it may give back: one
    /// nested in an argument, or one an argument is that the callee takes as a value of a type
    /// parameter of its own.
    fn handed_reference(&self, pointee: &Type, arguments: &[Expression], span: SpanId) -> bool {
        arguments.iter().enumerate().any(|(position, argument)| {
            if let Type::Reference {
                mutable: false,
                pointee: handed,
            } = &argument.ty
                && **handed == *pointee
            {
                return self.body.generic_operand(span, position);
            }
            let mut held = Vec::new();
            argument.ty.shared_pointees(&mut held);
            // An iterator of a type parameter holds the items the parameter's bounds name.
            if let iterator @ (Type::Parameter(_) | Type::Projection { .. }) =
                argument.ty.peel_references()
                && let Some(item) = self.fixed_projection(&iterator_item(iterator))
            {
                item.shared_pointees(&mut held);
            }
            held.contains(pointee)
        })
    }

    /// Refuses, at `span`, each shared reference to a value the crate reads the addresses of that
    /// a call made outside this generation gives nested in what it gives without being handed it,
    /// as no borrow placed it, but where a getter of the standard library's places it where the
    /// driver lays out what it gets from. A shared one the call gives on its own is followed where
    /// it is kept (`addressed`).
    pub(crate) fn unplaced_shared_given(
        &self,
        output: &Type,
        arguments: &[Expression],
        span: SpanId,
    ) {
        let mut shared = Vec::new();
        match output {
            Type::Reference {
                mutable: false,
                pointee,
            } => pointee.shared_pointees(&mut shared),
            Type::Reference { mutable: true, .. }
            | Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::RawPointer { .. }
            | Type::Slice(_)
            | Type::Array { .. }
            | Type::Tuple(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => output.shared_pointees(&mut shared),
        }
        shared.retain(|pointee| self.module.addressed_pointee(pointee));
        for pointee in &shared {
            if !self.handed_reference(pointee, arguments, span) && !self.placed_getter(span) {
                self.unplaced(pointee, span);
            }
        }
    }

    /// Refuses, at `span`, a call of generic code that gives `output` handed addressed references
    /// nested in what it takes, which it may hold as the values they refer to and give back so, or
    /// a callable that gives one, which it takes the value of. One that takes one is called with the value, which has no place: it is
    /// refused where it reads that.
    pub(crate) fn unplaced_handed(
        &self,
        call: &Call,
        arguments: &[Expression],
        output: &Type,
        span: SpanId,
    ) {
        let CallItem::Function(symbol) = &call.item else {
            return;
        };
        let Some((_, callee)) = self.module.context.index.function(*symbol) else {
            return;
        };
        for (declared, argument) in callee.parameter_types().iter().zip(arguments) {
            if !declared.mentions_parameters() {
                continue;
            }
            let mut nested = Vec::new();
            match &argument.ty {
                Type::Reference { pointee, .. } => pointee.shared_pointees(&mut nested),
                Type::Function {
                    params,
                    output: given,
                    ..
                } => {
                    self.called_with_values(params, argument, span);
                    if let Type::Reference {
                        mutable: false,
                        pointee,
                    } = given.as_ref()
                        && self.module.addressed_pointee(pointee)
                    {
                        self.unplaced(pointee, span);
                    }
                }
                // What an iterator goes over is its own: generic code takes what it yields.
                other => other
                    .iterator_item()
                    .unwrap_or(other)
                    .shared_pointees(&mut nested),
            }
            for pointee in nested {
                if self.module.addressed_pointee(&pointee)
                    && carried_back(&pointee, output, arguments)
                {
                    self.unplaced(&pointee, span);
                }
            }
        }
    }

    /// `callable`, which takes `params`, is handed at `span` to code that calls it with values of
    /// no place: each addressed reference it takes is refused where it reads its place.
    fn called_with_values(&self, params: &[Type], callable: &Expression, span: SpanId) {
        let named = named_callable(self.body, callable);
        for (position, param) in params.iter().enumerate() {
            let Type::Reference {
                mutable: false,
                pointee,
            } = param
            else {
                continue;
            };
            if !self.module.addressed_pointee(pointee) {
                continue;
            }
            match named {
                Some(Callable::Closure(taken)) => {
                    let Some(taken) = taken.get(position) else {
                        continue;
                    };
                    self.taint_addressed(taken.local);
                    for (local, _) in taken.pattern.iter().flat_map(Pattern::bound_locals) {
                        self.taint_addressed(local);
                    }
                }
                Some(Callable::Function(function)) => {
                    self.module.context.addresses.borrow_mut().refuse(Use {
                        pointee: pointee.as_ref().clone(),
                        span,
                        to: Some(Parameter { function, position }),
                    });
                }
                None => self.unplaced(pointee, span),
            }
        }
    }

    /// Whether the call at `span` is a getter of the standard library's whose elements the driver
    /// lays out, which the back end places what it gives in.
    pub(crate) fn placed_getter(&self, span: SpanId) -> bool {
        self.body.element_layout(span).is_some()
    }
}

/// The `Iterator::Item` of `iterator`.
fn iterator_item(iterator: &Type) -> Type {
    Type::Projection {
        trait_ref: Box::new(TraitRef {
            trait_id: TraitId::Std(StdTrait::Iterator),
            self_ty: iterator.clone(),
            arguments: Vec::new(),
        }),
        associated: AssociatedTypeId::Std(StdAssociatedType::Item),
    }
}

/// What a value of type `receiver`, an iterator, an `Option`, a `Result` or a `Ref`, yields, holds
/// or lends.
pub(crate) fn fed_item(receiver: &Type) -> Option<Type> {
    if let Some(item) = crate::types::iterators::yielded(receiver.peel_references()) {
        return Some(item);
    }
    let receiver = receiver.peel_references();
    if let Type::Std(StdType::Option | StdType::Result, held) = receiver {
        return held.first().cloned();
    }
    // `Ref::map`'s closure is handed a reference to what the guard lends.
    if let Type::Std(StdType::Ref, held) = receiver {
        return held.first().map(|held| Type::Reference {
            mutable: false,
            pointee: Ty::new(held.clone()),
        });
    }
    None
}
