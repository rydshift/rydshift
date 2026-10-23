//! `for` loops, and the drops of the items they take.

use oxc_ast::ast::{BinaryOperator, Statement};

use super::TsCodegen;
use crate::codegen::traits::Codegen;
use crate::codegen::typescript::body::Dest;
use crate::codegen::typescript::calls::vec::element_of;
use crate::codegen::typescript::runtime::RuntimeValue;
use crate::codegen::typescript::runtime::collection_method::collection_member;
use crate::codegen::typescript::runtime::iterator::IteratorMethod;
use crate::codegen::typescript::runtime::javascript::{ArrayMember, JavaScriptGlobal};
use crate::codegen::typescript::runtime::vec::VecMethod;
use crate::codegen::typescript::types::boxed_mutable_reference;
use crate::ir::call::Proof;
use crate::ir::expression::Expression;
use crate::ir::item::Param;
use crate::ir::std_item::StdType;
use crate::ir::std_item::collection_method::CollectionOperation;
use crate::ir::symbol::TargetId;
use crate::ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    pub(in crate::codegen::typescript) fn for_loop(
        &self,
        id: TargetId,
        item: &Param,
        iterable: &Expression,
        body: &Expression,
        iterator: Option<&Proof>,
    ) {
        let js = &self.js;
        let owned = owned_items(&iterable.ty).filter(|owned| self.needs_drop(&owned.element));
        let table = hasher_state(&iterable.ty);
        // A hash map or set the loop takes drops what made its hashers there; what is left to
        // drop is its items.
        let owning_iterator = owned.is_none() && table.is_none() && self.needs_drop(&iterable.ty);
        let compiled = self.compile_expr(iterable);
        let compiled = match table.filter(|(_, state)| self.needs_drop(state)) {
            Some((namespace, state)) => {
                let name = self.spill("table", compiled, &iterable.ty);
                let held = js.call(
                    self.runtime_member(namespace, collection_member(CollectionOperation::Hasher)),
                    [js.ident(&name)],
                );
                if let Some(drop) = self.drop_statement(state, held, iterable.span) {
                    self.push(drop);
                }
                js.ident(&name)
            }
            None => compiled,
        };
        let by_reference = matches!(
            &iterable.ty,
            Type::Reference { mutable: true, pointee }
                if element_of(pointee).is_some_and(|held| boxed_mutable_reference(held, self.index))
        );
        let compiled = if by_reference {
            js.call(
                self.runtime_member(RuntimeValue::Vec, VecMethod::IterMut.as_str()),
                [compiled],
            )
        } else {
            compiled
        };
        // An iterator of this crate is held by the loop, which steps it through its record.
        let (compiled, held) =
            match iterator.and_then(|proof| self.iterator_record(proof, iterable.span)) {
                Some(record) => {
                    let name = self.spill("iterator", compiled, &iterable.ty);
                    let stepped = js.call(
                        self.runtime_member(
                            RuntimeValue::Iter,
                            IteratorMethod::from_record(self.krate.program.pointer_sized).as_str(),
                        ),
                        [js.ident(&name), record],
                    );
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
                .drop_statement(&iterable.ty, js.ident(&iterator), iterable.span)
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
                &Type::Std(StdType::Vec, vec![owned.element.clone()]),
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
            .drop_statement(&owned.element, js.ident(&rest), iterable.span)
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
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Adt(_, _)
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

/// The items of a collection a `for` loop iterates by value, and so owns.
fn owned_items(ty: &Type) -> Option<OwnedItems> {
    let (element, array) = match ty {
        Type::Array { element, .. } => (element.as_ref().clone(), true),
        Type::Std(StdType::Vec, arguments) => (arguments.first()?.clone(), true),
        Type::Std(
            StdType::VecDeque | StdType::HashSet | StdType::BTreeSet | StdType::BinaryHeap,
            arguments,
        ) => (arguments.first()?.clone(), false),
        Type::Std(StdType::HashMap | StdType::BTreeMap, arguments) => {
            (Type::Tuple(arguments.get(..2)?.to_vec()), false)
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::Tuple(_)
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Adt(_, _)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Std(_, _) => return None,
    };
    Some(OwnedItems { element, array })
}
