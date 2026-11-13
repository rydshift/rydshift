//! Integers crossing between crate and runtime holdings.

use rydshift_ir::crossing::StdCallee;
use rydshift_ir::std_item::collection_method::CollectionOperation;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::string::StringFunction;
use rydshift_ir::std_item::vec::VecFunction;

/// Whether `callee` makes an iterator whose item integers the runtime counts in crate holding.
pub(super) fn counts_held_items(callee: StdCallee) -> bool {
    matches!(
        callee,
        StdCallee::Item(
            StdItem::Iter(IterFunction::Enumerate)
                | StdItem::String(StringFunction::CharIndices)
                | StdItem::Library(
                    LibraryFunction::StrMatchIndices | LibraryFunction::StrRmatchIndices
                )
        )
    )
}

/// Whether `callee` takes its `usize` as a count only whether it reaches a length matters of:
/// `truncate`, which leaves anything as long as it or shorter.
pub(super) fn clamps_count(callee: StdCallee) -> bool {
    match callee {
        StdCallee::Item(StdItem::String(StringFunction::Truncate))
        | StdCallee::Item(StdItem::Vec(VecFunction::Truncate)) => true,
        StdCallee::Item(StdItem::CollectionMethod(call)) => {
            call.operation == CollectionOperation::Truncate
        }
        StdCallee::Item(_) | StdCallee::TraitMethod(_) => false,
    }
}

/// Whether `callee` gives its integers as the crate holds them already: a layout query, whose
/// sizes the runtime holds exactly and its lowering converts to the crate's holding.
pub(super) fn gives_held(callee: StdCallee) -> bool {
    matches!(callee, StdCallee::Item(StdItem::Layout(_)))
}
