//! How the elements lie that a standard getter gives references to, which a back end that holds
//! them by value places those references by: in a row for a slice, a vector or a deque, in a hash
//! table's `(K, V)` entries, and in a B-tree's nodes, as rustc lays out each.

use rustc_hir::Mutability;
use rustc_hir::def_id::DefId;
use rustc_middle::thir::ExprId;
use rustc_middle::ty::{GenericArgsRef, Instance, InstanceKind, Ty, TyKind};
use rustc_span::{Span, sym};
use rydshift_ir::body::{ElementLayout, HandedBytes, HandedLayout, LaidElements, OperandRow};
use rydshift_ir::call::std_methods::StdTraitMethodName;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::collection_method::CollectionOperation;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::slice::SliceFunction;
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::symbol::SpanId;

mod measures;
mod payloads;

use measures::{Measured, row_layout, struct_field};

use super::super::selection::revealed;
use super::site::CallSite;
use crate::resolve::body::BodyResolver;
use crate::resolve::classify::crossing::std_type_of;

/// What calls and indexes record before their expressions have span ids: a back end finds each
/// by the span id of the expression it writes, which is made once the expression is.
#[derive(Default)]
pub(in crate::resolve) struct Pending {
    layouts: Vec<ElementLayout>,
    /// The same of those of a generic type, by the layouts the item is handed.
    handed: Vec<HandedLayout>,
    operands: Vec<Vec<usize>>,
    /// How the elements lie of each slice handed as a reference to a type parameter, by its
    /// position.
    rows: Vec<(usize, LaidElements)>,
}

/// How much was pending where an expression began, which what it records follows.
#[derive(Clone, Copy)]
pub(in crate::resolve) struct PendingMark {
    layouts: usize,
    handed: usize,
    operands: usize,
    rows: usize,
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// Where what an expression about to be resolved records begins.
    pub(in crate::resolve) fn pending_mark(&self) -> PendingMark {
        PendingMark {
            layouts: self.pending.layouts.len(),
            handed: self.pending.handed.len(),
            operands: self.pending.operands.len(),
            rows: self.pending.rows.len(),
        }
    }

    /// Keys what was recorded since `mark` by `at`, the span id of the expression that recorded
    /// it, or drops it where that expression is no call a back end looks it up by. The
    /// expressions nested in it claimed theirs as they were made.
    pub(in crate::resolve) fn claim_pending(&mut self, mark: PendingMark, at: Option<SpanId>) {
        let layouts: Vec<ElementLayout> = self
            .pending
            .layouts
            .drain(mark.layouts.min(self.pending.layouts.len())..)
            .collect();
        let handed: Vec<HandedLayout> = self
            .pending
            .handed
            .drain(mark.handed.min(self.pending.handed.len())..)
            .collect();
        let operands: Vec<Vec<usize>> = self
            .pending
            .operands
            .drain(mark.operands.min(self.pending.operands.len())..)
            .collect();
        let rows: Vec<(usize, LaidElements)> = self
            .pending
            .rows
            .drain(mark.rows.min(self.pending.rows.len())..)
            .collect();
        if let Some(at) = at {
            self.operand_rows
                .extend(rows.into_iter().map(|(position, elements)| OperandRow {
                    span: at,
                    position,
                    elements,
                }));
            self.handed_layouts
                .extend(handed.into_iter().map(|layout| (at, layout)));
            self.element_layouts
                .extend(layouts.into_iter().map(|layout| (at, layout)));
            self.generic_operands
                .extend(operands.into_iter().map(|positions| (at, positions)));
        }
    }

