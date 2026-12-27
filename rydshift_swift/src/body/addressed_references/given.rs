//! What calls give and are handed of addressed references: the `MutRef` a call gives back where
//! it is handed it, or where it is a function of the crate that keeps the place; the value code
//! that holds it as one gives; the calls refused for giving, nested in what they give, one made
//! of no place the back end names; and the items a consumer reads as values.

use rydshift_ir::call::{Call, CallItem, TraitId, TraitMethodId};
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::places::carried_back;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::vec::VecFunction;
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
            if let Some(item) = self.bound_item(&argument.ty) {
                item.shared_pointees(&mut held);
            }
            held.contains(pointee)
        })
    }

    /// What `iterator`, a type parameter's value or an associated type's, yields, where the bounds in
    /// scope name it.
    fn bound_item(&self, iterator: &Type) -> Option<Type> {
        match iterator.peel_references() {
            iterator @ (Type::Parameter(_) | Type::Projection { .. }) => {
                self.fixed_projection(&iterator_item(iterator))
            }
            _ => None,
        }
    }

    /// What the standard library feeds a closure handed beside `receiver`: what that yields, holds
    /// or lends (`fed_item`).
    pub(crate) fn fed_by(&self, receiver: &Type) -> Option<Type> {
        fed_item(receiver).or_else(|| self.bound_item(receiver))
    }

    /// Refuses, at `span`, each `&mut` to a value the crate reads the addresses of that the call
    /// of `item` gives without being handed it, as no borrow placed it: a function generated
    /// with the crate's code gives what its body placed, where its result is generic over no parameter.
    pub(crate) fn unplaced_given(
        &self,
        item: &CallItem,
        output: &Type,
        arguments: &[Expression],
        span: SpanId,
    ) {
        let context = self.module.context;
        let callee = match item {
            CallItem::Function(symbol) if context.addressed.alike(symbol.krate) => {
                context.index.function(*symbol).map(|(_, callee)| callee)
            }
            _ => None,
        };
        // A leaked box lends its value where the box keeps it (`leaked_box`).
        if callee.is_some_and(|callee| !callee.output.mentions_parameters())
            || matches!(item, CallItem::Std(StdItem::Vec(VecFunction::BoxLeak)))
        {
            return;
        }
        let mut given = Vec::new();
        output.mutable_pointees(&mut given);
        given.retain(|pointee| self.module.addressed_pointee(pointee));
        // A getter of the standard library's places what it lends where the driver lays out
        // what it gets from, as it does what it gives shared.
        if given.is_empty() || self.placed_getter(span) {
            return;
        }
        let mut handed = Vec::new();
        for argument in arguments {
            argument.ty.mutable_pointees(&mut handed);
        }
        // A reference only written or read through where it is given has no address anything reads.
        let through = match output {
            Type::Reference { pointee, .. }
                if self.place_addresses.dereferenced.contains(&span) =>
            {
                Some(pointee.as_ref())
            }
            _ => None,
        };
        given.retain(|pointee| !handed.contains(pointee) && through != Some(pointee));
        if given.is_empty() {
            return;
        }
        // A function of the crate's gives what its body placed where it keeps the places of what
        // its result is generic over, and refuses it there otherwise: those are what is refused.
        if let Some(callee) = callee {
            let mut declared = Vec::new();
            callee.output.mutable_pointees(&mut declared);
            for pointee in declared {
                if !self.module.addressed_pointee(&pointee) {
                    self.unplaced(&pointee, span);
                }
            }
            return;
        }
        for pointee in given {
            self.unplaced(&pointee, span);
        }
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

    /// Whether the call at `span` is a getter of the standard library's whose elements the driver
    /// lays out, which the back end places what it gives in.
    pub(crate) fn placed_getter(&self, span: SpanId) -> bool {
        self.body.lays_out(span)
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
fn fed_item(receiver: &Type) -> Option<Type> {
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
