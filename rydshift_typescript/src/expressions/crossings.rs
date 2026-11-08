//! Integers crossing between crate and runtime holdings.

use rydshift_ir::crossing::StdCallee;
use rydshift_ir::std_item::StdItem;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::string::StringFunction;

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
