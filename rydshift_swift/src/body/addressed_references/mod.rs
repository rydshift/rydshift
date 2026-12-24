//! Shared references to values Swift holds by value, where the crate reads the addresses of
//! pointers to them (`rydshift_ir::places::Addressed`). Such a reference is the `MutRef` of the
//! place it was made of, which keeps where that place lies, wherever its type is written; where it
//! is read as a value, its `MutRef` is read. A shared slice whose address the crate reads is the
//! `MutSlice` of where its elements lie where a local, a parameter or a function's result keeps it.
//!
//! Code that holds it as the value, a trait's requirement or the standard library where it takes
//! one of no type parameter, takes and gives the value (`signatures.rs`, `given.rs`). A reference
//! made of no place the back end names is a `MutRef` of no address, followed through the locals
//! that hold it to where its place is read (`places::KeptReferences`).

pub(crate) mod bound;
mod bounded;
pub(crate) mod copied;
mod elements;
pub(crate) mod given;
mod held;
mod lent;
mod literals;
pub(crate) mod pins;
pub(crate) mod placed;
pub(crate) mod signatures;
mod split;
pub(crate) mod standing;
mod uses;

use rydshift_ir::call::{CallItem, Proof, TraitId};
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::item::{Code, Function, Param};
use rydshift_ir::places::{
    Keeping, Parameter, boxed_pointer, formatted_guard, formatted_reference, read_again,
};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::{LocalId, SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::Lowering;
use super::references::without_copy;
use crate::SwiftCodegen;
use crate::index::Owner;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement, Type as SwiftType};

