//! `for` loops, and the drops of the items they take.

use oxc_ast::ast::{BinaryOperator, Statement};

use super::TsCodegen;
use crate::codegen::traits::Codegen;
use crate::codegen::typescript::body::Dest;
use crate::codegen::typescript::calls::vec::element_of;
use crate::codegen::typescript::runtime::RuntimeValue;
use crate::codegen::typescript::runtime::iterator::IteratorMethod;
use crate::codegen::typescript::runtime::javascript::ArrayMember;
use crate::codegen::typescript::runtime::vec::VecMethod;
use crate::codegen::typescript::types::boxed_mutable_reference;
use crate::ir::call::Proof;
use crate::ir::expression::Expression;
use crate::ir::pattern::{BindingRead, Pattern};
use crate::ir::std_item::StdType;
use crate::ir::symbol::TargetId;
use crate::ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    pub(in crate::codegen::typescript) fn for_loop(
        &self,
        id: TargetId,
        pattern: &Pattern,
        iterable: &Expression,
        body: &Expression,
        iterator: Option<&Proof>,
    ) {
        let js = &self.js;
        let owned = owned_element(&iterable.ty).filter(|element| self.needs_drop(element));
        let mut drop_locals = Vec::new();
        self.pattern_drop_locals(pattern, &mut drop_locals);
        let binds_droppable = drop_locals.iter().any(|local| {
            self.body
                .get()
                .and_then(|body| body.local(*local))
                .is_some_and(|declared| self.needs_drop(&declared.ty))
        });
        let owning_iterator = owned.is_none() && self.needs_drop(&iterable.ty);
        if owned.is_none() && binds_droppable && !owning_iterator {
            // Items with drop glue from an iterator that does not say what it owns: the ones
            // it still holds when the loop ends early could not be dropped.
            self.error(
                iterable.span,
                "rydshift: a `for` loop over values with drop glue from this iterator is not generated yet",
            );
        }
        if owned.is_some()
            && !matches!(
                pattern,
                Pattern::Binding {
                    read: BindingRead::Move,
                    ..
                }
            )
        {
            self.error(
                iterable.span,
                "rydshift: a `for` loop that takes apart values with drop glue is not generated yet",
            );
        }
        let compiled = self.compile_expr(iterable);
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
        let (compiled, held) = match iterator
            .and_then(|proof| self.iterator_record(proof, iterable.span))
        {
            Some(record) => {
                let name = self.spill("iterator", compiled, &iterable.ty);
                let stepped = js.call(
                    self.runtime_member(RuntimeValue::Iter, IteratorMethod::FromRecord.as_str()),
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
        // The bindings are declared ahead of the `try` whose `finally` drops them.
        let mut statements = self.collect(|| self.bind_pattern_value(pattern, js.ident(&element)));
        let body = self.collect(|| self.expression_into(body, &Dest::Discard));
        statements.extend(self.wrap_local_drops(&drop_locals, body));
        self.break_targets.borrow_mut().remove(&id);
        let Some(element_ty) = owned else {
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
            self.push(js.try_finally(vec![looped], finalizer));
            return;
        };
        // The loop owns the items: those it has not handed to its body when it ends are
        // dropped, in order, however it ends.
        let items = self.spill("items", compiled, &iterable.ty);
        let taken = self.temp("taken");
        self.push(js.let_decl(&taken, None, Some(js.number(0.0)), false));
        statements.insert(0, self.advance(&taken));
        let looped = js.labeled(&label, js.for_of(&element, js.ident(&items), statements));
        let left = js.binary(
            js.ident(&taken),
            BinaryOperator::LessThan,
            js.member(js.ident(&items), ArrayMember::Length.as_str()),
        );
        let rest: Vec<Statement<'a>> = self
            .drop_statement(
                element_ty,
                js.index(js.ident(&items), js.ident(&taken)),
                iterable.span,
            )
            .into_iter()
            .chain(std::iter::once(self.advance(&taken)))
            .collect();
        self.push(js.try_finally(vec![looped], vec![js.while_stmt(left, rest)]));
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

/// The element type of a collection a `for` loop iterates by value as an array.
fn owned_element(ty: &Type) -> Option<&Type> {
    match ty {
        Type::Array { element, .. } => Some(element),
        Type::Std(StdType::Vec, arguments) => arguments.first(),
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
        | Type::Std(_, _) => None,
    }
}
