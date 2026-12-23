//! Where what an option, a result, a cell or a map's entry lends lies in what holds it, as rustc
//! lays out each: a payload in its enum, a value beside its cell's borrow count, and an entry's
//! value in the map's table or node.

use rustc_abi::VariantIdx;
use rustc_middle::ty::{GenericArg, GenericArgsRef, Ty, TyKind};
use rustc_span::{Symbol, sym};
use rydshift_ir::body::{ElementLayout, HandedBytes};
use rydshift_ir::std_item::cell::CellFunction;
use rydshift_ir::std_item::collection::{CollectionFunction, CollectionKind};
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::library::{LibraryFunction, locks};
use rydshift_ir::std_item::once::OnceFunction;
use rydshift_ir::std_item::option_result::OptionResultFunction;

use super::measures::{Measured, Measures, struct_field};
use crate::resolve::body::BodyResolver;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The layout by which `item`, called on a `receiver`, places what it lends of it. `None`
    /// where it lends no part of one.
    pub(super) fn lent_part_layout(
        &self,
        item: StdItem,
        receiver: Ty<'tcx>,
    ) -> Option<Measured<'tcx>> {
        if matches!(
            item,
            StdItem::OptionResult(
                OptionResultFunction::OptionAsRef
                    | OptionResultFunction::OptionAsMut
                    | OptionResultFunction::ResultAsMut,
            )
        ) {
            return self.payload_layout(receiver);
        }
        if matches!(
            item,
            StdItem::Cell(CellFunction::RefCellBorrow | CellFunction::RefCellBorrowMut)
                | StdItem::Library(
                    LibraryFunction::RefCellTryBorrow | LibraryFunction::RefCellTryBorrowMut,
                )
        ) {
            return self.measures().cell_layout(receiver, "value");
        }
        if let StdItem::Library(function) = item
            && locks(function)
        {
            return self.measures().cell_layout(receiver, "data");
        }
        if matches!(
            item,
            StdItem::Once(OnceFunction::LazyForce | OnceFunction::LazyForceMut)
        ) {
            return self.measures().lazy_layout(receiver);
        }
        let StdItem::Collection(
            CollectionFunction::OrInsert(kind)
            | CollectionFunction::OrInsertWith(kind)
            | CollectionFunction::OrInsertWithKey(kind)
            | CollectionFunction::OrDefault(kind)
            | CollectionFunction::AndModify(kind)
            | CollectionFunction::OccupiedGet(kind)
            | CollectionFunction::OccupiedGetMut(kind),
        ) = item
        else {
            return None;
        };
        match kind {
            CollectionKind::HashMap => self.measures().entry_layout(receiver, kind),
            CollectionKind::BTreeMap => self.measures().node_layout(self.entered_tree(receiver)?),
            CollectionKind::HashSet
            | CollectionKind::BTreeSet
            | CollectionKind::VecDeque
            | CollectionKind::BinaryHeap
            | CollectionKind::LinkedList => None,
        }
    }

    /// Where the payloads of `holder`, an option or a result, lie: `Some`'s, or `Ok`'s and `Err`'s.
    fn payload_layout(&self, holder: Ty<'tcx>) -> Option<Measured<'tcx>> {
        let tcx = self.resolver.tcx;
        let TyKind::Adt(adt, _) = holder.kind() else {
            return None;
        };
        let payload = |name: Symbol| {
            let variant = adt.variants().iter_enumerated().find_map(
                |(index, variant): (VariantIdx, _)| (variant.name == name).then_some(index),
            )?;
            Some(HandedBytes::Field {
                layout: 0,
                variant: variant.index(),
                field: 0,
            })
        };
        let (first, second) = if tcx.is_diagnostic_item(sym::Option, adt.did()) {
            let some = payload(sym::Some)?;
            (some, some)
        } else if tcx.is_diagnostic_item(sym::Result, adt.did()) {
            (payload(sym::Ok)?, payload(sym::Err)?)
        } else {
            return None;
        };
        Some(Measured {
            layouts: vec![holder],
            elements: ElementLayout::Payloads {
                size: HandedBytes::Size { layout: 0 },
                first,
                second,
            },
        })
    }

    /// The `BTreeMap` that `entry` is an entry of: its keys, its values and its allocator.
    fn entered_tree(&self, entry: Ty<'tcx>) -> Option<Ty<'tcx>> {
        let tcx = self.resolver.tcx;
        let TyKind::Adt(_, arguments) = entry.kind() else {
            return None;
        };
        let tree = tcx.adt_def(tcx.get_diagnostic_item(sym::BTreeMap)?);
        let parts: GenericArgsRef<'tcx> =
            tcx.mk_args_from_iter(arguments.types().map(GenericArg::from));
        (tcx.generics_of(tree.did()).own_params.len() == parts.len())
            .then(|| Ty::new_adt(tcx, tree, parts))
    }
}

impl<'tcx> Measures<'_, 'tcx> {
    /// Where the value of `cell`, a `RefCell` or a lock whose field `held` it is, lies in it. One of
    /// a value whose size only its pointer knows has no one place for it.
    pub(super) fn cell_layout(self, cell: Ty<'tcx>, held: &str) -> Option<Measured<'tcx>> {
        let tcx = self.resolver.tcx;
        let TyKind::Adt(adt, _) = cell.kind() else {
            return None;
        };
        if !adt.is_struct() || !cell.is_sized(tcx, self.typing_env) {
            return None;
        }
        let value = struct_field(cell, held)?;
        Some(Measured {
            layouts: vec![cell],
            elements: ElementLayout::Payloads {
                size: HandedBytes::Size { layout: 0 },
                first: value,
                second: value,
            },
        })
    }
}
