//! Whether a member of an impl's record takes the location its call hands.

use rydshift_ir::call::TraitId;
use rydshift_ir::item::{Function, RequirementCaller, TraitMethod};
use rydshift_ir::std_item::StdTrait;

/// What the member of `function`, the impl's of `declared` of the trait `trait_id`, takes of its
/// caller: the trait's declaration says so of a trait of the program's. A method of a standard
/// trait's impl that tracks its caller takes the location a call through a bound hands, which a
/// call through a known impl may leave out. An impl's own of a provided iterator method, and the
/// methods of `Sum`, `Product`, `Extend` and `FromIterator`, are called through a bound with the
/// location whether or not the impl tracks.
pub(super) fn member_caller(
    declared: Option<&TraitMethod>,
    function: &Function,
    trait_id: TraitId,
) -> RequirementCaller {
    if let Some(method) = declared {
        return method.caller;
    }
    let located = matches!(
        trait_id,
        TraitId::Std(StdTrait::FromIterator | StdTrait::Sum | StdTrait::Product | StdTrait::Extend)
    );
    if function.caller.tracks() || function.declared.is_some() || located {
        RequirementCaller::ImplTracked
    } else {
        RequirementCaller::Own
    }
}
