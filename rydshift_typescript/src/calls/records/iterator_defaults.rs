//! The record of `Default` of a standard iterator: what a collection's makes of nothing, and an
//! adapter of the records of the defaults of the standard iterators it adapts.

use oxc_ast::ast::{Expression as JsExpression, TSType};
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::iterator_type::{Lender, Owner, StdIterator};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::iterator::FuseEnd;
use super::super::super::runtime::iterator_defaults::IterDefault;
use crate::decisions::IntegerHolding;

/// What a collection's iterator `ty` makes by `Default`, and the name its record hands the
/// runtime's iterator of a deque's or a list's, where it is one.
fn collection_default(ty: &Type) -> Option<(IterDefault, Option<&'static str>)> {
    let iterated = |kinds: &[StdIterator]| matches!(ty, Type::Std(StdType::Iterated(kind), _) if kinds.contains(kind));
    let deque = |lender: Lender| iterated(&[StdIterator::Borrowing(lender)]);
    if deque(Lender::VecDeque) {
        return Some((IterDefault::Deque, Some("Iter")));
    }
    if deque(Lender::VecDequeMut) {
        return Some((IterDefault::Deque, Some("IterMut")));
    }
    if deque(Lender::LinkedList) {
        return Some((IterDefault::List, Some("Iter")));
    }
    if deque(Lender::LinkedListMut) {
        return Some((IterDefault::List, Some("IterMut")));
    }
    if iterated(&[StdIterator::Owning(Owner::LinkedList)]) {
        return Some((IterDefault::List, Some("IntoIter")));
    }
    if iterated(&[
        StdIterator::Owning(Owner::Array),
        StdIterator::Owning(Owner::BinaryHeap),
        StdIterator::Owning(Owner::BTreeSet),
        StdIterator::Owning(Owner::HashSet),
        StdIterator::Borrowing(Lender::BinaryHeap),
        StdIterator::Borrowing(Lender::BTreeSet),
        StdIterator::Borrowing(Lender::HashSet),
        StdIterator::Borrowing(Lender::MapMut),
        StdIterator::Borrowing(Lender::MapValuesMut),
    ]) || matches!(
        ty,
        Type::Std(
            StdType::HashMapIter | StdType::HashMapIntoIter | StdType::MapKeys | StdType::MapValues,
            _
        )
    ) {
        return Some((IterDefault::Listed, None));
    }
    if iterated(&[
        StdIterator::BTreeSetRange,
        StdIterator::Borrowing(Lender::BTreeMapRangeMut),
    ]) || matches!(ty, Type::Std(StdType::BTreeMapRange, _))
    {
        return Some((IterDefault::Ranged, None));
    }
    None
}

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `Default` of the standard iterator `bound` is of, where the runtime makes
    /// one: `None` where it is no such iterator, or adapts one that is not the standard
    /// library's.
    pub(super) fn iterator_default_record(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let ty = &bound.trait_ref.self_ty;
        let item = self.iterated(ty)?;
        if let Some((function, name)) = collection_default(ty) {
            let named = name.map(|name| self.js.string(name)).into_iter().collect();
            return Some(self.iter_default(function, vec![item], named));
        }
        let Type::Std(standard, arguments) = ty else {
            return None;
        };
        if *standard == StdType::MapIntoKeys || *standard == StdType::MapIntoValues {
            let function = if *standard == StdType::MapIntoKeys {
                IterDefault::IntoKeys
            } else {
                IterDefault::IntoValues
            };
            let entries = arguments
                .iter()
                .take(2)
                .map(|part| self.compile_type(part))
                .collect();
            return Some(self.iter_default(function, entries, Vec::new()));
        }
        let StdType::Iterated(kind) = standard else {
            return None;
        };
        if *kind == StdIterator::RepeatN {
            return Some(self.iter_default(IterDefault::RepeatN, vec![item], Vec::new()));
        }
        self.adapter_default_record(*kind, item, arguments, bound, span)
    }

    /// `Iter.<function><types>(arguments)`.
    fn iter_default(
        &self,
        function: IterDefault,
        types: Vec<TSType<'a>>,
        arguments: Vec<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.js.call_typed(
            self.runtime_member(RuntimeValue::Iter, function.as_str()),
            types,
            arguments,
        )
    }

    /// The record of `Default` of the adapter `kind` of `item`s, of the types `arguments` names:
    /// of the records of the defaults of what it adapts, each a standard iterator. `Fuse` and
    /// `Flatten` keep a `FusedIterator`, and `Cloned` clones by the `Clone` of its item.
    fn adapter_default_record(
        &self,
        kind: StdIterator,
        item: TSType<'a>,
        arguments: &[Type],
        bound: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let adapters = [
            StdIterator::Chain,
            StdIterator::Rev,
            StdIterator::Fuse,
            StdIterator::Copied,
            StdIterator::Cloned,
            StdIterator::Enumerate,
            StdIterator::Flatten,
        ];
        if !adapters.contains(&kind) {
            return None;
        }
        let adapted = kind.named_types().count().saturating_add(1);
        let count = if kind == StdIterator::Chain { 2 } else { 1 };
        let parts = arguments.get(adapted..adapted.saturating_add(count))?;
        let mut records = Vec::new();
        for part in parts {
            self.iterated(part)?;
            let made = self.nested_proof(bound, StdTrait::Default, part)?;
            records.push(self.trait_record(made, span)?);
        }
        let fused = bound
            .nested
            .iter()
            .any(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::FusedIterator));
        let source = parts.first()?;
        if kind == StdIterator::Flatten {
            let flattened = arguments.get(1)?;
            let making = bound.nested.iter().find(|nested| {
                nested.trait_ref.trait_id == TraitId::Std(StdTrait::IntoIterator)
                    && nested.trait_ref.self_ty == *flattened
            })?;
            let end = if fused {
                FuseEnd::Keeps
            } else {
                FuseEnd::Drops
            };
            records.push(self.js.string(end.as_str()));
            let into = self.iterable_into(making, span);
            let function = if into.is_some() {
                IterDefault::FlattenInto
            } else {
                IterDefault::Flatten
            };
            records.extend(into);
            records.extend(self.holds(flattened));
            let types = vec![self.compile_type(flattened), item];
            return Some(self.iter_default(function, types, records));
        }
        if kind == StdIterator::Enumerate {
            let function = match self.program.integers {
                IntegerHolding::Bigint => IterDefault::EnumerateWide,
                // The program holds what counts out of the runtime as a map that crosses it.
                IntegerHolding::Exact => IterDefault::CrossedEnumerate,
                IntegerHolding::Number => IterDefault::Enumerate,
            };
            return Some(self.iter_default(function, vec![self.iterated(source)?], records));
        }
        if kind == StdIterator::Cloned {
            let cloned = arguments.first()?;
            let cloning = self.nested_proof(bound, StdTrait::Clone, cloned)?;
            records.push(self.trait_record(cloning, span)?);
        }
        let function = if kind == StdIterator::Chain {
            IterDefault::Chain
        } else if kind == StdIterator::Rev {
            IterDefault::Rev
        } else if kind == StdIterator::Copied {
            IterDefault::Copied
        } else if kind == StdIterator::Cloned {
            IterDefault::Cloned
        } else if fused {
            IterDefault::FuseFused
        } else {
            IterDefault::Fuse
        };
        Some(self.iter_default(function, vec![item], records))
    }

    /// The proof among those `bound` nests that `ty` implements `trait_id`.
    fn nested_proof<'proof>(
        &self,
        bound: &'proof Proof,
        trait_id: StdTrait,
        ty: &Type,
    ) -> Option<&'proof Proof> {
        bound.nested.iter().find(|nested| {
            nested.trait_ref.trait_id == TraitId::Std(trait_id) && nested.trait_ref.self_ty == *ty
        })
    }
}
