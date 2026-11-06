//! What a standard function drops inside the library, which the back end runs the glue of.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::collection::{CollectionFunction, CollectionKind};
use rydshift_ir::std_item::collection_method::{CollectionCall, CollectionOperation};
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::option_result::OptionResultFunction;
use rydshift_ir::std_item::ownership::Drops;
use rydshift_ir::std_item::sync::SyncFunction;
use rydshift_ir::std_item::unwind::UnwindFunction;
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::std_item::{StdItem, StdType};
use rydshift_ir::types::Type;

use crate::body::Lowering;

impl Lowering<'_, '_> {
    /// Whether `item`, called with `arguments`, may drop a value with glue inside the library:
    /// what it says it drops of what it is handed.
    pub(super) fn drops_glue(
        &self,
        item: StdItem,
        call: &Call,
        arguments: &[Expression],
        expression: &Expression,
    ) -> Option<bool> {
        let span = expression.span;
        let receiver = arguments
            .first()
            .map(|receiver| receiver.ty.peel_references());
        match item.drops() {
            Drops::Nothing => Some(false),
            // What a function drops may be behind a `&mut` it is handed, as a vector's `truncate`
            // drops the elements it cuts.
            Drops::Anything => {
                let types = call
                    .type_arguments
                    .iter()
                    .chain(arguments.iter().map(|argument| match &argument.ty {
                        Type::Reference {
                            mutable: true,
                            pointee,
                        } => pointee,
                        ty => ty,
                    }))
                    .chain(std::iter::once(&expression.ty));
                for ty in types {
                    if self.module.has_glue(ty, span)? {
                        return Some(true);
                    }
                }
                Some(false)
            }
            Drops::Argument(position) => match arguments.get(position) {
                Some(argument) => self.module.has_glue(&argument.ty, span),
                None => Some(false),
            },
            Drops::ReceiverPart(part) => match receiver {
                Some(Type::Std(StdType::Option | StdType::Result, parts)) => {
                    match parts.get(part) {
                        Some(part) => self.module.has_glue(part, span),
                        None => Some(false),
                    }
                }
                Some(_) | None => Some(false),
            },
            // What an iterator holds besides its items is dropped with it, once a method that
            // consumes it is done.
            Drops::Items => match receiver.and_then(Type::iterator_item) {
                Some(item) => self.module.has_glue(item, span),
                None => match receiver {
                    Some(receiver) => self.module.has_glue(receiver, span),
                    None => Some(false),
                },
            },
        }
    }
}

