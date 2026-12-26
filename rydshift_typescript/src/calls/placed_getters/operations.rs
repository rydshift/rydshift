//! What each getter of a collection gives references to, how it lends them, and the runtime's
//! member that gives each where it lies.

use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::collection_method::CollectionOperation;

/// Which parts of an entry a getter gives references to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Given {
    Keys,
    Values,
    Entries,
}

/// How the result of a placed getter holds the `Ref`s of objects it gives, which are mapped to
/// the objects, each placed where its `Ref` lies.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ObjectsGiven {
    /// An option of one.
    One,
    /// An iterator of each.
    Each,
}

/// How a getter lends what it gives.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Lent {
    Shared,
    Mutable,
}

/// What the getter `operation` of a collection of `kind` gives references to, and how it lends
/// them. None for anything else.
pub(super) fn given_parts(
    kind: CollectionKind,
    operation: CollectionOperation,
) -> Option<(Given, Lent)> {
    let given = if matches!(
        operation,
        CollectionOperation::Get
            | CollectionOperation::Values
            | CollectionOperation::First
            | CollectionOperation::Last
            | CollectionOperation::Front
            | CollectionOperation::Back
            | CollectionOperation::Peek
    ) {
        (Given::Values, Lent::Shared)
    } else if matches!(
        operation,
        CollectionOperation::GetMut
            | CollectionOperation::ValuesMut
            | CollectionOperation::FrontMut
            | CollectionOperation::BackMut
            | CollectionOperation::PeekMut
            | CollectionOperation::GetDisjointMut
    ) {
        (Given::Values, Lent::Mutable)
    } else if operation == CollectionOperation::Keys || combines_sets(operation) {
        (Given::Keys, Lent::Shared)
    } else if matches!(
        operation,
        CollectionOperation::Iter
            | CollectionOperation::GetKeyValue
            | CollectionOperation::FirstKeyValue
            | CollectionOperation::LastKeyValue
            | CollectionOperation::Range
    ) {
        (Given::Entries, Lent::Shared)
    } else if matches!(
        operation,
        CollectionOperation::IterMut | CollectionOperation::RangeMut
    ) {
        (Given::Entries, Lent::Mutable)
    } else {
        return None;
    };
    // What a set or a sequence holds is in its keys' place, which each of its getters gives.
    if matches!(kind, CollectionKind::HashMap | CollectionKind::BTreeMap) {
        Some(given)
    } else {
        Some((Given::Keys, given.1))
    }
}

/// Whether `operation` lends elements of the two sets it takes.
pub(super) fn combines_sets(operation: CollectionOperation) -> bool {
    matches!(
        operation,
        CollectionOperation::Union
            | CollectionOperation::Intersection
            | CollectionOperation::Difference
            | CollectionOperation::SymmetricDifference
    )
}

/// How the placed getter `operation` gives what it gives: one, or each of an iterator.
pub(super) fn gives_one(operation: CollectionOperation) -> ObjectsGiven {
    if matches!(
        operation,
        CollectionOperation::Get
            | CollectionOperation::GetKeyValue
            | CollectionOperation::GetMut
            | CollectionOperation::First
            | CollectionOperation::Last
            | CollectionOperation::Front
            | CollectionOperation::Back
            | CollectionOperation::FrontMut
            | CollectionOperation::BackMut
            | CollectionOperation::Peek
            | CollectionOperation::FirstKeyValue
            | CollectionOperation::LastKeyValue
    ) {
        ObjectsGiven::One
    } else {
        ObjectsGiven::Each
    }
}

/// The member of the placed getter `operation` of a collection of `kind`.
pub(super) fn placed_member(
    kind: CollectionKind,
    operation: CollectionOperation,
) -> Option<&'static str> {
    let map = matches!(kind, CollectionKind::HashMap | CollectionKind::BTreeMap);
    let linked = matches!(kind, CollectionKind::VecDeque | CollectionKind::LinkedList);
    let member = if operation == CollectionOperation::Peek {
        "peekPlaced"
    } else if operation == CollectionOperation::PeekMut {
        "peekMutPlaced"
    } else if matches!(
        operation,
        CollectionOperation::Get | CollectionOperation::GetMut
    ) {
        "getPlaced"
    } else if operation == CollectionOperation::GetKeyValue {
        "getKeyValuePlaced"
    } else if linked && operation == CollectionOperation::IterMut {
        "iterMutPlaced"
    } else if matches!(
        operation,
        CollectionOperation::Iter | CollectionOperation::IterMut
    ) {
        "iterPlaced"
    } else if kind == CollectionKind::VecDeque && operation == CollectionOperation::RangeMut {
        "rangeMutPlaced"
    } else if matches!(
        operation,
        CollectionOperation::Range | CollectionOperation::RangeMut
    ) {
        "rangePlaced"
    } else if operation == CollectionOperation::GetDisjointMut {
        "getDisjointPlaced"
    } else if map && operation == CollectionOperation::Keys {
        "keysPlaced"
    } else if map
        && matches!(
            operation,
            CollectionOperation::Values | CollectionOperation::ValuesMut
        )
    {
        "valuesPlaced"
    } else if kind == CollectionKind::BTreeMap && operation == CollectionOperation::FirstKeyValue {
        "firstKeyValuePlaced"
    } else if kind == CollectionKind::BTreeMap && operation == CollectionOperation::LastKeyValue {
        "lastKeyValuePlaced"
    } else if kind == CollectionKind::BTreeSet && operation == CollectionOperation::First {
        "firstPlaced"
    } else if kind == CollectionKind::BTreeSet && operation == CollectionOperation::Last {
        "lastPlaced"
    } else if linked
        && matches!(
            operation,
            CollectionOperation::Front | CollectionOperation::FrontMut
        )
    {
        "frontPlaced"
    } else if linked
        && matches!(
            operation,
            CollectionOperation::Back | CollectionOperation::BackMut
        )
    {
        "backPlaced"
    } else {
        return None;
    };
    Some(member)
}
