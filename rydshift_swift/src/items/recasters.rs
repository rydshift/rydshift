//! A recaster of the runtime's (`lang/erased/Recasters.swift`) as a type: what makes a value one
//! side of a call holds one of the type the other side holds, and back, where what converts it is
//! a witness handed as a metatype, which holds no closure. It is the same type, Swift's cast, the
//! recaster its caller names for a pair of leaves or a type of the crate's, or the runtime's of a
//! type that holds values, made around the recaster of what it holds.

use crate::items::recast::{Crossing, Leaf, cast, runtime_arguments, swift_arguments};
use crate::runtime::{MODULE, Runtime};
use crate::swift::{Expression, Type as SwiftType};

/// The runtime's recasters, and the protocol they conform to.
#[derive(Clone, Copy)]
pub(crate) enum RuntimeRecaster {
    Protocol,
    Same,
    Cast,
    Inverse,
    Optional,
    Array,
    Vec,
    VecDeque,
    Box,
    Result,
    MutRef,
    Cow,
    LentSlice,
    Tuple,
    Composed,
    /// Glue of a value a recaster makes back one of the glue's.
    Glue,
}

impl RuntimeRecaster {
    fn as_str(self) -> &'static str {
        match self {
            RuntimeRecaster::Protocol => "Recaster",
            RuntimeRecaster::Same => "SameRecaster",
            RuntimeRecaster::Cast => "CastRecaster",
            RuntimeRecaster::Inverse => "InverseRecaster",
            RuntimeRecaster::Optional => "OptionalRecaster",
            RuntimeRecaster::Array => "ArrayRecaster",
            RuntimeRecaster::Vec => "VecRecaster",
            RuntimeRecaster::VecDeque => "VecDequeRecaster",
            RuntimeRecaster::Box => "BoxRecaster",
            RuntimeRecaster::Result => "ResultRecaster",
            RuntimeRecaster::MutRef => "MutRefRecaster",
            RuntimeRecaster::Cow => "CowRecaster",
            RuntimeRecaster::LentSlice => "LentSliceRecaster",
            RuntimeRecaster::Tuple => "TupleRecaster",
            RuntimeRecaster::Composed => "ComposedRecaster",
            RuntimeRecaster::Glue => "RecastGlueThrough",
        }
    }

    /// The type, generic at `arguments`.
    pub(crate) fn ty(self, arguments: Vec<SwiftType>) -> SwiftType {
        SwiftType::Named {
            path: vec![MODULE.to_owned(), self.as_str().to_owned()],
            arguments,
        }
    }
}

/// What a recaster `recaster` makes a value of, as a type, toward it: `held`, and the other way:
/// `target`.
pub(crate) fn recast_sides(recaster: &str) -> (SwiftType, SwiftType) {
    (
        SwiftType::named(recaster, &["Held"]),
        SwiftType::named(recaster, &["Target"]),
    )
}

/// `value` made by the recaster `ty`, toward its target, or `back`, of a value that crosses as
/// `crossing`.
pub(crate) fn recaster_crossing(
    ty: SwiftType,
    value: Expression,
    back: bool,
    crossing: Crossing,
) -> Expression {
    let member = match (crossing, back) {
        (Crossing::Moved, false) => "made",
        (Crossing::Moved, true) => "back",
        (Crossing::Placed, false) => "placed",
        (Crossing::Placed, true) => "placedBack",
    };
    Expression::TypeName(ty).member(member).call(vec![value])
}

/// What names the recasters a caller of `recaster` knows: of a pair of leaves it stands for, or
/// of a type of the crate's.
pub(crate) trait Recasting {
    fn known(&self, held: &SwiftType, target: &SwiftType, leaf: Leaf<'_>) -> Option<SwiftType>;
}

/// The pairs of leaves of a crossed conformer's members, each member by its name and its
/// original's, and the recaster it is generic at that makes the one the other.
pub(crate) struct Members<'members> {
    pub(crate) pairs: &'members [(SwiftType, SwiftType, SwiftType)],
}

impl Recasting for Members<'_> {
    fn known(&self, held: &SwiftType, target: &SwiftType, _: Leaf<'_>) -> Option<SwiftType> {
        self.pairs.iter().find_map(|(side, original, recaster)| {
            if side == held && original == target {
                Some(recaster.clone())
            } else if side == target && original == held {
                Some(RuntimeRecaster::Inverse.ty(vec![recaster.clone()]))
            } else {
                None
            }
        })
    }
}

/// The recaster of a value of `held` and one of `target`, where the two are the same type but
/// for leaves: none where no recaster makes the one the other.
pub(crate) fn recaster(
    held: &SwiftType,
    target: &SwiftType,
    leaf: Leaf<'_>,
    recasting: &dyn Recasting,
) -> Option<SwiftType> {
    if held == target {
        return Some(RuntimeRecaster::Same.ty(vec![held.clone()]));
    }
    if let Some(known) = recasting.known(held, target, leaf) {
        return Some(known);
    }
    if cast(held, target, leaf) && cast(target, held, leaf) {
        return Some(RuntimeRecaster::Cast.ty(vec![held.clone(), target.clone()]));
    }
    let each = |helds: &[SwiftType], targets: &[SwiftType]| -> Option<Vec<SwiftType>> {
        if helds.len() != targets.len() {
            return None;
        }
        helds
            .iter()
            .zip(targets)
            .map(|(held, target)| recaster(held, target, leaf, recasting))
            .collect()
    };
    if let (SwiftType::Tuple(helds), SwiftType::Tuple(targets)) = (held, target) {
        return Some(RuntimeRecaster::Tuple.ty(each(helds, targets)?));
    }
    for (name, runtime) in [
        ("Optional", RuntimeRecaster::Optional),
        ("Array", RuntimeRecaster::Array),
    ] {
        if let (Some(helds), Some(targets)) =
            (swift_arguments(held, name), swift_arguments(target, name))
        {
            return Some(runtime.ty(each(helds, targets)?));
        }
    }
    // A window generic code holds as the `MutRef` of its run is the `MutSlice` of it.
    let lent = |held: &SwiftType, target: &SwiftType| match (
        runtime_arguments(held, Runtime::MutRef),
        runtime_arguments(target, Runtime::MutSlice),
    ) {
        (Some([run]), Some([element])) => swift_arguments(run, "ArraySlice")
            .is_some_and(|ran| ran == [element.clone()])
            .then(|| RuntimeRecaster::LentSlice.ty(vec![element.clone()])),
        _ => None,
    };
    if let Some(made) = lent(held, target) {
        return Some(made);
    }
    if let Some(made) = lent(target, held) {
        return Some(RuntimeRecaster::Inverse.ty(vec![made]));
    }
    for (holding, runtime) in [
        (Runtime::Vec, RuntimeRecaster::Vec),
        (Runtime::VecDeque, RuntimeRecaster::VecDeque),
        (Runtime::Box, RuntimeRecaster::Box),
        (Runtime::MutRef, RuntimeRecaster::MutRef),
        (Runtime::RustResult, RuntimeRecaster::Result),
        (Runtime::Cow, RuntimeRecaster::Cow),
    ] {
        if let (Some(helds), Some(targets)) = (
            runtime_arguments(held, holding),
            runtime_arguments(target, holding),
        ) {
            return Some(runtime.ty(each(helds, targets)?));
        }
    }
    None
}