    /// Records how the elements lie that the call of `item` at `site` gives references to, where
    /// it is a getter of one and their types are known.
    pub(super) fn record_element_layout(&mut self, item: StdItem, site: &CallSite<'tcx>) {
        let Some(receiver) = site.operands.first().map(|ty| ty.peel_refs()) else {
            return;
        };
        if let Some(measured) = self.lent_part_layout(item, receiver) {
            self.record_measured(measured, site.span);
            return;
        }
        if !gives_element_references(item) {
            return;
        }
        // The getters of slices and vectors give elements of a row.
        let layout = if let StdItem::CollectionMethod(call) = item {
            self.collection_layout(call.kind, receiver)
        } else {
            row_layout(receiver)
        };
        if let Some(measured) = layout {
            self.record_measured(measured, site.span);
        }
    }

    /// Records how the elements of a vector, a slice or an array indexed as one lie that
    /// `lhs[index]` reads one of by its position, which a borrow of it is placed by.
    pub(in crate::resolve) fn record_indexed_layout(
        &mut self,
        lhs: ExprId,
        index: ExprId,
        sliced: bool,
    ) {
        let tcx = self.resolver.tcx;
        let indexed = self.thir[lhs].ty.peel_refs();
        let row = match indexed.kind() {
            TyKind::Slice(_) => true,
            TyKind::Array(..) => sliced,
            TyKind::Adt(adt, _) => tcx.is_diagnostic_item(sym::Vec, adt.did()),
            _ => false,
        };
        if !row || !self.thir[index].ty.is_usize() {
            return;
        }
        if let Some(measured) = row_layout(indexed) {
            self.record_measured(measured, self.thir[lhs].span);
        }
    }

    /// Records how the elements lie of a vector, a slice or another collection whose `Index` or
    /// `IndexMut` the call of `method` at `generic_args` reads one of, which a borrow of what it
    /// gives is placed by.
    pub(super) fn record_overloaded_index_layout(
        &mut self,
        method: StdTraitMethodName,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) {
        if !matches!(
            method,
            StdTraitMethodName::Index | StdTraitMethodName::IndexMut
        ) {
            return;
        }
        let tcx = self.resolver.tcx;
        let mut types = generic_args.types();
        let (Some(indexed), Some(index)) = (types.next(), types.next()) else {
            return;
        };
        let row = match indexed.kind() {
            TyKind::Slice(_) => true,
            TyKind::Adt(adt, _) => tcx.is_diagnostic_item(sym::Vec, adt.did()),
            _ => false,
        };
        let layout = if row {
            // An index of a type parameter may be a position.
            (index.is_usize() || matches!(index.kind(), TyKind::Param(_) | TyKind::Alias(..)))
                .then(|| row_layout(indexed))
                .flatten()
        } else {
            self.held_layout(indexed)
        };
        if let Some(measured) = layout {
            self.record_measured(measured, span);
        }
    }

