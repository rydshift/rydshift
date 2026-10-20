//! The layouts a standard function reads. Rust's sorts choose their small sorts and partitions
//! by the size of the type they sort and by whether it is `Copy` and `Freeze`, so the order they
//! compare in, and where an unstable sort leaves equal elements, follow it.

use rustc_middle::ty::{GenericArgsRef, Ty, TyKind};
use rustc_span::Span;

use crate::ir::layout::LayoutSite;
use crate::ir::std_item::StdItem;
use crate::ir::std_item::collection::CollectionKind;
use crate::ir::std_item::collection_method::CollectionOperation;
use crate::ir::std_item::slice::SliceFunction;
use crate::resolve::body::BodyResolver;
use crate::resolve::layouts::DemandKind;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// What `item`, called at `generic_args`, reads the layouts of, when it reads any.
    pub(super) fn std_layouts(
        &self,
        item: StdItem,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Option<LayoutSite> {
        let tcx = self.resolver.tcx;
        // A hash map or a set made empty reads the size of its entries, to grow as Rust's does.
        if let StdItem::CollectionMethod(call) = item
            && matches!(
                call.operation,
                CollectionOperation::New | CollectionOperation::WithCapacity
            )
        {
            let mut parts = generic_args.types();
            let entry = match call.kind {
                CollectionKind::HashMap => {
                    let (key, value) = parts.next().zip(parts.next())?;
                    Ty::new_tup(tcx, &[key, value])
                }
                CollectionKind::HashSet => parts.next()?,
                CollectionKind::BTreeMap
                | CollectionKind::BTreeSet
                | CollectionKind::VecDeque
                | CollectionKind::BinaryHeap => return None,
            };
            return Some(self.resolver.growth_layout_site(self.owner, span, entry));
        }
        let sorted = match item {
            StdItem::Slice(
                SliceFunction::Sort
                | SliceFunction::SortBy
                | SliceFunction::SortByKey
                | SliceFunction::SortUnstable
                | SliceFunction::SortUnstableBy
                | SliceFunction::SortUnstableByKey
                | SliceFunction::SelectNthUnstable
                | SliceFunction::SelectNthUnstableBy
                | SliceFunction::SelectNthUnstableByKey,
            ) => vec![generic_args.types().next()?],
            // The pairs of a key and its position: with a `u32` position where that makes them
            // smaller than a `usize` one, which the sort reads both layouts to tell.
            StdItem::Slice(SliceFunction::SortByCachedKey) => {
                let key = generic_args.types().nth(1)?;
                let pair = |index: Ty<'tcx>| Ty::new_tup(tcx, &[key, index]);
                vec![pair(tcx.types.u32), pair(tcx.types.usize)]
            }
            StdItem::Slice(_)
            | StdItem::Cell(_)
            | StdItem::Char(_)
            | StdItem::Clone(_)
            | StdItem::Cmp(_)
            | StdItem::Collection(_)
            | StdItem::CollectionMethod(_)
            | StdItem::Duration(_)
            | StdItem::Fmt(_)
            | StdItem::Future(_)
            | StdItem::Hint(_)
            | StdItem::Iter(_)
            | StdItem::Library(_)
            | StdItem::Mem(_)
            | StdItem::Num(_)
            | StdItem::Ops(_)
            | StdItem::OptionResult(_)
            | StdItem::Panic(_)
            | StdItem::Range(_)
            | StdItem::String(_)
            | StdItem::Vec(_)
            | StdItem::Web(_) => return None,
        };
        Some(
            self.resolver
                .layout_site(self.owner, span, DemandKind::Standard(sorted)),
        )
    }

    /// What a collection built from values reads the layout of: a map of a tree sorts its
    /// entries, and a set its elements, before it builds its tree; a hash map grows by the size
    /// of its entries.
    pub(super) fn collection_layouts(
        &self,
        kind: CollectionKind,
        collection: Ty<'tcx>,
        span: Span,
    ) -> Option<LayoutSite> {
        let TyKind::Adt(_, arguments) = collection.kind() else {
            return None;
        };
        let mut parts = arguments.types();
        let sorted = match kind {
            CollectionKind::BTreeMap => {
                let (key, value) = parts.next().zip(parts.next())?;
                Ty::new_tup(self.resolver.tcx, &[key, value])
            }
            CollectionKind::BTreeSet => parts.next()?,
            // A hash map reads the size of its entries, to grow as Rust's does.
            CollectionKind::HashMap => {
                let (key, value) = parts.next().zip(parts.next())?;
                return Some(self.resolver.growth_layout_site(
                    self.owner,
                    span,
                    Ty::new_tup(self.resolver.tcx, &[key, value]),
                ));
            }
            CollectionKind::HashSet => {
                return Some(
                    self.resolver
                        .growth_layout_site(self.owner, span, parts.next()?),
                );
            }
            CollectionKind::VecDeque | CollectionKind::BinaryHeap => return None,
        };
        Some(
            self.resolver
                .layout_site(self.owner, span, DemandKind::Standard(vec![sorted])),
        )
    }
}
