//! What calls give and are handed of addressed references: the `MutRef` a call gives back where
//! it is handed it, or where it is a function of the crate that keeps the place; the value code
//! that holds it as one gives; the calls refused for giving, nested in what they give, one made
//! of no place the back end names; and the items a consumer reads as values.

use rydshift_ir::call::{Call, CallItem, TraitId, TraitMethodId};
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::{Generics, TraitRef};
use rydshift_ir::item::Code;
use rydshift_ir::places::{Enclosing, Parameter, Receiving, bound_params, carried_back};
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Ty, Type};

use super::super::Lowering;
use super::signatures::Slot;
use crate::index::Owner;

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
                    || self.gives_selected_self(call)
            }
            CallItem::TraitMethod {
                method: TraitMethodId::User(method),
                ..
            } => {
                self.module.requirement_ref(*method, Slot::Output, output)
                    || self.gives_selected_self(call)
            }
            CallItem::Std(_)
            | CallItem::Host(_)
            | CallItem::TraitMethod {
                method: TraitMethodId::Std(_),
                ..
            } => !gives_buffer(&call.item) && self.handed_reference(pointee, arguments, span),
        }
    }

    /// Whether `call` gives back `Self` of an impl that holds its type as the place it keeps.
    fn gives_selected_self(&self, call: &Call) -> bool {
        self.module
            .selected_self(call, Slot::Output)
            .is_some_and(|own| self.module.held_reference(own))
    }

    /// Whether a call at `span` is handed a shared reference to `pointee` it may give back: one
    /// nested in an argument, or one an argument is that the callee takes as a value of a type
    /// parameter of its own.
    pub(crate) fn handed_reference(
        &self,
        pointee: &Type,
        arguments: &[Expression],
        span: SpanId,
    ) -> bool {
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
            // What a callable gives, as `map`'s closure does, is placed where its code made it.
            if let Type::Function { output, .. } = argument.ty.peel_references() {
                output.shared_pointees(&mut held);
            }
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
        for (position, (declared, argument)) in
            callee.parameter_types().iter().zip(arguments).enumerate()
        {
            if !declared.mentions_parameters() {
                continue;
            }
            self.called_by(Some((*symbol, position)), argument, span);
            let mut nested = Vec::new();
            match &argument.ty {
                Type::Reference { pointee, .. } => pointee.shared_pointees(&mut nested),
                Type::Function { output: given, .. } => {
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
        let Some(enclosing) = self.enclosing() else {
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
        enclosing.hand(
            &receiving,
            (callable, &params),
            span,
            &|pointee| self.module.addressed_pointee(pointee),
            &mut self.module.context.addresses.borrow_mut(),
        );
    }

    /// Refuses, at `span`, what the generic function `call` calls gives nested in `output` of its
    /// references to a type parameter whose place it does not keep, which it gives as values.
    pub(crate) fn unkept_given(&self, call: &Call, output: &Type, span: SpanId) {
        let CallItem::Function(symbol) = &call.item else {
            return;
        };
        let Some((_, callee)) = self.module.context.index.function(*symbol) else {
            return;
        };
        let mut given = Vec::new();
        let mut declared = Vec::new();
        if matches!(output, Type::Reference { .. }) {
            return;
        }
        output.shared_pointees(&mut given);
        callee.output.shared_pointees(&mut declared);
        given.retain(|given| self.module.addressed_pointee(given));
        declared.retain(|declared| {
            matches!(declared, Type::Parameter(_)) && !self.module.addressed_pointee(declared)
        });
        for given in &given {
            for holder in &declared {
                self.module
                    .context
                    .addresses
                    .borrow_mut()
                    .through(holder.clone(), given.clone());
                self.unplaced(given, span);
            }
        }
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

    /// Whether the call at `span` is a getter of the standard library's whose elements the driver
    /// lays out, which the back end places what it gives in.
    pub(crate) fn placed_getter(&self, span: SpanId) -> bool {
        self.body.lays_out(span)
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

/// Whether one of `arguments` is moved into what the call gives as `output`, and holds a shared
/// reference to `pointee`: a reader the standard library makes of a slice, or of a `&mut` of
/// one, holds it on, where one a call reads through is not.
pub(crate) fn moved_in(pointee: &Type, arguments: &[Expression], output: &Type) -> bool {
    arguments.iter().any(|argument| {
        let mut held = Vec::new();
        argument.ty.shared_pointees(&mut held);
        held.contains(pointee) && holds_type(output, &argument.ty)
    })
}

/// Whether `outer` is `inner` or holds a value of it.
fn holds_type(outer: &Type, inner: &Type) -> bool {
    if outer == inner {
        return true;
    }
    match outer {
        Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => {
            holds_type(pointee, inner)
        }
        Type::Slice(element) | Type::Array { element, .. } => holds_type(element, inner),
        Type::Tuple(parts) | Type::Adt(_, parts, _) | Type::Std(_, parts) => {
            parts.iter().any(|part| holds_type(part, inner))
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Host(_) => false,
    }
}

/// Whether `item` gives a part of what a reader or a writer of the standard library's buffers, which
/// is its own whatever it reads, or an adapter of a reader, which holds the one it is handed.
pub(crate) fn gives_buffer(item: &CallItem) -> bool {
    match item {
        CallItem::Std(StdItem::Io(_)) => true,
        CallItem::TraitMethod {
            method: TraitMethodId::Std(method),
            ..
        } => matches!(method.trait_id, StdTrait::BufRead | StdTrait::IoRead),
        CallItem::Std(_)
        | CallItem::Host(_)
        | CallItem::Function(_)
        | CallItem::TraitMethod { .. } => false,
    }
}
