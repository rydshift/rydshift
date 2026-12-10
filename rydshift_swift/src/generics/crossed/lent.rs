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
            && let Some(lent) =
                self.lent_crossed_iterator(value, pointee, instantiation, span, deferred)
        {
            return Some(lent);
        }
        let (held, lent_by) = match declared {
            Type::Reference {
                mutable: true,
                pointee,
            } => match &**pointee {
                // A map whose keys hold what either side holds otherwise crosses them with its
                // values, hashing and comparing them crossed back; otherwise the copy is of its
                // values.
                Type::Std(StdType::HashMap | StdType::BTreeMap, parts)
                    if let Some(key) = parts.first()
                        && self.module.held_otherwise(key, instantiation) =>
                {
                    (parts.get(1), LentBy::Keyed(key.clone()))
                }
                Type::Std(StdType::HashMap, parts) => (parts.get(1), LentBy::Toward),
                Type::Std(StdType::BTreeMap, parts) => (parts.get(1), LentBy::BothWays),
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
                | Type::RawPointer { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::Adt(..)
                | Type::Std(..)
                | Type::TraitObject(_)
                | Type::Host(_) => return None,
            },
            Type::Std(StdType::HashEntry(_) | StdType::BTreeEntry(_), parts)
                if let Some(key) = parts.first()
                    && self.module.held_otherwise(key, instantiation) =>
            {
                (parts.get(1), LentBy::Keyed(key.clone()))
            }
            Type::Std(StdType::HashEntry(_), parts) => (parts.get(1), LentBy::Toward),
            // A tree's copy drops what it drops crossed back, as the tree would.
            Type::Std(StdType::BTreeEntry(_), parts) => (parts.get(1), LentBy::BothWays),
            Type::Unit
            | Type::RawPointer { .. }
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
        if !matches!(lent_by, LentBy::Keyed(_)) && !self.module.held_otherwise(held, instantiation)
        {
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
        let (lending, taking, lent_with, taken_with) = match lent_by {
            LentBy::Toward => ("lent", "takeBack", vec![there], vec![back]),
            LentBy::BothWays => ("lent", "takeBack", vec![there, back.clone()], vec![back]),
            LentBy::Keyed(key) => {
                let key_there = self.placed_crossing(&key, instantiation, Toward::Callee, span)?;
                let key_back = self.placed_crossing(&key, instantiation, Toward::Caller, span)?;
                (
                    "lentKeyed",
                    "takeBackKeyed",
                    vec![key_there, key_back.clone(), there, back.clone()],
                    vec![key_back, back],
                )
            }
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
                        .member(lending)
                        .call(lent_with),
                ),
            },
        ];
        let mut taken = vec![SwiftExpression::name(&lent)];
        taken.extend(taken_with);
        let written = vec![Statement::Expression(
            SwiftExpression::name(&original).member(taking).call(taken),
        )];
        deferred.push(Deferred { made, written });
        Some(SwiftExpression::name(&lent))
    }

    /// `value`, an entry generic code gives back of a copy of the caller's table or tree, as the
    /// entry of the same bucket, pair or edge of the caller's, whose keys are of `key` and values
    /// of `held`.
    pub(super) fn entry_given_back(
        &mut self,
        value: &SwiftExpression,
        (key, held): (&Type, &Type),
        instantiation: &Instantiation,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let taken = SwiftExpression::Metatype(self.ty(&instantiation.instantiated(held), span)?);
        if !self.module.held_otherwise(key, instantiation) {
            return Some(value.clone().member("givenBack").call(vec![taken]));
        }
        let key_back = self.placed_crossing(key, instantiation, Toward::Caller, span)?;
        Some(
            value
                .clone()
                .member("givenBackKeyed")
                .call(vec![key_back, taken]),
        )
    }
}

/// What the copy lent of a collection or an entry is made with: the crossing toward the callee,
/// or that and the crossing back, where the copy drops values as the original would, or those of
/// its keys of `Keyed`'s type and of its values both, where its keys hold what either side holds
/// otherwise.
enum LentBy {
    Toward,
    BothWays,
    Keyed(Type),
}
