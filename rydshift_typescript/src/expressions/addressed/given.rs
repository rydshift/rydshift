//! What calls give and are handed of addressed references: the `Ref` a call gives back where it
//! is handed it, or where it is a function of the crate that keeps the place; the value code
//! that holds it as one gives; and the calls refused for giving, nested in what they give, one
//! made of no place the back end names; and the items a consumer reads as values.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::body::ElementLayout;
use rydshift_ir::call::{Call, CallItem, TraitId, TraitMethodId};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Ty, Type};

use super::super::super::TsCodegen;
use super::super::super::calls::string::placed_text::holds_text_pieces;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::iterator::IterMethod;
use super::super::access::without_copy;
use super::signatures::Slot;

impl<'a> TsCodegen<'_, 'a> {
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
            held.contains(pointee)
        })
    }

    /// Refuses, at `span`, each reference to a value the crate reads the addresses of that a call
    /// made outside this generation gives without being handed it, as no borrow placed it: a
    /// mutable one anywhere in what it gives, and a shared one nested in it, which a getter of the
    /// standard library's places where the driver lays out what it gets from. A shared one the
    /// call gives on its own is followed where it is kept (`compile_addressed`).
    pub(crate) fn unplaced_given(&self, output: &Type, arguments: &[Expression], span: SpanId) {
        let mut given = Vec::new();
        output.mutable_pointees(&mut given);
        given.retain(|pointee| self.addressed_mutable_pointee(pointee));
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
        for pointee in &shared {
            if !self.handed_reference(pointee, arguments, span) && !self.placed_getter(span) {
                self.unplaced(pointee, span);
            }
        }
    }

    /// Refuses, at `span`, a call of generic code handed addressed references nested in what it
    /// takes, which it holds as the values they refer to, or a callable that takes or gives one,
    /// which it calls with and takes the values.
    pub(crate) fn unplaced_handed(&self, call: &Call, arguments: &[Expression], span: SpanId) {
        let CallItem::Function(symbol) = &call.item else {
            return;
        };
        let Some(callee) = self.index.function(*symbol) else {
            return;
        };
        for (declared, argument) in callee.function.parameter_types().iter().zip(arguments) {
            if !declared.mentions_parameters() {
                continue;
            }
            let mut nested = Vec::new();
            match &argument.ty {
                Type::Reference { pointee, .. } => pointee.shared_pointees(&mut nested),
                Type::Function { params, output, .. } => {
                    for ty in params.iter().chain(std::iter::once(output.as_ref())) {
                        if let Type::Reference {
                            mutable: false,
                            pointee,
                        } = ty
                        {
                            nested.push(pointee.as_ref().clone());
                        }
                    }
                }
                other => other.shared_pointees(&mut nested),
            }
            for pointee in nested {
                // Text is the `Ref` of where it lies in whatever holds it, in a crate that places
                // it, and generic code is handed that.
                if pointee == Type::Str && self.places_pieces() {
                    continue;
                }
                if self.addressed_pointee(&pointee) {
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
        if !matches!(iterator, Type::Parameter(_) | Type::Projection { .. }) {
            return None;
        }
        self.fixed_projection(&Type::Projection {
            trait_ref: Box::new(TraitRef {
                trait_id: TraitId::Std(StdTrait::Iterator),
                self_ty: iterator.clone(),
                arguments: Vec::new(),
            }),
            associated: AssociatedTypeId::Std(StdAssociatedType::Item),
        })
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

    /// The `Ref` of `place`, an element of a vector or a slice read by its position, which a borrow
    /// at `span` makes, placed in the row of elements the driver lays out. None for any other.
    pub(super) fn placed_element(
        &self,
        place: &Expression,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let [size, align] = self.element_row(place)?;
        let made = self.mutable_borrow(place, span);
        Some(self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "laidOutElement"),
            [made, size, align],
        ))
    }

    /// The size and alignment of the elements of the vector or the slice `place` is an element
    /// of, read by its position, as the driver lays them out.
    pub(crate) fn element_row(&self, place: &Expression) -> Option<[JsExpression<'a>; 2]> {
        let place = without_copy(place);
        if !matches!(place.kind, ExpressionKind::Index { .. }) {
            return None;
        }
        self.row_layout(place.span)
    }

    /// The size and alignment of the elements of the row the driver lays out at `span`.
    pub(crate) fn row_layout(&self, span: SpanId) -> Option<[JsExpression<'a>; 2]> {
        match self.body.get()?.element_layout(span)? {
            ElementLayout::Row { size, align } => Some([
                self.js.bigint(&size.to_string()),
                self.js.bigint(&align.to_string()),
            ]),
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
        self.body
            .get()
            .is_some_and(|body| body.element_layout(span).is_some())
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
    // `Ref::map`'s closure is handed a reference to what the guard lends.
    if let Type::Std(StdType::Ref, held) = receiver {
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
