//! `for` loops, and the drops of the items they take.

use crate::types::dynamic::object_behind;
use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, Statement};
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::item::Param;
use rydshift_ir::std_item::collection_method::CollectionOperation;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::{SpanId, TargetId};
use rydshift_ir::types::{Type, Tys};

use super::TsCodegen;
use crate::body::Dest;
use crate::runtime::RuntimeValue;
use crate::runtime::collection_method::collection_member;
use crate::runtime::iterator::IteratorMethod;
use crate::runtime::javascript::{ArrayMember, JavaScriptGlobal};
use crate::runtime::option_result::OptionResultMethod;
use crate::types::boxed::boxed_mutable_reference;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn for_loop(
        &self,
        id: TargetId,
        item: &Param,
        (iterable, looped): (&Expression, SpanId),
        body: &Expression,
        iterator: Option<&Proof>,
    ) {
        if self.try_fast_for_loop(id, item, (iterable, looped), body) {
            return;
        }
        let js = &self.js;
        let owned = owned_items(&iterable.ty).filter(|owned| self.needs_drop(&owned.element));
        let table = hasher_state(&iterable.ty);
        // A hash map or set the loop takes drops what made its hashers there; what is left to
        // drop is its items.
        let payload = payload_namespace(&iterable.ty);
        let owning_iterator = owned.is_none()
            && table.is_none()
            && payload.is_none()
            && self.needs_drop(&iterable.ty);
        let compiled = self.compile_expr(iterable);
        let compiled = match payload {
            Some(namespace) => self.payload_items(compiled, &iterable.ty, namespace),
            None => compiled,
        };
        let compiled = match table.filter(|(_, state)| self.needs_drop(state)) {
            Some((namespace, state)) => {
                let name = self.spill("table", compiled, &iterable.ty);
                let held = js.call(
                    self.runtime_member(namespace, collection_member(CollectionOperation::Hasher)),
                    [js.ident(&name)],
                );
                if let Some(drop) = self.drop_statement(state, held) {
                    self.push(drop);
                }
                js.ident(&name)
            }
            None => compiled,
        };
        // A loop over a borrowed collection lends each item where it lies, where the crate reads
        // that, and one over a `&mut` of one lends each it holds as a value through a reference to
        // its place.
        let (compiled, placed) = match self.placed_items(compiled, iterable, looped) {
            Ok(placed) => (placed, true),
            Err(compiled) => (compiled, false),
        };
        let compiled = match lent_items(&iterable.ty)
            .filter(|(_, held)| !placed && boxed_mutable_reference(held, self.index))
        {
            Some((namespace, _)) => js.call(
                self.runtime_member(namespace, collection_member(CollectionOperation::IterMut)),
                [compiled],
            ),
            None => compiled,
        };
        // A `&mut` of an iterator is stepped as the iterator its borrows reach, by its own record.
        let (compiled, stepped_ty, iterator) = match (&iterable.ty, iterator) {
            (
                Type::Reference {
                    mutable: true,
                    pointee,
                },
                Some(proof),
            ) if object_behind(&iterable.ty)
                .is_none_or(|object| object.iterator_item().is_none()) =>
            {
                let reached = borrowed_iterator(proof);
                (
                    self.stepped_through(compiled, pointee),
                    &reached.trait_ref.self_ty,
                    Some(reached),
                )
            }
            _ => (compiled, &iterable.ty, iterator),
        };
        // An iterator of this crate is held by the loop, which steps it through its record.
        // A box of one is the iterator it holds, which it forwards what Rust's box forwards.
        let boxed = iterator.and_then(|proof| boxed_iterator(proof, stepped_ty));
        let (compiled, held) = match boxed
            .or(iterator)
            .and_then(|proof| self.iterator_record(proof, iterable.span))
        {
            Some(record) => {
                let name = self.spill("iterator", compiled, stepped_ty);
                let stepped = js.call(
                    self.runtime_member(
                        RuntimeValue::Iter,
                        IteratorMethod::from_record(self.program.integers).as_str(),
                    ),
                    [js.ident(&name), record],
                );
                let stepped = if boxed.is_some() {
                    js.call(
                        self.runtime_member(RuntimeValue::Iter, IteratorMethod::Boxed.as_str()),
                        [stepped],
                    )
                } else {
                    stepped
                };
                (stepped, Some(name))
            }
            // An iterator object, or a box of one, is stepped through its vtable, and held to
            // be dropped as itself.
            None if object_behind(&iterable.ty)
                .is_some_and(|object| object.iterator_item().is_some()) =>
            {
                let name = self.spill("iterator", compiled, &iterable.ty);
                let stepped =
                    self.stepped_iterator(js.ident(&name), &iterable.ty, &[], iterable.span);
                (stepped, Some(name))
            }
            None => (compiled, None),
        };
        let element = self.temp("item");
        let label = self.temp("loop");
        self.break_targets
            .borrow_mut()
            .insert(id, (label.clone(), Dest::Discard));
        let mut statements = self.bind_item(item, js.ident(&element), || {
            self.expression_into(body, &Dest::Discard);
        });
        self.break_targets.borrow_mut().remove(&id);
        let Some(owned) = owned else {
            if !owning_iterator {
                self.push(js.labeled(&label, js.for_of(&element, compiled, statements)));
                return;
            }
            // The loop owns the iterator, which drops the items it still holds when the loop
            // ends, however it ends.
            let (iterator, stepped) = match held {
                Some(name) => (name, compiled),
                None => {
                    let name = self.spill("iterator", compiled, &iterable.ty);
                    let stepped = js.ident(&name);
                    (name, stepped)
                }
            };
            let looped = js.labeled(&label, js.for_of(&element, stepped, statements));
            let finalizer = self
                .drop_statement(&iterable.ty, js.ident(&iterator))
                .into_iter()
                .collect();
            self.push(self.cleanup(vec![looped], finalizer));
            return;
        };
        // The loop owns the items: those it has not handed to its body when it ends are
        // dropped, in order, however it ends. A collection that is not an array hands them on
        // in the order it iterates them.
        let items = if owned.array {
            self.spill("items", compiled, &iterable.ty)
        } else {
            let gathered = js.call(
                js.path(&[JavaScriptGlobal::Array.as_str(), ArrayMember::From.as_str()]),
                [compiled],
            );
            self.spill(
                "items",
                gathered,
                &Type::Std(StdType::Vec, Tys::new(vec![owned.element.clone()])),
            )
        };
        let taken = self.temp("taken");
        self.push(js.let_decl(&taken, None, Some(js.number(0.0)), false));
        statements.insert(0, self.advance(&taken));
        let looped = js.labeled(&label, js.for_of(&element, js.ident(&items), statements));
        let rest = self.temp("rest");
        let left = js.call(
            js.member(js.ident(&items), ArrayMember::Slice.as_str()),
            [js.ident(&taken)],
        );
        let drops: Vec<Statement<'a>> = self
            .drop_statement(&owned.element, js.ident(&rest))
            .into_iter()
            .collect();
        // A hash table drops the items left in order until one panics, which leaves the rest.
        let left_dropped = if table.is_some() {
            js.for_of(&rest, left, drops)
        } else {
            self.each_dropped(left, &rest, drops)
        };
        self.push(self.cleanup(vec![looped], vec![left_dropped]));
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// `counter = counter + 1;`
    fn advance(&self, counter: &str) -> Statement<'a> {
        let js = &self.js;
        js.expr_stmt(js.assign(
            js.target_ident(counter),
            js.binary(js.ident(counter), BinaryOperator::Addition, js.number(1.0)),
        ))
    }
}

