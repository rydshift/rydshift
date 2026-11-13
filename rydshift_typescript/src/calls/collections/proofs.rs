//! Which of a collection constructor's proofs are the records it is built with.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::collection::{CollectionFunction, CollectionKind};

/// The records a hash map or set is built with: its keys' `Hash`, then their `PartialEq`, then
/// what makes its hasher's state and its hashers, whatever order the impl's bounds name them in.
pub(super) fn collection_proofs(function: CollectionFunction, proofs: &[Proof]) -> Vec<&Proof> {
    let required: &[StdTrait] = match function {
        CollectionFunction::From(CollectionKind::HashMap | CollectionKind::HashSet) => {
            &[StdTrait::Hash, StdTrait::PartialEq]
        }
        CollectionFunction::Collect(CollectionKind::HashMap | CollectionKind::HashSet) => &[
            StdTrait::Hash,
            StdTrait::PartialEq,
            StdTrait::Default,
            StdTrait::BuildHasher,
        ],
        CollectionFunction::From(CollectionKind::BTreeMap)
        | CollectionFunction::Collect(CollectionKind::BTreeMap) => {
            &[StdTrait::Ord, StdTrait::PartialEq]
        }
        CollectionFunction::From(CollectionKind::BTreeSet)
        | CollectionFunction::Collect(CollectionKind::BTreeSet) => {
            &[StdTrait::Ord, StdTrait::PartialOrd, StdTrait::PartialEq]
        }
        CollectionFunction::From(CollectionKind::BinaryHeap)
        | CollectionFunction::Collect(CollectionKind::BinaryHeap) => &[StdTrait::PartialOrd],
        CollectionFunction::From(CollectionKind::VecDeque | CollectionKind::LinkedList)
        | CollectionFunction::Collect(CollectionKind::VecDeque | CollectionKind::LinkedList)
        | CollectionFunction::CollectOption(_)
        | CollectionFunction::CollectResult(_)
        | CollectionFunction::IntoIter(_)
        | CollectionFunction::OrInsert(_)
        | CollectionFunction::AndModify(_)
        | CollectionFunction::OrDefault(_)
        | CollectionFunction::OrInsertWith(_)
        | CollectionFunction::OrInsertWithKey(_)
        | CollectionFunction::EntryKey(_)
        | CollectionFunction::InsertEntry(_)
        | CollectionFunction::OccupiedGet(_)
        | CollectionFunction::OccupiedGetMut(_)
        | CollectionFunction::OccupiedInsert(_)
        | CollectionFunction::OccupiedRemove(_)
        | CollectionFunction::OccupiedRemoveEntry(_)
        | CollectionFunction::VacantIntoKey(_)
        | CollectionFunction::Index(_)
        | CollectionFunction::ReverseNew
        | CollectionFunction::WrappingNew
        | CollectionFunction::SaturatingNew
        | CollectionFunction::AssertUnwindSafeNew
        | CollectionFunction::PeekMutPop
        | CollectionFunction::PeekMutRefresh => &[],
    };
    required
        .iter()
        .filter_map(|trait_id| {
            proofs
                .iter()
                .find(|proof| proof.trait_ref.trait_id == TraitId::Std(*trait_id))
        })
        .collect()
}
