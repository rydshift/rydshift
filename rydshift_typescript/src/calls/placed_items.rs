//! What a `for` loop over a borrowed collection is lent: each item where it lies, where the crate
//! reads the addresses of references to them.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Call, Proof, TraitId};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::places::{PlaceRoot, place_root, reborrowed, temporary};
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::collection_method::{CollectionCall, CollectionOperation};
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::vec::VecMethod;
use super::placed_getters::collection_namespace;

impl<'a> TsCodegen<'_, 'a> {
    /// `borrowed`, the collection `iterable` borrows for the `for` loop at `looped`, as the
    /// iterator that lends each item where it lies, where the crate reads the addresses of
    /// references to them. As it is where the crate reads none.
    pub(crate) fn placed_items(
        &self,
        borrowed: JsExpression<'a>,
        iterable: &Expression,
        looped: SpanId,
    ) -> Result<JsExpression<'a>, JsExpression<'a>> {
        let Type::Reference { mutable, pointee } = &iterable.ty else {
            return Err(borrowed);
        };
        let row = match pointee.as_ref() {
            Type::Slice(element) | Type::Array { element, .. } => Some(element.as_ref()),
            Type::Std(StdType::Vec, parts) => parts.first(),
            _ => None,
        };
        if let Some(element) = row {
            let laid_out = self.laid_out_row(borrowed, iterable, element, looped)?;
            let given = self.js.call(
                self.runtime_member(RuntimeValue::Vec, VecMethod::IterMut.as_str()),
                [laid_out],
            );
            return Ok(if *mutable {
                given
            } else {
                self.generic_parts(given, Some(element), false)
            });
        }
        let (Some(kind), Type::Std(_, parts)) = (CollectionKind::of(pointee), pointee.as_ref())
        else {
            return Err(borrowed);
        };
        for part in parts.iter() {
            // An object no reference places yet is addressed where the crate reads one's address.
            if self.lent_part(part, looped).is_some() && !self.placed_getter(looped) {
                self.unplaced(part, looped);
            }
        }
        let operation = if *mutable {
            CollectionOperation::IterMut
        } else {
            CollectionOperation::Iter
        };
        let call = CollectionCall { kind, operation };
        let mut values = vec![borrowed];
        match self.placed_collection_getter(call, parts, &mut values, looped) {
            Some(placed) => Ok(self.placed_getter_call(kind, placed, values)),
            None => Err(values.pop().unwrap_or_else(|| self.js.null())),
        }
    }

    /// `value`, the reference `reference` to an array, made a slice whose elements start where the
    /// array does: in what it is a part of, where it is one, once the array's own type is addressed.
    pub(crate) fn array_made_slice(
        &self,
        value: JsExpression<'a>,
        reference: &Expression,
    ) -> JsExpression<'a> {
        let whole = match &reborrowed(reference).kind {
            ExpressionKind::Borrow { place, .. } => {
                temporary(place)
                    || matches!(place_root(place), Some((PlaceRoot::Variable(_), false)))
            }
            _ => false,
        };
        if !whole
            && let Type::Reference { pointee: array, .. } = &reference.ty
            && !self.addressed.own().holds(array)
        {
            self.unplaced(array, reference.span);
        }
        self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "slicedArray"),
            [value],
        )
    }

    /// The first of `operands`, of `arguments` to an index that gives `output`, a range of an array
    /// whose address the crate reads: the array made a slice, whose elements start where it does.
    pub(crate) fn array_ranged(
        &self,
        operands: &mut [JsExpression<'a>],
        arguments: &[&Expression],
        output: &Type,
    ) {
        if let (Some(array), Some(base)) = (operands.first_mut(), arguments.first())
            && let Type::Reference { pointee, .. } = &base.ty
            && matches!(**pointee, Type::Array { .. })
            && let Type::Reference { pointee: range, .. } = output
            && matches!(**range, Type::Slice(_))
            && self.addressed.own().holds(range)
        {
            let whole = std::mem::replace(array, self.js.null());
            *array = self.array_made_slice(whole, base);
        }
    }

    /// The `Ref` of what `Index` of `indexed`, a deque or a map, gives at `key` in the call `call` at
    /// `span`, where the driver lays that out.
    pub(crate) fn placed_collection_index(
        &self,
        kind: CollectionKind,
        call: &Call,
        [indexed, key]: [&Expression; 2],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let layout = self.layout_at(span)?;
        let (lays_out, operands) = self.laid_out_collection(kind, layout)?;
        let traits: &[StdTrait] = match kind {
            CollectionKind::VecDeque => &[],
            CollectionKind::HashMap => &[
                StdTrait::View(ViewTrait::Borrow),
                StdTrait::Hash,
                StdTrait::PartialEq,
                StdTrait::BuildHasher,
            ],
            CollectionKind::BTreeMap => &[StdTrait::View(ViewTrait::Borrow), StdTrait::Ord],
            // A set, a heap and a list have no `Index`.
            CollectionKind::HashSet
            | CollectionKind::BTreeSet
            | CollectionKind::BinaryHeap
            | CollectionKind::LinkedList => return None,
        };
        // A map's own key and what it is looked up by both implement these, and the lookup uses the
        // latter's.
        let of_looked_up = |proof: &Proof, wanted: StdTrait| {
            !matches!(wanted, StdTrait::Hash | StdTrait::PartialEq | StdTrait::Ord)
                || matches!(&key.ty, Type::Reference { pointee, .. }
                if proof.trait_ref.self_ty == **pointee)
        };
        let required = |wanted: StdTrait| {
            call.proofs
                .iter()
                .flat_map(|proof| std::iter::once(proof).chain(&proof.nested))
                .find(|proof| {
                    proof.trait_ref.trait_id == TraitId::Std(wanted) && of_looked_up(proof, wanted)
                })
                .and_then(|proof| self.trait_record(proof, span))
        };
        let records: Vec<JsExpression<'a>> = traits
            .iter()
            .copied()
            .map(required)
            .collect::<Option<_>>()?;
        let arguments = [indexed, key];
        let mut values = self.operands(&arguments).into_iter();
        let laid_out = self
            .js
            .call(lays_out, values.next().into_iter().chain(operands));
        let handed: Vec<JsExpression<'a>> = std::iter::once(laid_out)
            .chain(values)
            .chain(records)
            .chain(self.handed_caller(call.caller, span))
            .collect();
        Some(self.js.call(
            self.runtime_member(collection_namespace(kind), "indexPlaced"),
            handed,
        ))
    }
}