/// The state a hash map or set `ty` makes its hashers with, and the namespace that reads it.
fn hasher_state(ty: &Type) -> Option<(RuntimeValue, &Type)> {
    match ty {
        Type::Std(StdType::HashMap, arguments) => Some((RuntimeValue::HashMap, arguments.get(2)?)),
        Type::Std(StdType::HashSet, arguments) => Some((RuntimeValue::HashSet, arguments.get(1)?)),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Adt(..)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Std(_, _) => None,
    }
}

/// What a `for` loop takes out of a collection it iterates by value.
struct OwnedItems {
    element: Type,
    /// Whether the collection is an array already, or has its items gathered into one.
    array: bool,
}

/// The proof of `Iterator` of the iterator a box of `ty` holds, nested in `proof`, the box's.
fn boxed_iterator<'p>(proof: &'p Proof, ty: &Type) -> Option<&'p Proof> {
    let Type::Std(StdType::Box, held) = ty.peel_references() else {
        return None;
    };
    let held = held.first()?;
    proof.nested.iter().find(|nested| {
        nested.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator)
            && nested.trait_ref.self_ty == *held
    })
}

/// The runtime namespace of `ty`, behind any reference, where it is an option or a result, whose
/// items a loop takes through its iterator.
fn payload_namespace(ty: &Type) -> Option<RuntimeValue> {
    match ty.peel_references() {
        Type::Std(StdType::Option, _) => Some(RuntimeValue::Option),
        Type::Std(StdType::Result, _) => Some(RuntimeValue::Result),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Adt(..)
        | Type::Std(_, _)
        | Type::Parameter(_)
        | Type::Projection { .. } => None,
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The iterator a loop takes of `value`, an option or a result of `ty` in `namespace`: its
    /// `into_iter`, which drops a result's error, its `iter`, or its `iter_mut`.
    fn payload_items(
        &self,
        value: JsExpression<'a>,
        ty: &Type,
        namespace: RuntimeValue,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let parts = match ty.peel_references() {
            Type::Std(_, parts) => parts.as_slice(),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Parameter(_)
            | Type::Projection { .. } => &[],
        };
        let (method, mut arguments) = match ty {
            Type::Reference { mutable: false, .. } => (OptionResultMethod::Iter, vec![value]),
            Type::Reference { mutable: true, .. } => (
                OptionResultMethod::IterMut,
                vec![
                    value,
                    js.bool(
                        parts
                            .first()
                            .is_some_and(|held| boxed_mutable_reference(held, self.index)),
                    ),
                ],
            ),
            Type::Unit
            | Type::RawPointer { .. }
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Std(_, _)
            | Type::Parameter(_)
            | Type::Projection { .. } => (OptionResultMethod::IntoIter, vec![value]),
        };
        if method == OptionResultMethod::IntoIter
            && namespace == RuntimeValue::Result
            && let Some(error) = parts.get(1).and_then(|error| self.drop_function(error))
        {
            arguments.push(js.undefined());
            arguments.push(error);
        }
        js.call(self.runtime_member(namespace, method.as_str()), arguments)
    }
}

/// The namespace whose `iter_mut` a loop over `ty`, a `&mut` of a collection, steps, and what it
/// lends of each item: an element, or a map's value.
fn lent_items(ty: &Type) -> Option<(RuntimeValue, &Type)> {
    let Type::Reference {
        mutable: true,
        pointee,
    } = ty
    else {
        return None;
    };
    match pointee.as_ref() {
        Type::Array { element, .. } | Type::Slice(element) => Some((RuntimeValue::Vec, element)),
        Type::Std(StdType::Vec, arguments) => Some((RuntimeValue::Vec, arguments.first()?)),
        Type::Std(StdType::VecDeque, arguments) => {
            Some((RuntimeValue::VecDeque, arguments.first()?))
        }
        Type::Std(StdType::LinkedList, arguments) => {
            Some((RuntimeValue::LinkedList, arguments.first()?))
        }
        Type::Std(StdType::BTreeMap, arguments) => {
            Some((RuntimeValue::BTreeMap, arguments.get(1)?))
        }
        Type::Std(StdType::HashMap, arguments) => Some((RuntimeValue::HashMap, arguments.get(1)?)),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Adt(..)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Std(_, _) => None,
    }
}

/// The items of a collection a `for` loop iterates by value, and so owns.
fn owned_items(ty: &Type) -> Option<OwnedItems> {
    let (element, array) = match ty {
        Type::Array { element, .. } => (element.as_ref().clone(), true),
        Type::Std(StdType::Vec, arguments) => (arguments.first()?.clone(), true),
        Type::Std(
            StdType::VecDeque
            | StdType::HashSet
            | StdType::BTreeSet
            | StdType::BinaryHeap
            | StdType::LinkedList,
            arguments,
        ) => (arguments.first()?.clone(), false),
        Type::Std(StdType::HashMap | StdType::BTreeMap, arguments) => {
            (Type::Tuple(Tys::new(arguments.get(..2)?.to_vec())), false)
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Adt(..)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Std(_, _) => return None,
    };
    Some(OwnedItems { element, array })
}

/// The proof of the iterator the `&mut` borrows `proof` is of reach: the impl for `&mut I` is
/// `I`'s, which the proof nests.
fn borrowed_iterator(proof: &Proof) -> &Proof {
    let mut reached = proof;
    while let Type::Reference {
        mutable: true,
        pointee,
    } = &reached.trait_ref.self_ty
        && let Some(inner) = reached.nested.iter().find(|nested| {
            nested.trait_ref.trait_id == reached.trait_ref.trait_id
                && nested.trait_ref.self_ty == **pointee
        })
    {
        reached = inner;
    }
    reached
}
