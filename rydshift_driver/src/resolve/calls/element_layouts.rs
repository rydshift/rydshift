//! How the elements lie that a standard getter gives references to, which a back end that holds
//! them by value places those references by: in a row for a slice, a vector or a deque, in a hash
//! table's `(K, V)` entries, and in a B-tree's nodes, as rustc lays out each.

use rustc_hir::Mutability;
use rustc_hir::def_id::DefId;
use rustc_middle::thir::ExprId;
use rustc_middle::ty::{
    ExistentialPredicate, GenericArgsRef, Instance, InstanceKind, PolyExistentialPredicate, Ty,
    TyCtxt, TyKind,
};
use rustc_span::{Span, sym};
use rydshift_ir::body::{ElementLayout, HandedLayout, LaidElements, OperandRow};
use rydshift_ir::call::std_methods::StdTraitMethodName;
use rydshift_ir::std_item::collection_method::CollectionOperation;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::slice::SliceFunction;
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

mod callables;
pub(in crate::resolve) mod measures;
mod payloads;

use measures::row_layout;

use super::super::selection::revealed;
use super::site::CallSite;
use crate::resolve::body::BodyResolver;

/// What calls and indexes record before their expressions have span ids: a back end finds each
/// by the span id of the expression it writes, which is made once the expression is.
#[derive(Default)]
pub(in crate::resolve) struct Pending {
    layouts: Vec<ElementLayout>,
    /// The same of those of a generic type, by the layouts the item is handed.
    handed: Vec<HandedLayout>,
    operands: Vec<Vec<usize>>,
    /// How the elements lie of each slice handed as a reference to a type parameter, by its
    /// position, and of each a `Cow` nested in an operand borrows, with that slice.
    rows: Vec<(usize, Option<Type>, LaidElements)>,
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
        let rows: Vec<(usize, Option<Type>, LaidElements)> = self
            .pending
            .rows
            .drain(mark.rows.min(self.pending.rows.len())..)
            .collect();
        if let Some(at) = at {
            self.operand_rows
                .extend(
                    rows.into_iter()
                        .map(|(position, nested, elements)| OperandRow {
                            span: at,
                            position,
                            nested,
                            elements,
                        }),
                );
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
            self.measures().collection_layout(call.kind, receiver)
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

    /// Records where the value of a lazy cell the call of `method` derefs lies in it, or how the
    /// elements lie of a vector, a slice or another collection whose `Index` or
    /// `IndexMut` the call of `method` at `generic_args` reads one of, which a borrow of what it
    /// gives is placed by.
    pub(super) fn record_overloaded_index_layout(
        &mut self,
        method: StdTraitMethodName,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) {
        if matches!(
            method,
            StdTraitMethodName::Deref | StdTraitMethodName::DerefMut
        ) {
            let lazy = generic_args
                .types()
                .next()
                .and_then(|holder| self.measures().lazy_layout(holder));
            if let Some(measured) = lazy {
                self.record_measured(measured, span);
            }
            return;
        }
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
            self.measures().held_layout(indexed)
        };
        if let Some(measured) = layout {
            self.record_measured(measured, span);
        }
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
            self.measures().held_layout(*borrowed)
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
    /// reference to a type parameter or in a box of one, or borrowed by a `Cow` generic code takes
    /// (`cow_row`).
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
                && let Some(elements) = self.measures().laid_elements(measured, site.span)
            {
                self.pending.rows.push((position, None, elements));
            } else if let Some(row) = boxed_row(*declared, *handed)
                .or_else(|| cow_row(tcx, *declared, *handed))
                && let Some(measured) = row_layout(row)
                && let Some(elements) = self.measures().laid_elements(measured, site.span)
            {
                self.pending.rows.push((position, None, elements));
            } else {
                self.record_nested_rows(position, (*declared, *handed), site.span);
            }
        }
        // Generic code lends what holds the same `Cow`s to the methods of an object it gives.
        self.record_nested_rows(
            OperandRow::OUTPUT,
            (signature.output(), site.output),
            site.span,
        );
    }

    /// Records the row of each slice a `Cow` nested in what the call hands at `position`, or gives,
    /// borrows, `declared` as the callee declares it and `handed` at the call.
    fn record_nested_rows(
        &mut self,
        position: usize,
        (declared, handed): (Ty<'tcx>, Ty<'tcx>),
        span: Span,
    ) {
        let mut nested = Vec::new();
        nested_cow_rows(self.resolver.tcx, (declared, handed), &mut nested);
        for row in nested {
            if let Some(measured) = row_layout(row)
                && let Some(elements) = self.measures().laid_elements(measured, span)
            {
                let borrowed = self.ty(row, span);
                self.pending.rows.push((position, Some(borrowed), elements));
            }
        }
    }
}

