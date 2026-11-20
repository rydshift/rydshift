//! The iterator view carried by an object with an `Iterator` supertrait.

use std::collections::BTreeSet;

use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType};

use super::Holder;
use super::support::{ObjectIterator, iterator_implementation};
use crate::items::objects::shape::{ObjectAssociated, ObjectMember, ObjectShape};
use crate::swift::{Declaration, Type as SwiftType};

pub(super) fn item<'shape>(shape: &'shape ObjectShape<'_>) -> Option<&'shape ObjectAssociated> {
    shape.associated.iter().find(|associated| {
        matches!(
            associated.id,
            ObjectMember::Associated(AssociatedTypeId::Std(StdAssociatedType::Item))
        )
    })
}

pub(super) fn conformer_members(
    shape: &ObjectShape<'_>,
    holder: Holder,
    witness: SwiftType,
    seen: &mut BTreeSet<String>,
    members: &mut Vec<Declaration>,
) -> Option<()> {
    if !seen.insert("borrowedIterator".to_owned()) {
        return Some(());
    }
    let item = item(shape)?;
    for made_iterator in ObjectIterator::ALL {
        members.push(Declaration::Function(iterator_implementation(
            made_iterator,
            holder,
            witness.clone(),
            &item.name,
        )));
    }
    Some(())
}
