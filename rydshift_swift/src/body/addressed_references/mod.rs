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

pub(crate) mod given;
mod held;
mod literals;
pub(crate) mod placed;
pub(crate) mod signatures;

use rydshift_ir::call::{CallItem, Proof, TraitId};
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::item::{Code, Function, Param};
use rydshift_ir::located::handed_location;
use rydshift_ir::places::{
    Keeping, Parameter, PlaceRoot, Use, formatted_reference, place_root, read_again,
};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::ops::OpsFunction;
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
                self.addresses_signature(function)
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
        let span = expression.span;
        let inner = without_copy(expression);
        if self.holds_addressed(inner) {
            let raw = self.stored_value(inner, out)?;
            if let ExpressionKind::Local(local) = &inner.kind {
                match keeping {
                    Keeping::Local(to) => self.copy_addressed(*local, to),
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
            let value = self.value(place, out)?;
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
        if let Some(viewed) = self.addressed_elements(inner, pointee, out) {
            return viewed;
        }
        let value = self.value(expression, out)?;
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

    /// `expression`, a shared reference to the slice `pointee` the crate reads the address of,
    /// as the `MutSlice` of where its elements lie, where it is made of where they do: a range
    /// of a reference that keeps that, or an array borrowed whole. `None` for any other.
    pub(super) fn addressed_elements(
        &mut self,
        expression: &'ir Expression,
        pointee: &Type,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        if !matches!(pointee, Type::Slice(_)) {
            return None;
        }
        let span = expression.span;
        match &expression.kind {
            // A vector's slice is every element it holds.
            ExpressionKind::Call { call, arguments } if Self::vector_slice(call, arguments) => {
                let vector = arguments.first()?;
                Some(
                    self.value(vector, out)
                        .map(|vector| Runtime::MutSlice.value().call_labelled("vector", vector)),
                )
            }
            ExpressionKind::Call { call, arguments }
                if matches!(call.item, CallItem::Std(StdItem::Ops(OpsFunction::Index)))
                    && let [base, index] = arguments.as_slice()
                    && !matches!(index.ty.peel_references(), Type::Int(_))
                    && let Type::Reference {
                        mutable,
                        pointee: indexed,
                    } = &base.ty
                    && matches!(**indexed, Type::Slice(_))
                    && (*mutable || self.module.addressed_reference(&base.ty)) =>
            {
                Some(self.viewed_range(base, index, handed_location(call), span, out))
            }
            ExpressionKind::Coerce {
                kind: CoercionKind::Unsize,
                operand,
            } if matches!(&operand.ty, Type::Reference { mutable: false, pointee } if matches!(**pointee, Type::Array { .. })) => {
                Some(self.addressed_array(operand, pointee, span, out))
            }
            _ => None,
        }
    }

    /// A borrow of `place`, a part of what a shared reference refers to that Swift cannot name
    /// where it lies, is made: the part lies where the referent does once its reference keeps it.
    fn reached_through(&self, place: &Expression, pointee: &Type) {
        if let Some((PlaceRoot::Referred(referred), true)) = place_root(place)
            && let Type::Reference {
                mutable: false,
                pointee: holder,
            } = &referred.ty
            && !self.module.addressed_pointee(holder)
        {
            self.module
                .context
                .addresses
                .borrow_mut()
                .through(holder.as_ref().clone(), pointee.clone());
        }
    }

    /// A borrow of `place`, the slice at a range of a slice whose reference keeps where it lies,
    /// as the `MutSlice` of where the range lies. `None` for any other place.
    fn addressed_range(
        &mut self,
        place: &'ir Expression,
        pointee: &Type,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let ExpressionKind::Index {
            base,
            index,
            caller,
            ..
        } = &without_copy(place).kind
        else {
            return None;
        };
        let reference = match &without_copy(base).kind {
            ExpressionKind::Deref(reference) => reference.as_ref(),
            _ => base.as_ref(),
        };
        let viewed = matches!(pointee, Type::Slice(_))
            && !matches!(index.ty.peel_references(), Type::Int(_))
            && matches!(
                &reference.ty,
                Type::Reference { mutable, pointee: indexed }
                    if matches!(**indexed, Type::Slice(_))
                        && (*mutable || self.module.addressed_reference(&reference.ty))
            );
        viewed.then(|| self.viewed_range(reference, index, *caller, place.span, out))
    }

    /// `operand`, a shared borrow of an array, as the `MutSlice` of all of it where it lies.
    fn addressed_array(
        &mut self,
        operand: &'ir Expression,
        pointee: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let lying = self
            .literal_address(operand)
            .or_else(|| self.referent_address(operand));
        let array = self.value(operand, out)?;
        let place = match lying {
            Some(lying) => Runtime::RawPointers.value().member("fixed").call_with(vec![
                Argument::unlabelled(array),
                Argument {
                    label: Some("at".to_owned()),
                    value: lying,
                },
            ]),
            None => {
                self.unplaced(pointee, span);
                self.reached_reference(operand, pointee);
                fixed(array)
            }
        };
        Some(Runtime::MutSlice.value().call_labelled("array", place))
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
            && read_again(reference)
        {
            return self.addressed(reference, Keeping::Elsewhere, out);
        }
        self.unplaced(pointee, span);
        None
    }

    /// `made`, a `MutRef` of no address, kept where `keeping` says.
    fn unplaced_addressed(
        &self,
        made: SwiftExpression,
        pointee: &Type,
        keeping: Keeping,
        span: SpanId,
    ) -> SwiftExpression {
        match keeping {
            Keeping::Local(local) => {
                let refused = self.kept_references.borrow_mut().unplaced_in(local);
                for used in refused {
                    self.refuse(used);
                }
            }
            Keeping::Elsewhere => self.refuse(Use {
                pointee: pointee.clone(),
                span,
                to: self.handed_to,
            }),
        }
        made
    }

    /// `to` is given the reference `from` holds.
    fn copy_addressed(&self, from: LocalId, to: LocalId) {
        let refused = self.kept_references.borrow_mut().copied(from, to);
        for used in refused {
            self.refuse(used);
        }
    }

    /// The place `local` refers to is read, or `local` is handed on, at `span`: to the parameter
    /// the reference being lowered is handed to, where it is one of the crate's.
    pub(crate) fn use_addressed(&self, local: LocalId, pointee: &Type, span: SpanId) {
        let used = Use {
            pointee: pointee.clone(),
            span,
            to: self.handed_to,
        };
        if self.kept_references.borrow_mut().used(local, used.clone()) {
            self.refuse(used);
        }
    }

    /// A use of a reference of no place, refused where its place may be read.
    fn refuse(&self, used: Use) {
        self.module.context.addresses.borrow_mut().refuse(used);
    }

    /// What the function being lowered does with the place each of `params` it holds as an
    /// addressed reference is handed.
    pub(crate) fn record_parameters(&self, function: SymbolId, params: &[Param]) {
        let kept = self.kept_references.borrow();
        for (position, param) in params.iter().enumerate() {
            if kept.holds(param.local) {
                self.module.context.addresses.borrow_mut().parameter(
                    Parameter { function, position },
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
fn fixed(value: SwiftExpression) -> SwiftExpression {
    Runtime::RawPointers
        .value()
        .member("fixed")
        .call(vec![value])
}
