//! Which standard functions the runtime hands the drop glue of what they drop.

use rydshift_ir::std_item::cmp::CmpFunction;
use rydshift_ir::std_item::collection::{CollectionFunction, CollectionKind};
use rydshift_ir::std_item::collection_method::CollectionOperation;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::option_result::OptionResultFunction;
use rydshift_ir::std_item::unwind::UnwindFunction;

use super::iterator_functions::hands_item_glue;
use super::vec::hands_element_glue;

/// Whether the runtime is handed the drop glue of what this function drops. A keyed collection
/// is not for the entries it is built from.
pub(crate) fn hands_drop_glue(item: StdItem) -> bool {
    match item {
        StdItem::CollectionMethod(call) => {
            !(call.keyed() && call.operation == CollectionOperation::From)
        }
        // The payload an insert replaces is dropped with the glue it is handed.
        StdItem::OptionResult(function) => matches!(
            function,
            OptionResultFunction::OptionInsert
                | OptionResultFunction::OptionGetOrInsert
                | OptionResultFunction::OptionIntoIter
                | OptionResultFunction::ResultIntoIter
        ),
        StdItem::Vec(function) => hands_element_glue(function),
        // The value a `repeat_n` holds is dropped with the glue it is handed too.
        StdItem::Iter(function) => {
            hands_item_glue(function)
                || matches!(function, IterFunction::Repeat | IterFunction::RepeatN)
        }
        // A collection built from values drops the ones a later one replaces, an entry the
        // value it does not keep, and a map by value what it still holds.
        StdItem::Collection(function) => matches!(
            function,
            CollectionFunction::From(_)
                | CollectionFunction::IntoIter(CollectionKind::HashMap | CollectionKind::BTreeMap)
                | CollectionFunction::Collect(_)
                | CollectionFunction::CollectOption(_)
                | CollectionFunction::CollectResult(_)
                | CollectionFunction::OrInsert(_)
                | CollectionFunction::InsertEntry(_)
                | CollectionFunction::OccupiedRemove(_)
        ),
        // The value an ordered choice does not give back is dropped with the glue it is handed.
        StdItem::Cmp(function) => matches!(
            function,
            CmpFunction::Max
                | CmpFunction::Min
                | CmpFunction::MaxMethod
                | CmpFunction::MinMethod
                | CmpFunction::Clamp
        ),
        // A hook `set_hook` replaces is a closure, which drops what it owns through the
        // runtime's own record of it.
        StdItem::Unwind(function) => function == UnwindFunction::SetHook,
        StdItem::Thread(function) => {
            function == rydshift_ir::std_item::thread::ThreadFunction::LocalKeySet
        }
        StdItem::Library(function) => matches!(
            function,
            LibraryFunction::CmpMaxBy
                | LibraryFunction::CmpMinBy
                | LibraryFunction::CmpMaxByKey
                | LibraryFunction::CmpMinByKey
                | LibraryFunction::SliceFillWith
        ),
        StdItem::Cell(function) => function == rydshift_ir::std_item::cell::CellFunction::CellSet,
        StdItem::Clone(rydshift_ir::std_item::clone::CloneFunction::CloneFrom) => true,
        StdItem::Io(_)
        | StdItem::Any(_)
        | StdItem::Char(_)
        | StdItem::Clone(
            rydshift_ir::std_item::clone::CloneFunction::Clone
            | rydshift_ir::std_item::clone::CloneFunction::Default,
        )
        | StdItem::Duration(_)
        | StdItem::Fmt(_)
        | StdItem::Future(_)
        | StdItem::Hint(_)
        | StdItem::Layout(_)
        | StdItem::Mem(_)
        | StdItem::Net(_)
        | StdItem::Path(_)
        | StdItem::CStr(_)
        | StdItem::Env(_)
        | StdItem::Fs(_)
        | StdItem::Process(_)
        | StdItem::ProcMacro(_)
        | StdItem::SyncOnce(_)
        | StdItem::Num(_)
        | StdItem::Ops(_)
        | StdItem::Panic(_)
        | StdItem::Range(_)
        | StdItem::Slice(_)
        | StdItem::SliceRuns(_)
        | StdItem::Once(_)
        | StdItem::String(_)
        | StdItem::Sync(_)
        | StdItem::Atomic(_) => false,
    }
}