    /// How what `receiver`, a collection of `kind`, holds lies.
    fn collection_layout(
        &self,
        kind: CollectionKind,
        receiver: Ty<'tcx>,
    ) -> Option<Measured<'tcx>> {
        match kind {
            CollectionKind::VecDeque | CollectionKind::BinaryHeap => row_layout(receiver),
            CollectionKind::LinkedList => self.link_layout(receiver),
            CollectionKind::HashMap | CollectionKind::HashSet => self.entry_layout(receiver, kind),
            CollectionKind::BTreeMap => self.node_layout(receiver),
            CollectionKind::BTreeSet => self
                .field_named(receiver, "map")
                .and_then(|map| self.node_layout(map)),
        }
    }

    /// How what `holder` holds lies, where it is a collection of the standard library's.
    fn held_layout(&self, holder: Ty<'tcx>) -> Option<Measured<'tcx>> {
        std_type_of(self.resolver.tcx, holder)
            .and_then(CollectionKind::of_std)
            .and_then(|kind| self.collection_layout(kind, holder))
    }

    /// Records how the elements lie of `collection`, a borrowed vector, slice, array or other
    /// collection a `for` loop goes over, which each item it lends is placed by.
    pub(in crate::resolve) fn record_looped_layout(&mut self, collection: Ty<'tcx>, span: Span) {
        let tcx = self.resolver.tcx;
        let TyKind::Ref(_, borrowed, _) = collection.kind() else {
            return;
        };
        let row = match borrowed.kind() {
            TyKind::Slice(_) | TyKind::Array(..) => true,
            TyKind::Adt(adt, _) => tcx.is_diagnostic_item(sym::Vec, adt.did()),
            _ => false,
        };
        let layout = if row {
            row_layout(*borrowed)
        } else {
            self.held_layout(*borrowed)
        };
        if let Some(measured) = layout {
            self.record_measured(measured, span);
        }
    }

    /// Records which operands of the call of `def_id` at `generic_args` and `site` hand a shared
    /// reference as a value of one of the callee's own type parameters. A trait's method is the
    /// impl's it dispatches to, whose parameter may be the reference itself, as `u16 + &u16`'s.
    pub(super) fn record_generic_operands(
        &mut self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        site: &CallSite<'tcx>,
    ) {
        let tcx = self.resolver.tcx;
        if !tcx.def_kind(def_id).is_fn_like() {
            return;
        }
        let def_id = match tcx.trait_of_assoc(def_id).and_then(|_| {
            Instance::try_resolve(tcx, self.typing_env, def_id, revealed(tcx, generic_args))
                .ok()
                .flatten()
        }) {
            Some(Instance {
                def: InstanceKind::Item(target),
                ..
            }) if tcx.impl_of_assoc(target).is_some() => target,
            Some(_) | None => def_id,
        };
        let signature = tcx
            .fn_sig(def_id)
            .instantiate_identity()
            .skip_normalization()
            .skip_binder();
        let positions: Vec<usize> = signature
            .inputs()
            .iter()
            .zip(&site.operands)
            .enumerate()
            .filter(|(_, (declared, handed))| {
                matches!(declared.kind(), TyKind::Param(_) | TyKind::Alias(..))
                    && matches!(handed.kind(), TyKind::Ref(_, _, Mutability::Not))
            })
            .map(|(position, _)| position)
            .collect();
        if !positions.is_empty() {
            self.pending.operands.push(positions);
        }
    }

    /// Records how the elements lie of each slice the call of `def_id` at `site` hands as a
    /// reference to a type parameter.
    pub(super) fn record_operand_rows(&mut self, def_id: DefId, site: &CallSite<'tcx>) {
        let tcx = self.resolver.tcx;
        if !self.resolver.makes_addresses() || !tcx.def_kind(def_id).is_fn_like() {
            return;
        }
        let signature = tcx
            .fn_sig(def_id)
            .instantiate_identity()
            .skip_normalization()
            .skip_binder();
        for (position, (declared, handed)) in
            signature.inputs().iter().zip(&site.operands).enumerate()
        {
            if let (TyKind::Ref(_, declared, _), TyKind::Ref(_, row, _)) =
                (declared.kind(), handed.kind())
                && matches!(declared.kind(), TyKind::Param(_) | TyKind::Alias(..))
                && row.is_slice()
                && let Some(measured) = row_layout(*row)
                && let Some(elements) = self.laid_elements(measured, site.span)
            {
                self.pending.rows.push((position, elements));
            }
        }
    }

    /// The entries of a hash map, `(K, V)`, or of a hash set, `(T, ())`, as hashbrown keeps them.
    fn entry_layout(&self, receiver: Ty<'tcx>, kind: CollectionKind) -> Option<Measured<'tcx>> {
        let tcx = self.resolver.tcx;
        let TyKind::Adt(_, arguments) = receiver.kind() else {
            return None;
        };
        let mut parts = arguments.types();
        let key = parts.next()?;
        let value = if kind == CollectionKind::HashSet {
            tcx.types.unit
        } else {
            parts.next()?
        };
        let field = |field: usize| HandedBytes::Field {
            layout: 0,
            variant: 0,
            field,
        };
        Some(Measured {
            layouts: vec![Ty::new_tup(tcx, &[key, value])],
            elements: ElementLayout::Entries {
                size: HandedBytes::Size { layout: 0 },
                align: HandedBytes::Align { layout: 0 },
                key: field(0),
                value: field(1),
            },
        })
    }

    /// The nodes of a B-tree map: its `LeafNode<K, V>`, reached through its root's `NodeRef`.
    fn node_layout(&self, map: Ty<'tcx>) -> Option<Measured<'tcx>> {
        let TyKind::Adt(_, arguments) = map.kind() else {
            return None;
        };
        let mut parts = arguments.types();
        let (key, value) = (parts.next()?, parts.next()?);
        let root = self.field_named(map, "root")?;
        let node_ref = first_argument(root)?;
        let leaf = first_argument(self.field_named(node_ref, "node")?)?;
        Some(Measured {
            layouts: vec![leaf, key, value],
            elements: ElementLayout::Nodes {
                node: HandedBytes::Size { layout: 0 },
                key: HandedBytes::Size { layout: 1 },
                value: HandedBytes::Size { layout: 2 },
                keys: struct_field(leaf, "keys")?,
                values: struct_field(leaf, "vals")?,
            },
        })
    }

    /// Where an element of the linked list `list` lies in its node, reached through its head's
    /// `Option<NonNull<Node<T>>>`.
    fn link_layout(&self, list: Ty<'tcx>) -> Option<Measured<'tcx>> {
        let node = first_argument(first_argument(self.field_named(list, "head")?)?)?;
        self.cell_layout(node, "element")
    }

    /// The type of the field `name` of the struct `ty`.
    fn field_named(&self, ty: Ty<'tcx>, name: &str) -> Option<Ty<'tcx>> {
        let tcx = self.resolver.tcx;
        let TyKind::Adt(adt, arguments) = ty.kind() else {
            return None;
        };
        if !adt.is_struct() {
            return None;
        }
        adt.non_enum_variant()
            .fields
            .iter()
            .find(|field| field.name.as_str() == name)
            .map(|field| field.ty(tcx, arguments).skip_normalization())
    }

    fn laid_out(&self, ty: Ty<'tcx>) -> Option<rustc_middle::ty::layout::TyAndLayout<'tcx>> {
        let tcx = self.resolver.tcx;
        tcx.layout_of(
            self.typing_env
                .as_query_input(tcx.erase_and_anonymize_regions(ty)),
        )
        .ok()
    }
}

/// The first type argument of `ty`, an `Option` or a pointer of the standard library's.
fn first_argument(ty: Ty<'_>) -> Option<Ty<'_>> {
    match ty.kind() {
        TyKind::Adt(_, arguments) => arguments.types().next(),
        _ => None,
    }
}

/// Whether `item` gives references to the elements of what it is called on.
fn gives_element_references(item: StdItem) -> bool {
    let row = matches!(
        item,
        StdItem::Vec(VecFunction::First | VecFunction::Iter | VecFunction::IntoIter)
            | StdItem::Slice(
                SliceFunction::Last
                    | SliceFunction::FirstMut
                    | SliceFunction::LastMut
                    | SliceFunction::Get
                    | SliceFunction::GetMut
                    | SliceFunction::IterMut
                    | SliceFunction::SplitFirstMut
                    | SliceFunction::SplitLastMut
            )
    );
    row || matches!(item, StdItem::CollectionMethod(call) if matches!(
            call.operation,
            CollectionOperation::Get
                | CollectionOperation::GetMut
                | CollectionOperation::Peek
                | CollectionOperation::PeekMut
                | CollectionOperation::Keys
                | CollectionOperation::Values
                | CollectionOperation::ValuesMut
                | CollectionOperation::Iter
                | CollectionOperation::IterMut
                | CollectionOperation::First
                | CollectionOperation::Last
                | CollectionOperation::FirstKeyValue
                | CollectionOperation::LastKeyValue
                | CollectionOperation::Front
                | CollectionOperation::Back
                | CollectionOperation::FrontMut
                | CollectionOperation::BackMut
    ))
}
