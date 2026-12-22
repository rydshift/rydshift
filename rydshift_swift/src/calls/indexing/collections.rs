//! An index of a collection: a map's by its key, borrowed or owned, a deque's by its position.

use super::IndexSite;
use crate::body::Lowering;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

/// How an index of a collection looks for what it gives, and gives it.
pub(crate) struct Looked<'ir> {
    /// Where one of what is not there panics.
    pub(crate) location: Option<SwiftExpression>,
    /// The proof of `Index` a borrowed key is looked up by.
    pub(crate) proof: Option<&'ir Proof>,
    /// How the collection's elements lie, where the index gives the place of one.
    pub(crate) row: Option<SwiftExpression>,
}

impl<'ir> Lowering<'ir, '_> {
    /// `Index` of a deque at a position, or of a map at a key, which there must be.
    pub(crate) fn collection_index(
        &mut self,
        kind: CollectionKind,
        site: IndexSite<'ir>,
        looked: Looked<'ir>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let IndexSite { base, index, .. } = site;
        let Looked {
            location,
            proof,
            row,
        } = looked;
        match kind {
            CollectionKind::VecDeque | CollectionKind::HashMap | CollectionKind::BTreeMap => {}
            // A set, a heap and a list have no `Index`.
            CollectionKind::HashSet
            | CollectionKind::BTreeSet
            | CollectionKind::BinaryHeap
            | CollectionKind::LinkedList => {
                self.module
                    .error(span, "rydshift: an index of a collection that has none");
                return None;
            }
        }
        let mut values = self.operands([base, index].into_iter(), out)?.into_iter();
        let (Some(collection), Some(key)) = (values.next(), values.next()) else {
            self.module.error(
                span,
                "rydshift: an index with other than a base and a position",
            );
            return None;
        };
        let Some(location) = location else {
            self.module.error(
                span,
                "rydshift: a checked index without its caller location",
            );
            return None;
        };
        // A map's key may be looked up as one it borrows as: a `str` in a map of `String`s is one,
        // and any other is looked up by the borrow, hash, equality or order its impl of `Index`
        // is bound by.
        let key = match kind {
            CollectionKind::HashMap | CollectionKind::BTreeMap => {
                let parts = if let Type::Std(_, parts) = base.ty.peel_references() {
                    parts.as_slice()
                } else {
                    &[]
                };
                let owned_key = parts.first().map(Type::peel_references);
                let given = index.ty.peel_references();
                let text = matches!(
                    (owned_key, given),
                    (Some(Type::Std(StdType::String, _)), Type::Str)
                );
                if owned_key != Some(given) && !text {
                    let handed = Looked {
                        location: Some(location),
                        proof,
                        row,
                    };
                    return self.borrowed_index(kind, collection, key, handed, span);
                }
                let arguments = [base.clone(), index.clone()];
                self.key_argument(Some(key), &arguments, parts, span)?
            }
            CollectionKind::VecDeque
            | CollectionKind::HashSet
            | CollectionKind::BTreeSet
            | CollectionKind::BinaryHeap
            | CollectionKind::LinkedList => key,
        };
        let member = if row.is_some() {
            "indexPlaced"
        } else {
            "index"
        };
        let handed = [Some(key), row]
            .into_iter()
            .flatten()
            .map(Argument::unlabelled)
            .chain([Argument {
                label: Some("at".to_owned()),
                value: location,
            }])
            .collect();
        Some(collection.member(member).call_with(handed).tried())
    }

    /// `Index` of a map by a key its keys borrow as: `indexBorrowed`, by the witnesses of what
    /// its impl of `Index` is bound by.
    pub(super) fn borrowed_index(
        &self,
        kind: CollectionKind,
        collection: SwiftExpression,
        key: SwiftExpression,
        looked: Looked<'ir>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Looked {
            location,
            proof,
            row,
        } = looked;
        let (Some(proof), Some(location)) = (proof, location) else {
            self.module.error(
                span,
                "rydshift: a map indexed by a borrowed key without its impl of `Index`",
            );
            return None;
        };
        let traits: &[StdTrait] = if kind == CollectionKind::HashMap {
            &[
                StdTrait::View(ViewTrait::Borrow),
                StdTrait::Hash,
                StdTrait::PartialEq,
                StdTrait::BuildHasher,
            ]
        } else {
            &[StdTrait::View(ViewTrait::Borrow), StdTrait::Ord]
        };
        let mut handed = vec![Argument::unlabelled(key)];
        handed.extend(
            self.handed_witnesses(&proof.nested, traits, span)?
                .into_iter()
                .map(|witness| Argument::unlabelled(SwiftExpression::Metatype(witness))),
        );
        let member = if row.is_some() {
            "indexBorrowedPlaced"
        } else {
            "indexBorrowed"
        };
        handed.extend(row.map(Argument::unlabelled));
        handed.push(Argument {
            label: Some("at".to_owned()),
            value: location,
        });
        Some(collection.member(member).call_with(handed).tried())
    }
}
