//! A `for` loop over values with a destructor, as Rust's desugars it: the iterator the loop
//! takes is the loop's, dropped once the loop ends, as a panic unwinds through it and on each way
//! out of it, and each item is the body's, dropped where the body ends unless it moves.

use rydshift_ir::call::Proof;
use rydshift_ir::expression::Expression;
use rydshift_ir::item::Param;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::TargetId;
use rydshift_ir::types::Type;

use super::{BoundParam, Iterated, Place, into_iterator_argument};
use crate::body::owned::Layer;
use crate::body::{Dest, Lowering, Target};
use crate::swift::Statement;

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn owned_loop(
        &mut self,
        id: TargetId,
        item: &'ir Param,
        iterable: &'ir Expression,
        body: &'ir Expression,
        iterator: Option<&'ir Proof>,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let span = iterable.span;
        // A vector or an array given up is stepped by the runtime's iterator of its elements,
        // which drops those a loop that ends early leaves.
        let iterated = if matches!(iterable.ty, Type::Array { .. } | Type::Std(StdType::Vec, _)) {
            let value = self.value(iterable, out)?;
            let made = self.iterator_of(value, &iterable.ty, &[], span)?;
            Iterated::Stepped(self.spill(made, out))
        } else {
            self.iterated(iterable, iterator, out)?
        };
        let (next, dropped) = match iterated {
            Iterated::Stepped(stepped) => {
                let dropped = if self.module.has_glue(&iterable.ty, span)? {
                    vec![Statement::Expression(
                        stepped.clone().member("drop").call(Vec::new()).tried(),
                    )]
                } else {
                    Vec::new()
                };
                (stepped.member("next").call(Vec::new()).tried(), dropped)
            }
            Iterated::Next { proof, place } => {
                let witness = self.witness(proof, span)?;
                let (receiver, dropped) = match place {
                    Place::Owned(variable) => {
                        let taken = into_iterator_argument(iterable).unwrap_or(iterable);
                        let dropped = self.module.drop_value(&taken.ty, variable.clone(), span)?;
                        (self.mutable_variable(variable, &taken.ty, span)?, dropped)
                    }
                    Place::Borrowed(reference) => (reference, Vec::new()),
                };
                (witness.member("next").call(vec![receiver]).tried(), dropped)
            }
            Iterated::Elements(_) | Iterated::Places(_) | Iterated::Integers(_) => {
                self.module.error(
                    span,
                    "rydshift: an owned loop reached an iteration form without owned cleanup",
                );
                return None;
            }
        };
        let held = if dropped.is_empty() {
            Vec::new()
        } else {
            vec![("iterator".to_owned(), dropped)]
        };
        let label = self.label();
        let item_type = self.ty(&item.ty, item.span)?;
        self.owning_values(held, span, out, |lowering, inner| {
            // What a jump to the loop leaves is its body's: the iterator ends with the loop.
            lowering.targets.insert(
                id,
                Target {
                    label: label.clone(),
                    value: Dest::Discard,
                    broken: false,
                    depth: lowering.drop_depth(),
                },
            );
            let BoundParam {
                name: bound,
                mut statements,
                bindings,
            } = lowering.bound_param(item)?;
            // An item no pattern binds is still the body's to drop.
            let name = if bound == "_" {
                lowering.fresh("item")
            } else {
                bound
            };
            let holder = if lowering.variable(item.local) {
                lowering.local(item.local, item.span)?
            } else {
                name.clone()
            };
            let _ = lowering.owning_layers(
                vec![
                    Layer::parameter(item.local, holder, item.span),
                    Layer::bindings(bindings),
                ],
                item.span,
                &mut statements,
                |lowering, inner| lowering.lower_into(body, &Dest::Discard, inner),
            );
            inner.push(Statement::WhileLet {
                label: Some(label),
                name,
                ty: item_type,
                value: next,
                body: statements,
            });
            lowering.targets.remove(&id);
            Some(())
        })
    }
}
