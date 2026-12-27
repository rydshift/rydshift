//! The getters of slices, vectors, arrays and the standard library's collections where the crate
//! reads the addresses of references to what they give: each gives the `MutRef` of where the
//! element lies, by the layout the driver gives at the call (`rydshift_ir::body::ElementLayout`),
//! and so does a borrow of an element of a vector or a slice by its position. The collections'
//! getters are in `collections.rs`.

pub(super) mod collections;
mod ends;
mod runs;

use rydshift_ir::body::ElementLayout;
use rydshift_ir::call::std_methods::StdTraitMethodName;
use rydshift_ir::call::{Call, CallItem, TraitMethodId};
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::located::handed_location;
use rydshift_ir::places::indexes;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::ops::OpsFunction;
use rydshift_ir::std_item::slice::SliceFunction;
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use super::super::Lowering;
use super::super::references::without_copy;
use super::bounded::bounded;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};

/// What a getter of a row of elements gives: the member of `MutSlice` that gives it, and whether
/// it is handed a position.
#[derive(Clone, Copy)]
struct RowGetter {
    member: &'static str,
    positioned: bool,
}

/// The runtime's `ElementRow` of `layout`, where it is a row.
pub(crate) fn element_row(layout: ElementLayout<SwiftExpression>) -> Option<SwiftExpression> {
    match layout {
        ElementLayout::Row { size, align } => {
            Some(Runtime::ElementRow.value().call(vec![size, align]))
        }
        ElementLayout::Entries { .. }
        | ElementLayout::Nodes { .. }
        | ElementLayout::Payloads { .. } => None,
    }
}

/// Whether `call` is a mutable index, of the standard library's `IndexMut`.
fn indexes_to_change(call: &Call) -> bool {
    match &call.item {
        CallItem::Std(StdItem::Ops(OpsFunction::IndexMut)) => true,
        CallItem::TraitMethod {
            method: TraitMethodId::Std(method),
            ..
        } => method.method == StdTraitMethodName::IndexMut,
        CallItem::Std(_)
        | CallItem::Host(_)
        | CallItem::Function(_)
        | CallItem::TraitMethod { .. } => false,
    }
}

/// The getter of a row of elements `item` is, where it gives references to them.
fn row_getter(item: StdItem) -> Option<RowGetter> {
    let getter = |member: &'static str, positioned: bool| Some(RowGetter { member, positioned });
    match item {
        StdItem::Vec(VecFunction::First) | StdItem::Slice(SliceFunction::FirstMut) => {
            getter("firstMut", false)
        }
        StdItem::Vec(VecFunction::Iter | VecFunction::IntoIter)
        | StdItem::Slice(SliceFunction::IterMut) => getter("iterMut", false),
        StdItem::Slice(SliceFunction::Last | SliceFunction::LastMut) => getter("lastMut", false),
        StdItem::Slice(SliceFunction::Get | SliceFunction::GetMut) => getter("getMut", true),
        StdItem::Slice(SliceFunction::SplitFirstMut) => getter("splitFirstMut", false),
        StdItem::Slice(SliceFunction::SplitLastMut) => getter("splitLastMut", false),
        _ => None,
    }
}

