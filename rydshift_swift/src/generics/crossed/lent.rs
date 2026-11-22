//! A collection lent mutably, or an entry of a map handed, to generic code that holds its values
//! otherwise: a copy of it, each value crossed, which the original takes back, each value
//! crossed back, as the call ends and with it the borrow; and an entry generic code gives back of
//! a map's copy, which is the entry of the same bucket of the caller's table
//! (`HashMapLent.swift`, `BTreeEntryLent.swift`, `MapsLent.swift`). An iterator lent mutably is a crossing of it
//! (`iterators.rs`).

use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{Instantiation, Toward};
use crate::body::Lowering;
use crate::calls::passed::Deferred;
use crate::swift::{Expression as SwiftExpression, Statement};

impl Lowering<'_, '_> {
    /// `value`, of `declared`, handed to the callee as the copy lent of it, which the call takes
    /// back where it ends: nothing where `declared` is no collection lent mutably and no entry.
    pub(in crate::generics) fn lent_taken_back(
        &mut self,
        value: &SwiftExpression,
        declared: &Type,
        instantiation: &Instantiation,
        span: SpanId,
        deferred: &mut Vec<Deferred>,
    ) -> Option<Option<SwiftExpression>> {
        if let Type::Reference {
            mutable: true,
            pointee,
        } = declared
            && self.module.held_otherwise(pointee, instantiation)
            && let Some(lent) = self.lent_iterator(value, pointee, instantiation, span, deferred)
        {
            return Some(lent);
        }
        let (held, lent_by) = match declared {
            Type::Reference {
                mutable: true,
                pointee,
            } => match &**pointee {
                // A map's keys cross with it only where they hold nothing either side holds
                // otherwise; the copy is of its values.
                Type::Std(StdType::HashMap, parts)
                    if parts
                        .first()
                        .is_some_and(|key| !self.module.held_otherwise(key, instantiation)) =>
                {
                    (parts.get(1), LentBy::Toward)
                }
                Type::Std(StdType::BTreeMap, parts)
                    if parts
                        .first()
                        .is_some_and(|key| !self.module.held_otherwise(key, instantiation)) =>
                {
                    (parts.get(1), LentBy::BothWays)
                }
                Type::Std(StdType::Vec, parts) => (parts.first(), LentBy::Toward),
                // Each of these copies drops, compares or hashes what it holds crossed back.
                Type::Std(
                    StdType::VecDeque
                    | StdType::LinkedList
                    | StdType::BinaryHeap
                    | StdType::HashSet
                    | StdType::BTreeSet,
                    parts,
                ) => (parts.first(), LentBy::BothWays),
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Parameter(_)
                | Type::Projection { .. }
                | Type::Reference { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::Adt(..)
                | Type::Std(..)
                | Type::TraitObject(_)
                | Type::Host(_) => return None,
            },
            Type::Std(StdType::HashEntry(_), parts) => (parts.get(1), LentBy::Toward),
            // A tree's copy drops what it drops crossed back, as the tree would.
            Type::Std(StdType::BTreeEntry(_), parts) => (parts.get(1), LentBy::BothWays),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::Adt(..)
            | Type::Std(..)
            | Type::TraitObject(_)
            | Type::Host(_) => return None,
        };
        let held = held?;
        if !self.module.held_otherwise(held, instantiation) {
            return None;
        }
        Some(self.lent_copy(value, held, instantiation, lent_by, span, deferred))
    }

    fn lent_copy(
        &mut self,
        value: &SwiftExpression,
        held: &Type,
        instantiation: &Instantiation,
        lent_by: LentBy,
        span: SpanId,
        deferred: &mut Vec<Deferred>,
    ) -> Option<SwiftExpression> {
        let there = self.placed_crossing(held, instantiation, Toward::Callee, span)?;
        let back = self.placed_crossing(held, instantiation, Toward::Caller, span)?;
        let lent_with = match lent_by {
            LentBy::Toward => vec![there],
            LentBy::BothWays => vec![there, back.clone()],
        };
        let original = self.fresh("original");
        let lent = self.fresh("lent");
        let made = vec![
            Statement::Let {
                name: original.clone(),
                ty: None,
                value: Some(value.clone()),
            },
            Statement::Let {
                name: lent.clone(),
                ty: None,
                value: Some(
                    SwiftExpression::name(&original)
                        .member("lent")
                        .call(lent_with),
                ),
            },
        ];
        let written = vec![Statement::Expression(
            SwiftExpression::name(&original)
                .member("takeBack")
                .call(vec![SwiftExpression::name(&lent), back]),
        )];
        deferred.push(Deferred { made, written });
        Some(SwiftExpression::name(&lent))
    }

    /// `value`, an entry generic code gives back of a copy of the caller's table, as the entry
    /// of the same bucket of the caller's table, whose values are of `held`.
    pub(super) fn entry_given_back(
        &mut self,
        value: &SwiftExpression,
        held: &Type,
        instantiation: &Instantiation,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let taken = self.ty(&instantiation.instantiated(held), span)?;
        Some(
            value
                .clone()
                .member("givenBack")
                .call(vec![SwiftExpression::Metatype(taken)]),
        )
    }
}

/// What the copy lent of a map or an entry is made with: the crossing toward the callee, or that
/// and the crossing back, where the copy drops values as the original would.
#[derive(Clone, Copy)]
enum LentBy {
    Toward,
    BothWays,
}