/// Whether the back end runs the glue of what `item` drops inside the library: the part of a
/// result an unwrap or an expect gives up as it panics, the items an iterator's method passes
/// over, which the iterator drops (`Iter.dropping`), the half of each entry a map by value does
/// not give (`map_halves.rs`), what a hash map or set drops, which its
/// method is handed the drops of (`hash_drops.rs`), the hook `set_hook` replaces, the
/// `Owning` the runtime drops, and a sum's or a product's iterator, which its fold drops as it
/// ends, with the total a `None` or an `Err` ended (`iterators/accumulated.rs`).
pub(super) fn drops_given_up(item: StdItem) -> bool {
    matches!(
        item,
        StdItem::CollectionMethod(CollectionCall {
            kind: CollectionKind::HashMap | CollectionKind::HashSet,
            operation: CollectionOperation::Insert
                | CollectionOperation::Remove
                | CollectionOperation::Entry
                | CollectionOperation::Extend
                | CollectionOperation::Clear
                | CollectionOperation::Retain
                | CollectionOperation::Drain
                | CollectionOperation::Reserve,
        }) | StdItem::CollectionMethod(CollectionCall {
            kind: CollectionKind::HashMap | CollectionKind::BTreeMap,
            operation: CollectionOperation::IntoKeys | CollectionOperation::IntoValues,
        }) | StdItem::CollectionMethod(CollectionCall {
            kind: CollectionKind::BTreeMap | CollectionKind::BTreeSet,
            operation: CollectionOperation::Insert
                | CollectionOperation::Remove
                | CollectionOperation::Entry
                | CollectionOperation::Extend
                | CollectionOperation::Clear
                | CollectionOperation::Retain
                | CollectionOperation::Append,
        }) | StdItem::CollectionMethod(CollectionCall {
            kind: CollectionKind::VecDeque,
            operation: CollectionOperation::Clear
                | CollectionOperation::Retain
                | CollectionOperation::Truncate
                | CollectionOperation::Drain,
        }) | StdItem::CollectionMethod(CollectionCall {
            kind: CollectionKind::BinaryHeap,
            operation: CollectionOperation::Clear
                | CollectionOperation::Retain
                | CollectionOperation::Drain,
        }) | StdItem::Collection(
            CollectionFunction::OrInsert(CollectionKind::HashMap | CollectionKind::BTreeMap)
                | CollectionFunction::InsertEntry(
                    CollectionKind::HashMap | CollectionKind::BTreeMap
                )
                | CollectionFunction::Collect(
                    CollectionKind::HashMap
                        | CollectionKind::HashSet
                        | CollectionKind::BTreeMap
                        | CollectionKind::BTreeSet
                        | CollectionKind::VecDeque
                        | CollectionKind::BinaryHeap
                )
                | CollectionFunction::From(
                    CollectionKind::HashMap
                        | CollectionKind::HashSet
                        | CollectionKind::BTreeMap
                        | CollectionKind::BTreeSet
                        | CollectionKind::BinaryHeap
                )
                | CollectionFunction::IntoIter(
                    CollectionKind::BTreeMap
                        | CollectionKind::BTreeSet
                        | CollectionKind::VecDeque
                        | CollectionKind::BinaryHeap
                )
        ) | StdItem::OptionResult(
            OptionResultFunction::OptionInsert
                | OptionResultFunction::ResultUnwrap
                | OptionResultFunction::ResultExpect
                | OptionResultFunction::ResultUnwrapErr
                | OptionResultFunction::ResultExpectErr
        ) | StdItem::Iter(
            IterFunction::Filter
                | IterFunction::Count
                | IterFunction::Find
                | IterFunction::Rfind
                | IterFunction::Skip
                | IterFunction::TakeWhile
                | IterFunction::SkipWhile
                | IterFunction::StepBy
                | IterFunction::Last
                | IterFunction::Nth
                | IterFunction::NthBack
                | IterFunction::Max
                | IterFunction::Min
                | IterFunction::MaxBy
                | IterFunction::MinBy
                | IterFunction::MaxByKey
                | IterFunction::MinByKey
                | IterFunction::Eq
                | IterFunction::Ne
                | IterFunction::Cmp
                | IterFunction::PartialCmp
                | IterFunction::Lt
                | IterFunction::Le
                | IterFunction::Gt
                | IterFunction::Ge
                | IterFunction::IsSorted
                | IterFunction::IsSortedBy
                | IterFunction::Sum
                | IterFunction::Product
                | IterFunction::CollectVec
                | IterFunction::CollectOptionVec
                | IterFunction::CollectResultVec
        ) | StdItem::Vec(
            VecFunction::FromElem
                | VecFunction::Drain
                | VecFunction::Resize
                | VecFunction::Truncate
                | VecFunction::Clear
                | VecFunction::Retain
                | VecFunction::RetainMut
                | VecFunction::Dedup
                | VecFunction::DedupBy
                | VecFunction::DedupByKey
                | VecFunction::ResizeWith
                | VecFunction::Splice
        ) | StdItem::Library(
            LibraryFunction::CmpMaxBy
                | LibraryFunction::CmpMinBy
                | LibraryFunction::CmpMaxByKey
                | LibraryFunction::CmpMinByKey
        ) | StdItem::Unwind(UnwindFunction::SetHook)
            | StdItem::Sync(SyncFunction::Channel | SyncFunction::SyncChannel)
    )
}
