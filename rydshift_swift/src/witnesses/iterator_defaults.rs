//! The witnesses of the standard library's `Default` of its iterators: what a collection's makes of
//! nothing, and an adapter of the defaults of the standard iterators it adapts, which Swift holds
//! as iterators of the runtime's.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::iterator_type::{Lender, Owner, StdIterator};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;
use crate::types;

/// The runtime's empty iterator a collection's iterator `ty` makes by `Default`, named in
/// `IterDefault`, where it is one.
fn collection_default(ty: &Type) -> Option<&'static str> {
    let iterated = |kinds: &[StdIterator]| matches!(ty, Type::Std(StdType::Iterated(kind), _) if kinds.contains(kind));
    if iterated(&[
        StdIterator::Borrowing(Lender::VecDeque),
        StdIterator::Borrowing(Lender::VecDequeMut),
    ]) {
        return Some("Deque");
    }
    if iterated(&[StdIterator::Borrowing(Lender::BinaryHeap)]) {
        return Some("Lent");
    }
    if iterated(&[
        StdIterator::Owning(Owner::BinaryHeap),
        StdIterator::Borrowing(Lender::LinkedList),
        StdIterator::Borrowing(Lender::LinkedListMut),
    ]) {
        return Some("Sequential");
    }
    if iterated(&[
        StdIterator::Owning(Owner::HashSet),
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
        return Some("Listing");
    }
    if iterated(&[
        StdIterator::BTreeSetRange,
        StdIterator::Borrowing(Lender::BTreeMapRangeMut),
    ]) || matches!(ty, Type::Std(StdType::BTreeMapRange, _))
    {
        return Some("Ranging");
    }
    if iterated(&[StdIterator::Owning(Owner::BTreeSet)]) {
        return Some("Tree");
    }
    None
}

/// The adapters whose `Default` the runtime makes of the defaults of what they adapt.
const ADAPTERS: [StdIterator; 7] = [
    StdIterator::Chain,
    StdIterator::Rev,
    StdIterator::Fuse,
    StdIterator::Copied,
    StdIterator::Cloned,
    StdIterator::Enumerate,
    StdIterator::Flatten,
];

impl SwiftCodegen<'_> {
    /// The witness of `Default` of the standard iterator `ty`, whose nested proofs `proof` holds,
    /// where it is one the runtime makes: `None` where `ty` is no such iterator.
    pub(super) fn iterator_default_witness(
        &self,
        ty: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        let item = types::iterators::yielded(ty)?;
        if let Some(name) = collection_default(ty) {
            return Some(self.iter_default(&item, name, Vec::new(), span));
        }
        let Type::Std(standard, arguments) = ty else {
            return None;
        };
        if *standard == StdType::MapIntoKeys || *standard == StdType::MapIntoValues {
            let keys = *standard == StdType::MapIntoKeys;
            let (name, other) = if keys {
                ("IntoKeys", arguments.get(1))
            } else {
                ("IntoValues", arguments.first())
            };
            return Some(other.and_then(|other| {
                let other = self.swift_type(other, Some(span))?;
                self.iter_default(&item, name, vec![other], span)
            }));
        }
        let StdType::Iterated(kind) = standard else {
            return None;
        };
        if *kind == StdIterator::RepeatN {
            return Some(self.iter_default(&item, "RepeatN", Vec::new(), span));
        }
        ADAPTERS
            .contains(kind)
            .then(|| self.adapter_default(*kind, &item, arguments, proof, span))
    }

    /// `IterDefault<item>.name<arguments>`.
    fn iter_default(
        &self,
        item: &Type,
        name: &str,
        arguments: Vec<SwiftType>,
        span: SpanId,
    ) -> Option<SwiftType> {
        Some(
            runtime_type(
                Runtime::IterDefault,
                vec![self.swift_type(item, Some(span))?],
            )
            .member(name, arguments),
        )
    }

    /// The witness of `Default` of the adapter `kind` of `item`s, of the types `arguments` names:
    /// the adapter of the defaults of what it adapts, each a standard iterator the runtime holds as
    /// one of its own. `Fuse` and `Flatten` keep a `FusedIterator`, and `Cloned` clones by the
    /// `Clone` of its item.
    fn adapter_default(
        &self,
        kind: StdIterator,
        item: &Type,
        arguments: &[Type],
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let adapted = kind.named_types().count().saturating_add(1);
        let count = if kind == StdIterator::Chain { 2 } else { 1 };
        let Some(parts) = arguments.get(adapted..adapted.saturating_add(count)) else {
            self.error(span, "rydshift: an adapter without the iterators it adapts");
            return None;
        };
        // An iterator of the crate's, or one a bound hands in, that an adapter holds is stepped
        // through its impl, which `Default` of the adapter is not handed.
        let mut sources = Vec::new();
        for part in parts {
            let Some(source) = types::iterators::yielded(part) else {
                return self
                    .unsupported(Some(span), "the standard library's `Default` of this type");
            };
            sources.push(source);
        }
        let mut witnesses = Vec::new();
        for part in parts {
            witnesses.push(self.nested_witness(proof, StdTrait::Default, part, span)?);
        }
        let fused = proof
            .nested
            .iter()
            .any(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::FusedIterator));
        let Some(source) = sources.first() else {
            self.error(span, "rydshift: an adapter without the iterators it adapts");
            return None;
        };
        if kind == StdIterator::Flatten {
            let inner = arguments.get(adapted.saturating_add(count));
            return self.flatten_default(item, source, inner, witnesses, proof, span);
        }
        if kind == StdIterator::Enumerate {
            return self.iter_default(source, "Enumerate", witnesses, span);
        }
        if kind == StdIterator::Cloned {
            witnesses.push(self.nested_witness(proof, StdTrait::Clone, item, span)?);
        }
        let name = if kind == StdIterator::Chain {
            "Chain"
        } else if kind == StdIterator::Rev {
            "Rev"
        } else if kind == StdIterator::Copied {
            "Copied"
        } else if kind == StdIterator::Cloned {
            "Cloned"
        } else if fused {
            "FuseFused"
        } else {
            "Fuse"
        };
        self.iter_default(item, name, witnesses, span)
    }

    /// The witness of `Default` of `Flatten` of what gives `source`s, each made an iterator of
    /// `item`s, `inner`, by its `IntoIterator`: one the runtime holds as its own. Its fuse keeps
    /// a `FusedIterator`.
    fn flatten_default(
        &self,
        item: &Type,
        source: &Type,
        inner: Option<&Type>,
        mut witnesses: Vec<SwiftType>,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let fused = proof
            .nested
            .iter()
            .any(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::FusedIterator));
        if inner.and_then(types::iterators::yielded).is_none() {
            return self.unsupported(Some(span), "the standard library's `Default` of this type");
        }
        let Some(making) = proof.nested.iter().find(|nested| {
            nested.trait_ref.trait_id == TraitId::Std(StdTrait::IntoIterator)
                && nested.trait_ref.self_ty == *source
        }) else {
            self.error(
                span,
                "rydshift: a `Flatten`'s default without what makes each item an iterator",
            );
            return None;
        };
        witnesses.insert(0, self.swift_type(source, Some(span))?);
        witnesses.push(self.witness_type(making, span)?);
        let name = if fused { "FlattenFused" } else { "Flatten" };
        self.iter_default(item, name, witnesses, span)
    }
}