impl SwiftCodegen<'_> {
    /// Whether `ty` is an addressed reference: to a value Swift holds by value, or to a slice,
    /// whose address the crate reads.
    pub(crate) fn addressed_reference(&self, ty: &Type) -> bool {
        matches!(
            ty,
            Type::Reference { mutable: false, pointee }
                if self.addressed_pointee(pointee) || self.addressed_slice(pointee)
        )
    }

    /// Whether `function`, called directly, is handed and gives addressed references as
    /// `MutRef`s: a function of a module or of a type's own impl, which no trait's method stands
    /// for that a witness calls.
    pub(crate) fn addresses_signature(&self, function: &Function) -> bool {
        let own = matches!(
            self.context.index.function(function.symbol),
            Some((Owner::Module | Owner::Inherent(_), _))
        );
        own && matches!(function.code, Code::Body { .. } | Code::Declared { .. })
    }

    /// Whether the parameter, or the output, of `function` of type `ty` is an addressed
    /// reference it is handed or gives as its `MutRef`.
    pub(crate) fn addressed_parameter(&self, function: &Function, ty: &Type) -> bool {
        match ty {
            Type::Reference {
                mutable: false,
                pointee,
            } => {
                (self.addresses_signature(function)
                    || self.places_island_references(function)
                        && !matches!(**pointee, Type::Slice(_)))
                    && self.addressed_reference(ty)
                    && self.context.addressed.signature_holds(function, pointee)
            }
            _ => false,
        }
    }

    /// The type of an addressed reference to `pointee`: the `MutRef` of its place, and of a
    /// slice the `MutSlice` of where its elements lie.
    pub(crate) fn addressed_type(&self, pointee: &Type, span: SpanId) -> Option<SwiftType> {
        Some(match pointee {
            Type::Slice(element) => {
                Runtime::MutSlice.ty(vec![self.swift_type(element, Some(span))?])
            }
            _ => Runtime::MutRef.ty(vec![self.swift_type(pointee, Some(span))?]),
        })
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// `local`, a parameter or a `let` of an addressed reference, holds the `MutRef`.
    pub(crate) fn hold_addressed(&self, local: LocalId) {
        self.kept_references.borrow_mut().hold(local);
    }

    /// Whether the function `symbol` gives an addressed reference as its `MutRef`.
    fn gives_addressed(&self, symbol: SymbolId) -> bool {
        self.module
            .context
            .index
            .function(symbol)
            .is_some_and(|(_, function)| {
                self.module.addressed_parameter(function, &function.output)
            })
    }

    /// `expression`'s value, where it is an operand handed as an addressed reference's `MutRef`
    /// or one read as the value its stored `MutRef` refers to.
    pub(crate) fn value(
        &mut self,
        expression: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if let Some(standing) = self.standing_for(expression) {
            return Some(standing.value.clone());
        }
        if let Some(position) = self
            .kept_operands
            .iter()
            .position(|kept| std::ptr::eq(*kept, expression))
        {
            self.kept_operands.swap_remove(position);
            let handed = self
                .operand_parameters
                .iter()
                .position(|(kept, _)| std::ptr::eq(*kept, expression))
                .map(|position| self.operand_parameters.swap_remove(position).1);
            let outer = std::mem::replace(&mut self.handed_to, handed);
            let made = self.addressed(expression, Keeping::Elsewhere, out);
            self.handed_to = outer;
            return made;
        }
        let value = self.stored_value(expression, out)?;
        // A copy of the reference reads what its operand refers to already.
        let copied = matches!(expression.kind, ExpressionKind::Copy { .. });
        if !self.holds_addressed(expression) || copied {
            return Some(value);
        }
        Some(match &expression.ty {
            Type::Reference { pointee, .. } if matches!(**pointee, Type::Slice(_)) => {
                value.member("shared")
            }
            _ => value.member("value"),
        })
    }

    /// `expression`, an addressed reference, as the `MutRef` kept where `keeping` says.
    pub(crate) fn addressed(
        &mut self,
        expression: &'ir Expression,
        keeping: Keeping,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Type::Reference { pointee, .. } = &expression.ty else {
            return self.value(expression, out);
        };
        // Text says where it lies itself, which generic code reads as any reference's place.
        if matches!(**pointee, Type::Str) {
            let text = self.value(expression, out)?;
            return Some(
                Runtime::RawPointers
                    .value()
                    .member("placedText")
                    .call(vec![text]),
            );
        }
        let span = expression.span;
        let inner = without_copy(without_copy(expression).unscoped());
        // What a standard `deref` gives of what a holder other than a box owns lies apart from
        // the holder, which is handed to the standard library, and so read nowhere.
        if self.handed_to.is_some()
            && let ExpressionKind::Call { call, arguments } = &inner.kind
            && let CallItem::TraitMethod {
                trait_id: TraitId::Std(StdTrait::Deref | StdTrait::DerefMut),
                ..
            } = &call.item
            && arguments
                .first()
                .is_some_and(|holder| boxed_pointer(holder.ty.peel_references()).is_none())
        {
            let outer = self.handed_to.take();
            let made = self.unread_in(arguments, |lowering| {
                lowering.addressed(expression, keeping, out)
            });
            self.handed_to = outer;
            return made;
        }
        if let Some(standing) = self
            .standing_for(expression)
            .or_else(|| self.standing_for(inner))
        {
            return Some(standing.stored.clone());
        }
        if self.holds_addressed(inner) {
            let raw = self.stored_value(inner, out)?;
            if let ExpressionKind::TupleField { base, .. } = &inner.kind
                && let ExpressionKind::Local(called) = &without_copy(base).kind
                && self.called_with == Some(*called)
            {
                return Some(self.unplaced_addressed(raw, pointee, keeping, span));
            }
            if let ExpressionKind::Local(local) = &inner.kind {
                match keeping {
                    Keeping::Local(to) => self.copy_addressed(*local, to),
                    Keeping::Elsewhere if self.unread.contains(&span) => {}
                    Keeping::Elsewhere => self.use_addressed(*local, pointee, span),
                }
            }
            return Some(raw);
        }
        if let ExpressionKind::Borrow {
            mutable: false,
            place,
        } = &inner.kind
        {
            if let ExpressionKind::Deref(referent) = &without_copy(place).kind {
                // `&*r` of a reference `r` that keeps its place is `r`.
                if self.module.addressed_reference(&referent.ty) {
                    return self.addressed(referent, keeping, out);
                }
                // A mutable slice is the `MutSlice` of where its elements lie.
                if matches!(&referent.ty, Type::Reference { mutable: true, pointee } if matches!(**pointee, Type::Slice(_)))
                {
                    return self.value(referent, out);
                }
                // `&*` of a range of a slice that keeps where it lies is that range's view.
                if let Some(viewed) = self.addressed_elements(without_copy(referent), pointee, out)
                {
                    return viewed;
                }
            }
            // A slice a closure borrows through a reference that keeps where it lies is that
            // reference's `MutSlice`.
            if let ExpressionKind::Local(local) = &without_copy(place).kind
                && let Some(name) = self.locals.get(local)
                && self.lent_rows.contains(name)
            {
                return Some(SwiftExpression::Name(name.clone()));
            }
            if let Some(viewed) = self.addressed_range(place, pointee, out) {
                return viewed;
            }
            if let Type::Slice(_) = pointee.as_ref() {
                let value = self.value(place, out)?;
                return Some(self.unplaced_addressed(
                    unplaced_slice(value),
                    pointee,
                    keeping,
                    span,
                ));
            }
            let within = self.place_within(inner.span);
            let lying = self.borrowed_address(inner, place, within);
            if lying.is_none()
                && let Some(placed) = self.placed_element(place, out)
            {
                return placed;
            }
            if lying.is_none()
                && let Some(placed) = self.placed_guarded_part(inner, place, out)
            {
                return placed;
            }
            // `&*r` of what only a call gives as a `&mut` is that `MutRef`, which keeps its place.
            if lying.is_none()
                && let ExpressionKind::Deref(referent) = &without_copy(place).kind
                && matches!(referent.ty, Type::Reference { mutable: true, .. })
                && self.module.addressed_pointee(pointee)
            {
                return self.value(referent, out);
            }
            // A reference to a reference that keeps its place refers to that one's `MutRef`.
            let value = if self.module.addressed_reference(&place.ty) {
                self.addressed(place, Keeping::Elsewhere, out)?
            } else {
                self.value(place, out)?
            };
            let lying = lying.or_else(|| self.object_address(&value, pointee));
            return Some(match lying {
                Some(lying) => Runtime::RawPointers.value().member("fixed").call_with(vec![
                    Argument::unlabelled(value),
                    Argument {
                        label: Some("at".to_owned()),
                        value: lying,
                    },
                ]),
                None => {
                    self.reached_through(place, pointee);
                    self.unplaced_addressed(fixed(value), pointee, keeping, span)
                }
            });
        }
        // A reference made of a raw pointer is the `MutRef` the pointer is, which keeps its place.
        if let ExpressionKind::Coerce {
            kind: CoercionKind::PointerReference { check },
            operand,
        } = &inner.kind
            && !matches!(pointee.as_ref(), Type::Slice(_))
        {
            let lent = Type::Reference {
                mutable: true,
                pointee: pointee.clone(),
            };
            return self.pointer_reference(operand, check.as_ref(), &lent, span, out);
        }
        if let Some(placed) = self.placed_by_bound(inner, pointee, out) {
            return placed;
        }
        if let Some(viewed) = self.addressed_elements(inner, pointee, out) {
            return viewed;
        }
        if let Some(placed) = self.placed_indexed_call(inner, out) {
            return placed;
        }
        if let Some(placed) = self.placed_lent(inner, out) {
            return placed;
        }
        self.given_through(inner, pointee);
        let value = self.value(expression, out)?;
        if let Some(lying) = self.object_address(&value, pointee) {
            return Some(Runtime::RawPointers.value().member("fixed").call_with(vec![
                Argument::unlabelled(value),
                Argument {
                    label: Some("at".to_owned()),
                    value: lying,
                },
            ]));
        }
        // What a pattern bound lies where the driver measured it, where that is named.
        if let ExpressionKind::Local(local) = &inner.kind
            && let Some(lying) = self.known_place(*local)
        {
            return Some(Runtime::RawPointers.value().member("fixed").call_with(vec![
                Argument::unlabelled(value),
                Argument {
                    label: Some("at".to_owned()),
                    value: lying,
                },
            ]));
        }
        if let Some(lying) = self.literal_address(inner) {
            return Some(Runtime::RawPointers.value().member("fixed").call_with(vec![
                Argument::unlabelled(value),
                Argument {
                    label: Some("at".to_owned()),
                    value: lying,
                },
            ]));
        }
        Some(match pointee.as_ref() {
            Type::Slice(_) => {
                self.unplaced_addressed(unplaced_slice(value), pointee, keeping, span)
            }
            _ => self.unplaced_addressed(fixed(value), pointee, keeping, span),
        })
    }

    /// `let local = initializer;` of an addressed reference, which the local keeps as its
    /// `MutRef`.
    pub(crate) fn addressed_binding(
        &mut self,
        local: LocalId,
        initializer: Option<&'ir Expression>,
        out: &mut Vec<Statement>,
    ) -> Option<Vec<(LocalId, String)>> {
        let declared = self.body.local(local)?;
        let (span, ty) = (declared.span, &declared.ty);
        let Type::Reference { pointee, .. } = ty else {
            return None;
        };
        self.hold_addressed(local);
        let value = match initializer {
            Some(initializer) => Some(self.addressed(initializer, Keeping::Local(local), out)?),
            None => None,
        };
        let swift_type = Some(self.module.addressed_type(pointee, span)?);
        let name = self.declare(local, span);
        out.push(if self.variable(local) || value.is_none() {
            Statement::Var {
                name,
                ty: swift_type,
                value,
            }
        } else {
            Statement::Let {
                name,
                ty: swift_type,
                value,
            }
        });
        Some(Vec::new())
    }

    /// The `MutRef` a placeholder writes the address of where `proof` is the `fmt::Pointer` of an
    /// addressed reference: made again of the reference `format_args!` borrowed, where reading it
    /// again is reading a place. Any other is refused where the crate reads such addresses.
    pub(crate) fn pointer_argument(
        &mut self,
        proof: &Proof,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let formatted = &proof.trait_ref.self_ty;
        if proof.trait_ref.trait_id != TraitId::Std(StdTrait::Fmt(FmtTrait::Pointer))
            || !self.module.addressed_reference(formatted)
        {
            return None;
        }
        let Type::Reference { pointee, .. } = formatted else {
            return None;
        };
        if let [argument] = arguments
            && let Some(reference) = formatted_reference(self.body, argument)
            && reference.ty == *formatted
        {
            if read_again(reference) {
                // The tuple's other readers read its value alone; this one reads its place.
                let unread = std::mem::take(&mut self.unread);
                let made = self.addressed(reference, Keeping::Elsewhere, out);
                self.unread = unread;
                return made;
            }
            if formatted_guard(reference) {
                return None;
            }
        }
        self.unplaced(pointee, span);
        None
    }

    /// What the function being lowered does with the place each of `params` it holds as an
    /// addressed reference is handed.
    pub(crate) fn record_parameters(&self, function: SymbolId, params: &[Param]) {
        let kept = self.kept_references.borrow();
        if let Some(enclosing) = self.enclosing() {
            for (parameter, uses) in enclosing.closure_uses(&kept) {
                self.module
                    .context
                    .addresses
                    .borrow_mut()
                    .parameter(parameter, uses);
            }
        }
        for (position, param) in params.iter().enumerate() {
            if kept.holds(param.local) {
                self.module.context.addresses.borrow_mut().parameter(
                    Parameter::Function { function, position },
                    kept.uses_from(param.local),
                );
            }
        }
    }

    /// Where the place the addressed reference local `local` refers to lies, read at `span`.
    pub(crate) fn addressed_place(
        &self,
        local: LocalId,
        pointee: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let name = self.locals.get(&local)?.clone();
        self.use_addressed(local, pointee, span);
        Some(
            Runtime::RawPointers
                .value()
                .member("placeAddress")
                .call(vec![SwiftExpression::Name(name)]),
        )
    }
}

/// `MutSlice(slice: RawPointers.fixed(value))`: the `MutSlice` of a shared slice made of no place
/// Swift names.
pub(crate) fn unplaced_slice(value: SwiftExpression) -> SwiftExpression {
    Runtime::MutSlice
        .value()
        .call_labelled("slice", fixed(value))
}

/// `RawPointers.fixed(value)`: a `MutRef` of a shared reference made of no place Swift names.
pub(crate) fn fixed(value: SwiftExpression) -> SwiftExpression {
    Runtime::RawPointers
        .value()
        .member("fixed")
        .call(vec![value])
}