/// The element of `row`, a vector, a slice or an array.
pub(crate) fn row_element(row: &Type) -> Option<&Type> {
    match row {
        Type::Slice(element) | Type::Array { element, .. } => Some(element),
        Type::Std(StdType::Vec, arguments) => arguments.first(),
        _ => None,
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// Whether a shared reference to `part` is the `MutRef` of its place.
    pub(crate) fn held_part(&self, part: &Type) -> bool {
        self.module.held_reference(&Type::Reference {
            mutable: false,
            pointee: Ty::new(part.clone()),
        })
    }

    /// The call of `item` that is `made`, a getter of the standard library's that gives references to
    /// elements the crate reads the addresses of, as its placed getter. `None` for any other.
    pub(crate) fn placed_std_call(
        &mut self,
        item: StdItem,
        call: &'ir Call,
        arguments: &'ir [Expression],
        made: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let span = made.span;
        if let Some(getter) = row_getter(item) {
            return self.placed_row_getter(getter, item, arguments, span, out);
        }
        if let StdItem::CollectionMethod(method) = item {
            return self.placed_collection_getter(method, (call, &made.ty), arguments, span, out);
        }
        if let Some(split) = self.placed_split_end(item, arguments, span, out) {
            return Some(split);
        }
        // What a slice's `Iter` that gives places has left, read as the elements.
        if item == StdItem::Library(LibraryFunction::SliceIterAsSlice)
            && let Some(iterator) = arguments.first()
            && let Type::Std(StdType::SliceIter, elements) = iterator.ty.peel_references()
            && elements.first().is_some_and(|element| self.held_part(element))
        {
            let left = self.value(iterator, out);
            return Some(left.map(|left| {
                left.member("heldSlice")
                    .call(Vec::new())
                    .member("shared")
            }));
        }
        self.placed_lending(item, arguments, span, out)
    }

    fn placed_row_getter(
        &mut self,
        getter: RowGetter,
        item: StdItem,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let receiver = arguments.first()?;
        // `into_iter` of a row given up gives its elements, not references to them.
        if item == StdItem::Vec(VecFunction::IntoIter)
            && !matches!(receiver.ty, Type::Reference { mutable: false, .. })
        {
            return None;
        }
        // `get` at a range gives a slice.
        if getter.positioned
            && let Some(index) = arguments.get(1)
            && !matches!(index.ty.peel_references(), Type::Int(_))
        {
            let slice = Type::Slice(Ty::new(row_element(receiver.ty.peel_references())?.clone()));
            let viewed = item == StdItem::Slice(SliceFunction::Get)
                && !bounded(&index.ty)
                && matches!(receiver.ty, Type::Reference { mutable: false, .. })
                && self.module.addressed_slice(&slice);
            // What it gives is inside an option, whose slice says where it lies if its row does: one
            // of a row handed as its value has no place, which reading its address reports.
            return viewed.then(|| {
                self.unread_in(std::slice::from_ref(receiver), |lowering| {
                    lowering.viewed_got(receiver, index, span, out)
                })
            });
        }
        let element = row_element(receiver.ty.peel_references())?.clone();
        if !self.held_part(&element) {
            return None;
        }
        Some(self.laid_out_getter(getter, receiver, arguments.get(1), &element, span, out))
    }

    fn laid_out_getter(
        &mut self,
        getter: RowGetter,
        receiver: &'ir Expression,
        position: Option<&'ir Expression>,
        element: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let row = self.laid_out_row(receiver, element, span, out)?;
        let handed = match position {
            Some(position) if getter.positioned => vec![self.value(position, out)?],
            Some(_) | None => Vec::new(),
        };
        Some(row.member(getter.member).call(handed))
    }

    /// The `MutSlice` of the elements of `receiver`, a vector, a slice or an array lent at `at`,
    /// laid out as the driver gives there, so a reference to each keeps where it lies.
    pub(crate) fn laid_out_row(
        &mut self,
        receiver: &'ir Expression,
        element: &Type,
        at: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let source = self.row_source(receiver, element, at, out)?;
        let row = self.row_at(at);
        Some(match row {
            Some(row) => source.member("laidOut").call(vec![row]),
            None => {
                self.unplaced(element, at);
                source
            }
        })
    }

    /// How the elements lie of the row the driver lays out at `at`.
    fn row_at(&self, at: SpanId) -> Option<SwiftExpression> {
        self.layout_at(at).and_then(element_row)
    }

    /// The `MutSlice` of where the elements of `receiver` lie: a vector's own, an array's place,
    /// a slice's where its reference keeps that.
    pub(crate) fn row_source(
        &mut self,
        receiver: &'ir Expression,
        element: &Type,
        at: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let inner = without_copy(receiver);
        if let Type::Std(StdType::Vec, _) = receiver.ty.peel_references() {
            let vector = self.value(receiver, out)?;
            return Some(Runtime::MutSlice.value().call_labelled("vector", vector));
        }
        // A boxed slice owns its elements.
        if let Type::Std(StdType::Box, held) = receiver.ty.peel_references()
            && matches!(held.first(), Some(Type::Slice(_)))
        {
            let boxed = self.value(receiver, out)?;
            return Some(Runtime::MutSlice.value().call_labelled("boxed", boxed));
        }
        if let ExpressionKind::Coerce {
            kind: CoercionKind::Unsize,
            operand,
        } = &inner.kind
            && let Type::Reference {
                mutable: true,
                pointee: array,
            } = &operand.ty
            && matches!(**array, Type::Array { .. })
            && !self.module.addressed_pointee(array)
        {
            self.through_row(array, element, at);
        }
        // A slice a closure borrows is read through the local its body names: the `MutSlice` of
        // the reference it was borrowed through, where that keeps where its elements lie.
        if let ExpressionKind::Local(local) = &inner.kind
            && matches!(receiver.ty, Type::Slice(_))
        {
            if let Some(name) = self.locals.get(local)
                && self.lent_rows.contains(name)
            {
                return Some(SwiftExpression::Name(name.clone()));
            }
            if !self.module.addressed_slice(&receiver.ty) {
                self.through_row(&receiver.ty, element, at);
                let value = self.value(receiver, out)?;
                return Some(super::unplaced_slice(value));
            }
        }
        match &receiver.ty {
            Type::Reference { mutable: true, .. } => return self.value(receiver, out),
            Type::Reference { mutable: false, .. } => {}
            _ => {
                let slice = self.value(receiver, out)?;
                self.unplaced(element, at);
                return Some(super::unplaced_slice(slice));
            }
        }
        // `&*r` of a reference to the row is `r`, and `&*boxed` of a boxed slice is the box.
        if let ExpressionKind::Borrow {
            mutable: false,
            place,
        } = &inner.kind
            && let ExpressionKind::Deref(referent) = &without_copy(place).kind
            && (matches!(&referent.ty, Type::Reference { pointee, .. } if row_element(pointee).is_some())
                || matches!(&referent.ty, Type::Std(StdType::Box, held)
                    if matches!(held.first(), Some(Type::Slice(_)))))
        {
            return self.row_source(referent, element, at, out);
        }
        // An array borrowed lies in its own place, which its type names once it is addressed.
        if let ExpressionKind::Coerce {
            kind: CoercionKind::Unsize,
            operand,
        } = &inner.kind
            && let Type::Reference { pointee: array, .. } = &operand.ty
            && matches!(**array, Type::Array { .. })
            && !self.module.addressed_pointee(array)
            && self.literal_address(operand).is_none()
            && self.referent_address(operand).is_none()
        {
            self.through_row(array, element, at);
        }
        let slice = Type::Slice(Ty::new(element.clone()));
        if matches!(&receiver.ty, Type::Reference { pointee, .. } if matches!(**pointee, Type::Array { .. }))
        {
            return self.addressed_array(receiver, &slice, at, out);
        }
        // A range of a row is a window of where its elements lie.
        if let Some(viewed) = self.viewed_borrow(inner, &slice, out) {
            return viewed;
        }
        if let Some(made) = self.addressed_elements(inner, &slice, out) {
            return made;
        }
        if !self.module.addressed_slice(&slice) {
            // The elements lie where a reference to the slice keeps them once it does.
            self.through_row(&slice, element, at);
            let value = self.value(receiver, out)?;
            return Some(super::unplaced_slice(value));
        }
        self.addressed(receiver, rydshift_ir::places::Keeping::Elsewhere, out)
    }

    /// The elements of what `holder` is lie where a reference to it keeps that once its type is
    /// addressed; until then a reference to one at `at` has no place.
    fn through_row(&self, holder: &Type, element: &Type, at: SpanId) {
        self.module
            .context
            .addresses
            .borrow_mut()
            .through(holder.clone(), element.clone());
        self.unplaced(element, at);
    }

    /// `&place`, where `place` is an element of a vector or a slice at a position: the `MutRef`
    /// of where it lies, as the driver lays out the elements at the index. `None` for any other.
    pub(crate) fn placed_element(
        &mut self,
        place: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let place = without_copy(place);
        let ExpressionKind::Index {
            base,
            index,
            caller,
            ..
        } = &place.kind
        else {
            return None;
        };
        if !matches!(index.ty.peel_references(), Type::Int(_)) {
            return None;
        }
        let element = match base.ty.peel_references() {
            Type::Slice(element) => element.as_ref().clone(),
            Type::Std(StdType::Vec, arguments) => arguments.first()?.clone(),
            _ => return None,
        };
        if !self.held_part(&element) {
            return None;
        }
        let span = place.span;
        let Some(caller) = caller else {
            self.module.error(
                span,
                "rydshift: a checked index without its caller location",
            );
            return Some(None);
        };
        Some(self.placed_index(base, index, *caller, &element, span, out))
    }

    /// `&mut place`, where `place` is an element of a slice, or what a mutable index of a
    /// collection gives: the `MutRef` of where it lies. `None` for any other.
    pub(crate) fn placed_place(
        &mut self,
        place: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        if let ExpressionKind::Deref(element) = &without_copy(place).kind {
            return self.placed_indexed_call(without_copy(element), out);
        }
        self.placed_element(place, out)
    }

    /// `Index::index(base, position)` of a vector or a slice: the `MutRef` of where the element
    /// lies, as the driver lays out the elements at the call. `None` for any other expression.
    pub(crate) fn placed_indexed_call(
        &mut self,
        expression: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let ExpressionKind::Call { call, arguments } = &expression.kind else {
            return None;
        };
        let [base, index] = arguments.as_slice() else {
            return None;
        };
        if !indexes(call) && !indexes_to_change(call) {
            return None;
        }
        if CollectionKind::of(&base.ty).is_some() {
            return self.placed_collection_index(call, [base, index], expression.span, out);
        }
        if !matches!(index.ty.peel_references(), Type::Int(_)) {
            return None;
        }
        let element = match base.ty.peel_references() {
            Type::Slice(element) => element.as_ref().clone(),
            Type::Std(StdType::Vec, arguments) => arguments.first()?.clone(),
            _ => return None,
        };
        let span = expression.span;
        if !self.held_part(&element) || self.row_at(span).is_none() {
            return None;
        }
        let Some(caller) = handed_location(call) else {
            self.module.error(
                span,
                "rydshift: a checked index without its caller location",
            );
            return Some(None);
        };
        Some(self.placed_index(base, index, caller, &element, span, out))
    }

    fn placed_index(
        &mut self,
        base: &'ir Expression,
        index: &'ir Expression,
        caller: rydshift_ir::symbol::CallerLocation,
        element: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        // A slice indexed is reached through its reference.
        let receiver = match &without_copy(base).kind {
            ExpressionKind::Deref(referent) => referent.as_ref(),
            _ => base,
        };
        let row = self.laid_out_row(receiver, element, span, out)?;
        let row = self.spill(row, out);
        let position = self.value(index, out)?;
        let location = self.caller_location(caller, span)?;
        Some(
            row.member("element")
                .call_with(vec![
                    Argument::unlabelled(position),
                    Argument {
                        label: Some("at".to_owned()),
                        value: location,
                    },
                ])
                .tried(),
        )
    }

    /// Whether a deref of `call` with `arguments` is a vector's, which gives its elements.
    pub(crate) fn vector_slice(call: &Call, arguments: &[Expression]) -> bool {
        let vector = arguments.first().is_some_and(|receiver| {
            matches!(receiver.ty.peel_references(), Type::Std(StdType::Vec, _))
        });
        vector
            && match &call.item {
                CallItem::TraitMethod {
                    method: TraitMethodId::Std(method),
                    ..
                } => method.method == StdTraitMethodName::Deref,
                CallItem::Std(StdItem::Vec(VecFunction::AsSlice)) => true,
                CallItem::Std(_)
                | CallItem::Host(_)
                | CallItem::Function(_)
                | CallItem::TraitMethod { .. } => false,
            }
    }
}
