//! What calls give and are handed of addressed references: the `Ref` a call gives back where it
//! is handed it, or where it is a function of the crate that keeps the place; the value code
//! that holds it as one gives; and the calls refused for giving, nested in what they give, one
//! made of no place the back end names; and the items a consumer reads as values.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::body::ElementLayout;
use rydshift_ir::call::{Call, CallItem, TraitId, TraitMethodId};
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::item::Item;
use rydshift_ir::places::{carried_back, changed_box};
use rydshift_ir::std_item::future::FutureFunction;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Ty, Type};

use super::super::super::TsCodegen;
use super::super::super::calls::string::placed_text::holds_text_pieces;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::iterator::IterMethod;
use super::signatures::Slot;

impl<'a> TsCodegen<'_, 'a> {
    /// Whether the constant `symbol`, which is an addressed reference where it is read, is given as
    /// its `Ref`: one of a module is, and one a trait or an impl declares is as the crate that
    /// declares it writes its type.
    pub(super) fn constant_gives_ref(&self, symbol: SymbolId) -> bool {
        let declared = match self.index.item_of(symbol) {
            Some(Item::Constant(_)) => return true,
            Some(Item::Trait(trait_item)) => trait_item
                .associated_constants
                .iter()
                .find(|constant| constant.symbol == symbol)
                .map(|constant| &constant.ty),
            Some(Item::Impl(implementation)) => implementation
                .associated_constants
                .iter()
                .find(|constant| constant.symbol == symbol)
                .map(|constant| &constant.ty),
            Some(Item::Adt(_) | Item::TypeAlias(_) | Item::Function(_)) | None => None,
        };
        match declared {
            Some(Type::Reference { pointee, .. }) => {
                self.addressed.crate_holds(symbol.krate, pointee) && self.held_by_value(pointee)
            }
            // One of a type parameter's or an associated type is what that stands for here.
            Some(_) => true,
            None => false,
        }
    }

    /// Whether the call `call` gives the addressed reference `output` as its `Ref`.
    pub(super) fn gives_ref(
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
            CallItem::Function(symbol) => self.index.function(*symbol).is_some_and(|callee| {
                let declared = &callee.function.output;
                self.signature_ref(callee.function, Slot::Output, declared)
                    || matches!(declared, Type::Parameter(_) | Type::Projection { .. })
            }),
            CallItem::TraitMethod {
                method: TraitMethodId::User(method),
                ..
            } => self.requirement_ref(*method, Slot::Output, output),
            CallItem::Std(_)
            | CallItem::Host(_)
            | CallItem::TraitMethod {
                method: TraitMethodId::Std(_),
                ..
            } => {
                self.handed_reference(pointee, arguments, span)
                    || self.places_text(&call.item, arguments, output)
            }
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
                return self
                    .body
                    .get()
                    .is_some_and(|body| body.generic_operand(span, position));
            }
            // A search of text gives each piece where it lies in the text it searches, and any
            // other iterator of text what it holds, which is placed in a crate that places text.
            if *pointee == Type::Str
                && self.places_pieces()
                && (holds_text_pieces(&argument.ty)
                    || self
                        .yielded_item(&argument.ty)
                        .is_some_and(|item| is_text(&item)))
            {
                return true;
            }
            let mut held = Vec::new();
            argument.ty.shared_pointees(&mut held);
            // What a callable gives, as `map`'s closure does, is placed where its code made it.
            if let Type::Function { output, .. } = argument.ty.peel_references() {
                output.shared_pointees(&mut held);
            }
            // An iterator of a type parameter holds the items the parameter's bounds name.
            if matches!(
                argument.ty.peel_references(),
                Type::Parameter(_) | Type::Projection { .. } | Type::Adt(..)
            ) && let Some(item) = self.yielded_item(&argument.ty)
            {
                item.shared_pointees(&mut held);
            }
            held.contains(pointee)
        })
    }

    /// Refuses, at `span`, each reference to a value the crate reads the addresses of that a call
    /// made outside this generation gives without being handed it, as no borrow placed it: a
    /// mutable one anywhere in what it gives, and a shared one nested in it, which a getter of the
    /// standard library's places where the driver lays out what it gets from. A shared one the
    /// call gives on its own is followed where it is kept (`compile_addressed`).
    pub(crate) fn unplaced_given(
        &self,
        call: &Call,
        output: &Type,
        arguments: &[Expression],
        span: SpanId,
    ) {
        // What the standard library makes of nothing holds no reference: an empty collection, or
        // the box `vec!` writes its elements in.
        if arguments.is_empty() && matches!(call.item, CallItem::Std(_)) {
            return;
        }
        let mut given = Vec::new();
        output.mutable_pointees(&mut given);
        given.retain(|pointee| self.addressed_mutable_pointee(pointee));
        if changed_box(call, arguments).is_some_and(|boxed| self.changed_in_cell(boxed)) {
            given.clear();
        }
        let mut handed = Vec::new();
        for argument in arguments {
            argument.ty.mutable_pointees(&mut handed);
        }
        // A reference only written or read through where it is given has no address anything reads.
        let through = match output {
            Type::Reference { pointee, .. } if self.dereferenced_call(span) => {
                Some(pointee.as_ref())
            }
            _ => None,
        };
        // A string lends its text where its buffer lies (`lent_str`).
        let of_string = handed
            .iter()
            .any(|handed| matches!(handed, Type::Std(StdType::String, _)));
        for pointee in &given {
            if *pointee == Type::Str && of_string {
                continue;
            }
            if !handed.contains(pointee) && !self.placed_getter(span) && through != Some(pointee) {
                self.unplaced(pointee, span);
            }
        }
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
        shared.retain(|pointee| self.addressed_pointee(pointee));
        if matches!(
            call.item,
            CallItem::Std(StdItem::Future(FutureFunction::PinAsRef))
        ) && arguments
            .first()
            .is_some_and(|pin| self.placed_pin(pin).is_some())
        {
            return;
        }
        for pointee in &shared {
            if !self.handed_reference(pointee, arguments, span)
                && !self.placed_getter(span)
                && !self.given_as_values(call, pointee)
                && !self.given_kept(call, pointee)
            {
                self.unplaced(pointee, span);
            }
        }
    }

    /// Whether what `call` calls gives its references to `pointee` where they lie: those in a value of
    /// one of its type parameters as they were handed, those code of the crate's borrows as that
    /// placed them, and those it declares to a type parameter where it keeps the place of one.
    /// Notes that it would once it does, where it does not.
    fn given_kept(&self, call: &Call, pointee: &Type) -> bool {
        let (output, own) = match &call.item {
            CallItem::Function(symbol) => match self.index.function(*symbol) {
                Some(callee) => (&callee.function.output, self.addressed.alike(symbol.krate)),
                None => return false,
            },
            CallItem::TraitMethod {
                method: TraitMethodId::User(method),
                ..
            } => match self.declared_method(*method) {
                Some((_, declared)) => (&declared.output, self.addressed.alike(method.krate)),
                None => return false,
            },
            CallItem::TraitMethod { .. } | CallItem::Std(_) | CallItem::Host(_) => return false,
        };
        let mut declared = Vec::new();
        output.shared_pointees(&mut declared);
        if declared.is_empty() || own && !declared.iter().any(Type::mentions_parameters) {
            return true;
        }
        declared.retain(|declared| matches!(declared, Type::Parameter(_)));
        for declared in &declared {
            if !self.addressed.own().holds(declared) {
                self.addresses
                    .borrow_mut()
                    .through(declared.clone(), pointee.clone());
            }
        }
        !declared.is_empty()
            && declared
                .iter()
                .all(|declared| self.addressed.own().holds(declared))
    }

    /// Refuses, at `span`, a call of generic code that gives `output` handed addressed references
    /// nested in what it takes, which it may hold as the values they refer to and give back so, or
    /// a callable that gives one, which it takes the value of. One that takes one is called with the value, which has no place: a
    /// closure is refused where it reads that, and a function where it is made a value
    /// (`function_as_value`).
    pub(crate) fn unplaced_handed(
        &self,
        call: &Call,
        arguments: &[Expression],
        output: &Type,
        span: SpanId,
    ) {
        if let CallItem::TraitMethod {
            method: TraitMethodId::User(_),
            ..
        } = &call.item
        {
            for argument in arguments {
                self.called_by(None, argument, span);
            }
            return;
        }
        let CallItem::Function(symbol) = &call.item else {
            return;
        };
        let Some(callee) = self.index.function(*symbol) else {
            return;
        };
        for (position, (declared, argument)) in callee
            .function
            .parameter_types()
            .iter()
            .zip(arguments)
            .enumerate()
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
                        && self.addressed_pointee(pointee)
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
                // Text is the `Ref` of where it lies in whatever holds it, in a crate that places
                // it, and generic code is handed that.
                if pointee == Type::Str && self.places_pieces() {
                    continue;
                }
                if self.addressed_pointee(&pointee) && carried_back(&pointee, output, arguments) {
                    self.unplaced(&pointee, span);
                }
            }
        }
    }

    /// What a value of type `receiver` yields or holds, as `fed_item` says, or, of a type parameter,
    /// the item the scope's bounds fix its `Iterator` at.
    pub(crate) fn yielded_item(&self, receiver: &Type) -> Option<Type> {
        if let Some(item) = fed_item(receiver) {
            return Some(item);
        }
        let iterator = receiver.peel_references();
        // An iterator of the program's yields what its impl says.
        if let Type::Adt(..) = iterator {
            let item = Type::Projection {
                trait_ref: Box::new(TraitRef {
                    trait_id: TraitId::Std(StdTrait::Iterator),
                    self_ty: iterator.clone(),
                    arguments: Vec::new(),
                }),
                associated: AssociatedTypeId::Std(StdAssociatedType::Item),
            };
            let yielded = self.concrete_projections(&item);
            return (yielded != item).then_some(yielded);
        }
        if !matches!(iterator, Type::Parameter(_) | Type::Projection { .. }) {
            return None;
        }
        let item_of = |trait_id: StdTrait, self_ty: &Type| {
            self.fixed_projection(&Type::Projection {
                trait_ref: Box::new(TraitRef {
                    trait_id: TraitId::Std(trait_id),
                    self_ty: self_ty.clone(),
                    arguments: Vec::new(),
                }),
                associated: AssociatedTypeId::Std(StdAssociatedType::Item),
            })
        };
        // The iterator an iterable makes yields the iterable's items.
        let iterable = match iterator {
            Type::Projection {
                trait_ref,
                associated: AssociatedTypeId::Std(StdAssociatedType::IntoIter),
            } if trait_ref.trait_id == TraitId::Std(StdTrait::IntoIterator) => &trait_ref.self_ty,
            iterable => iterable,
        };
        item_of(StdTrait::Iterator, iterator).or_else(|| item_of(StdTrait::IntoIterator, iterable))
    }

    /// `iterator`, the runtime's iterator of items of type `item`, as one of the values they refer
    /// to where they are addressed references, which it holds as their `Ref`s.
    pub(crate) fn read_items(&self, iterator: JsExpression<'a>, item: &Type) -> JsExpression<'a> {
        if !self.addressed_reference(item) {
            return iterator;
        }
        self.js.call(
            self.runtime_member(RuntimeValue::Iter, IterMethod::Map.as_str()),
            [iterator, self.runtime(RuntimeValue::Deref)],
        )
    }

    /// The size and alignment of the elements of the row the driver lays out at `span`.
    pub(crate) fn row_layout(&self, span: SpanId) -> Option<[JsExpression<'a>; 2]> {
        match self.layout_at(span)? {
            ElementLayout::Row { size, align } => Some([size, align]),
            ElementLayout::Entries { .. }
            | ElementLayout::Nodes { .. }
            | ElementLayout::Payloads { .. } => None,
        }
    }

    /// The literal `text` at `span`, as the `Ref` of where it lies: in storage the module reserves
    /// once for it, as Rust's literal lies in the program's data wherever it is read.
    pub(super) fn literal_text(&self, text: &str, span: SpanId) -> JsExpression<'a> {
        let key = format!("literal:{}:{}", span.krate.0, span.index);
        let known = self
            .hoisted_pointers
            .borrow()
            .iter()
            .find(|(hoisted, _)| *hoisted == key)
            .map(|(_, name)| name.clone());
        let name = known.unwrap_or_else(|| {
            // Module-level, named by the literal, as no name of the program's can be.
            let name = format!("literal${}_{}", span.krate.0, span.index);
            let reserved = self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "storage"),
                [self.js.bigint(&text.len().to_string())],
            );
            self.object_registrations
                .borrow_mut()
                .push(self.js.let_decl(&name, None, Some(reserved), true));
            self.hoisted_pointers.borrow_mut().push((key, name.clone()));
            name
        });
        self.js.call(
            self.runtime_member(RuntimeValue::Str, "literalText"),
            [self.js.string(text), self.js.ident(&name)],
        )
    }

    /// Whether the call at `span` is a getter of the standard library's whose elements the driver
    /// lays out, which the back end places what it gives in.
    pub(crate) fn placed_getter(&self, span: SpanId) -> bool {
        self.body.get().is_some_and(|body| body.lays_out(span))
    }
}

/// What a value of type `receiver`, an iterator, an `Option`, a `Result` or a `Ref`, yields, holds
/// or lends.
fn fed_item(receiver: &Type) -> Option<Type> {
    if let Some(item) = receiver.iterator_item() {
        return Some(item.clone());
    }
    let receiver = receiver.peel_references();
    if let Type::Std(StdType::Option | StdType::Result, held) = receiver {
        return held.first().cloned();
    }
    // An iterator over what a slice or an option holds lends each, and `Ref::map`'s closure is
    // handed a reference to what the guard lends.
    if let Type::Std(
        StdType::Ref | StdType::SliceIter | StdType::OptionIter | StdType::MapKeys,
        held,
    ) = receiver
    {
        return held.first().map(|held| Type::Reference {
            mutable: false,
            pointee: Ty::new(held.clone()),
        });
    }
    None
}

/// Whether `ty` is a shared reference to text.
fn is_text(ty: &Type) -> bool {
    matches!(ty, Type::Reference { mutable: false, pointee } if **pointee == Type::Str)
}