/// Each slice a `Cow` inside `handed` borrows where `declared`, the same type as the callee
/// declares it, holds a type parameter's value or a `Cow` of one there: what generic code places
/// by how its elements lie, once each.
fn nested_cow_rows<'tcx>(
    tcx: TyCtxt<'tcx>,
    (declared, handed): (Ty<'tcx>, Ty<'tcx>),
    found: &mut Vec<Ty<'tcx>>,
) {
    if let Some(row) = cow_row(tcx, declared, handed) {
        if !found.contains(&row) {
            found.push(row);
        }
        return;
    }
    match (declared.kind(), handed.kind()) {
        (TyKind::Ref(_, declared, _), TyKind::Ref(_, handed, _))
        | (TyKind::RawPtr(declared, _), TyKind::RawPtr(handed, _))
        | (TyKind::Slice(declared), TyKind::Slice(handed))
        | (TyKind::Array(declared, _), TyKind::Array(handed, _)) => {
            nested_cow_rows(tcx, (*declared, *handed), found);
        }
        (TyKind::Tuple(declared), TyKind::Tuple(handed)) => {
            for parts in declared.iter().zip(handed.iter()) {
                nested_cow_rows(tcx, parts, found);
            }
        }
        (TyKind::Adt(declared_adt, declared), TyKind::Adt(handed_adt, handed))
            if declared_adt.did() == handed_adt.did() =>
        {
            for parts in declared.types().zip(handed.types()) {
                nested_cow_rows(tcx, parts, found);
            }
        }
        // An object's methods are lent and give what its trait's arguments and bound types name.
        (TyKind::Dynamic(declared, ..), TyKind::Dynamic(handed, ..)) => {
            let named = |predicate: PolyExistentialPredicate<'tcx>| -> Vec<Ty<'tcx>> {
                match tcx.instantiate_bound_regions_with_erased(predicate) {
                    ExistentialPredicate::Trait(trait_ref) => trait_ref.args.types().collect(),
                    ExistentialPredicate::Projection(projection) => projection
                        .args
                        .types()
                        .chain(projection.term.as_type())
                        .collect(),
                    ExistentialPredicate::AutoTrait(_) => Vec::new(),
                }
            };
            for (declared, handed) in declared.iter().zip(handed.iter()) {
                for parts in named(declared).into_iter().zip(named(handed)) {
                    nested_cow_rows(tcx, parts, found);
                }
            }
        }
        _ => {}
    }
}

/// The slice a box of one holds, `handed` by value or behind a reference, where the callee declares
/// it `declared`, a box of a type parameter's value or a reference to one: generic code that reads
/// where what its box holds lies places it by how its elements lie.
fn boxed_row<'tcx>(declared: Ty<'tcx>, handed: Ty<'tcx>) -> Option<Ty<'tcx>> {
    let (declared, handed) = match (declared.kind(), handed.kind()) {
        (TyKind::Ref(_, declared, _), TyKind::Ref(_, handed, _)) => (*declared, *handed),
        _ => (declared, handed),
    };
    let parameter = declared.boxed_ty()?;
    let row = handed.boxed_ty()?;
    (matches!(parameter.kind(), TyKind::Param(_) | TyKind::Alias(..)) && row.is_slice())
        .then_some(row)
}

/// The slice a `Cow` of one borrows, `handed` by value or behind a reference, where the callee
/// declares it `declared`, a type parameter's value or a `Cow` of one, or a reference to either:
/// generic code that keeps where what its `Cow` borrows lies places it by how its elements lie.
fn cow_row<'tcx>(tcx: TyCtxt<'tcx>, declared: Ty<'tcx>, handed: Ty<'tcx>) -> Option<Ty<'tcx>> {
    let peeled = |ty: Ty<'tcx>| match ty.kind() {
        TyKind::Ref(_, inner, _) => *inner,
        _ => ty,
    };
    let generic = |ty: Ty<'tcx>| matches!(ty.kind(), TyKind::Param(_) | TyKind::Alias(..));
    let cow_of = |ty: Ty<'tcx>| match ty.kind() {
        TyKind::Adt(adt, held) if tcx.is_diagnostic_item(sym::Cow, adt.did()) => {
            held.types().next()
        }
        _ => None,
    };
    let declared = peeled(declared);
    let row = cow_of(peeled(handed))?;
    let takes = generic(declared) || cow_of(declared).is_some_and(generic);
    (takes && row.is_slice()).then_some(row)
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
            | StdItem::Library(
                LibraryFunction::SliceSplitFirst
                    | LibraryFunction::SliceSplitLast
                    | LibraryFunction::SliceIterAsSlice
            )
    );
    row || matches!(item, StdItem::CollectionMethod(call) if matches!(
            call.operation,
            CollectionOperation::Get
                | CollectionOperation::GetKeyValue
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
                | CollectionOperation::GetDisjointMut
                | CollectionOperation::Range
                | CollectionOperation::RangeMut
                | CollectionOperation::Union
                | CollectionOperation::Intersection
                | CollectionOperation::Difference
                | CollectionOperation::SymmetricDifference
    ))
}
