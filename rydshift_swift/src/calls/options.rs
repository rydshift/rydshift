//! The methods of `Option` and `Result`, and `bool::then`: each a method of the runtime's on the
//! value, or on a `&mut` of an option for those that change it in place.

use rydshift_ir::call::{Call, Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::option_result::OptionResultFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::iterators::owning::Called;
use crate::body::Lowering;
use crate::calls::proof_of;
use crate::items::names::method_name;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::{changed_in_place, substituted};

/// Whether a method of the runtime's may panic, and so is tried.
#[derive(Clone, Copy)]
enum Panics {
    Never,
    May,
}

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn option_result_call(
        &mut self,
        function: OptionResultFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let mut values = self.operands(arguments.iter(), out)?;
        let owned =
            self.owned_closures(&mut values, arguments, None, Called::ByValue, span, out)?;
        let mut values = values.into_iter();
        let (Some(receiver), Some(held)) = (values.next(), arguments.first()) else {
            self.module.error(
                span,
                "rydshift: a method of an option or a result without what it is of",
            );
            return None;
        };
        let rest: Vec<SwiftExpression> = values.collect();
        let method = |name: &str, arguments: Vec<SwiftExpression>, panics: Panics| {
            let called = receiver.clone().member(name).call(arguments);
            match panics {
                Panics::Never => called,
                Panics::May => called.tried(),
            }
        };
        let witness = |lowering: &Self, by: StdTrait| -> Option<SwiftExpression> {
            let Some(proof) = proof_of(&call.proofs, by) else {
                lowering.module.error(
                    span,
                    "rydshift: a method of an option or a result without the impl it calls",
                );
                return None;
            };
            Some(SwiftExpression::Metatype(
                lowering.module.witness_type(proof, span)?,
            ))
        };
        // An unwrap's or an expect's witness, then the drop of the part of the result it gives
        // up as it panics, where that has glue: the value (0) or the error (1).
        let failing = |lowering: &Self, mut handed: Vec<SwiftExpression>, part: usize| {
            handed.push(witness(lowering, StdTrait::Fmt(FmtTrait::Debug))?);
            if let Type::Std(StdType::Result, parts) = &held.ty
                && let Some(given_up) = parts.get(part)
                && lowering.module.has_glue(given_up, span)?
            {
                handed.push(lowering.module.dropping_closure(given_up, span)?);
            }
            Some(handed)
        };
        // What an option lends of its payload is the place of it, which an object of the
        // runtime's would be itself.
        let lent = |lowering: &Self, name: &str, rest: Vec<SwiftExpression>, panics: Panics| {
            if payload(&held.ty).is_some_and(changed_in_place) {
                return lowering.module.unsupported(
                    Some(span),
                    "a payload of an option lent where it is an object of the runtime's",
                );
            }
            Some(method(name, rest, panics))
        };
        let made = match function {
            OptionResultFunction::BoolThenSome => method("thenSome", rest, Panics::Never),
            OptionResultFunction::BoolThen => method("then", rest, Panics::May),
            OptionResultFunction::OptionUnwrap => method("unwrap", rest, Panics::May),
            OptionResultFunction::OptionExpect => method("expect", rest, Panics::May),
            OptionResultFunction::OptionIsSome => receiver.member("isSome"),
            OptionResultFunction::OptionIsNone => receiver.member("isNone"),
            OptionResultFunction::OptionMap => method("map", rest, Panics::May),
            OptionResultFunction::OptionAndThen | OptionResultFunction::ResultAndThen => {
                method("andThen", rest, Panics::May)
            }
            OptionResultFunction::OptionOrElse | OptionResultFunction::ResultOrElse => {
                method("orElse", rest, Panics::May)
            }
            OptionResultFunction::OptionOr => method("or", rest, Panics::Never),
            OptionResultFunction::OptionXor => method("xor", rest, Panics::Never),
            OptionResultFunction::OptionFilter => method("filter", rest, Panics::May),
            OptionResultFunction::OptionUnwrapOr | OptionResultFunction::ResultUnwrapOr => {
                method("unwrapOr", rest, Panics::Never)
            }
            // `unwrap_or_else` tracks its caller only to hand it to the closure it calls, which
            // tracks none: its location is handed to nothing.
            OptionResultFunction::OptionUnwrapOrElse => {
                self.caller_consumed = true;
                method("unwrapOrElse", rest, Panics::May)
            }
            OptionResultFunction::OptionUnwrapOrDefault
            | OptionResultFunction::ResultUnwrapOrDefault => method(
                "unwrapOrDefault",
                vec![witness(self, StdTrait::Default)?],
                Panics::May,
            ),
            OptionResultFunction::OptionOkOr => method("okOr", rest, Panics::Never),
            OptionResultFunction::OptionOkOrElse => method("okOrElse", rest, Panics::May),
            OptionResultFunction::OptionZip => method("zip", rest, Panics::Never),
            OptionResultFunction::OptionFlatten => method("flatten", rest, Panics::Never),
            OptionResultFunction::OptionUnzip => method("unzip", rest, Panics::Never),
            OptionResultFunction::OptionIsSomeAnd => method("isSomeAnd", rest, Panics::May),
            OptionResultFunction::OptionIsNoneOr => method("isNoneOr", rest, Panics::May),
            OptionResultFunction::OptionMapOr => method("mapOr", rest, Panics::May),
            OptionResultFunction::OptionMapOrElse => method("mapOrElse", rest, Panics::May),
            // A shared reference is the value it refers to, and a copy of one Swift's own.
            OptionResultFunction::OptionAsRef | OptionResultFunction::OptionCopied => receiver,
            OptionResultFunction::OptionCloned | OptionResultFunction::ResultCloned => {
                method("cloned", vec![witness(self, StdTrait::Clone)?], Panics::May)
            }
            OptionResultFunction::OptionAsDeref => {
                self.dereferenced_payload(receiver, &held.ty, &call.proofs, span)?
            }
            OptionResultFunction::OptionAsDerefMut => {
                self.mutably_dereferenced_payload(receiver, &held.ty, span)?
            }
            OptionResultFunction::OptionTake => method("take", rest, Panics::Never),
            OptionResultFunction::OptionTakeIf => method("takeIf", rest, Panics::May),
            OptionResultFunction::OptionReplace => method("replace", rest, Panics::Never),
            OptionResultFunction::OptionInsert => {
                let mut handed = rest;
                let panics = if let Some(payload) = payload(&held.ty)
                    && self.module.has_glue(payload, span)?
                {
                    handed.push(self.module.dropping_closure(payload, span)?);
                    Panics::May
                } else {
                    Panics::Never
                };
                lent(self, "insert", handed, panics)?
            }
            OptionResultFunction::OptionGetOrInsert => {
                lent(self, "getOrInsert", rest, Panics::Never)?
            }
            OptionResultFunction::OptionGetOrInsertWith => {
                lent(self, "getOrInsertWith", rest, Panics::May)?
            }
            OptionResultFunction::OptionIter | OptionResultFunction::OptionIntoIter => {
                self.iterator_of(receiver, &held.ty, &call.proofs, span)?
            }
            OptionResultFunction::ResultIntoIter => {
                self.result_items(receiver, &held.ty, call, span)?
            }
            OptionResultFunction::ResultUnwrap => {
                method("unwrap", failing(self, Vec::new(), 1)?, Panics::May)
            }
            OptionResultFunction::ResultExpect => {
                method("expect", failing(self, rest, 1)?, Panics::May)
            }
            OptionResultFunction::ResultUnwrapErr => {
                method("unwrapErr", failing(self, Vec::new(), 0)?, Panics::May)
            }
            OptionResultFunction::ResultExpectErr => {
                method("expectErr", failing(self, rest, 0)?, Panics::May)
            }
            OptionResultFunction::ResultIsOk => receiver.member("isOk"),
            OptionResultFunction::ResultIsErr => receiver.member("isErr"),
            OptionResultFunction::ResultMap => method("map", rest, Panics::May),
            OptionResultFunction::ResultMapErr => method("mapErr", rest, Panics::May),
            OptionResultFunction::ResultOk => method("ok", rest, Panics::Never),
            OptionResultFunction::ResultErr => method("err", rest, Panics::Never),
            // A `&mut` of an object of the runtime's is the object, which the option holds.
            OptionResultFunction::OptionAsMut
                if payload(&held.ty).is_some_and(changed_in_place) =>
            {
                receiver.member("value")
            }
            OptionResultFunction::OptionAsMut => method("asMut", rest, Panics::Never),
            OptionResultFunction::OptionGetOrInsertDefault => lent(
                self,
                "getOrInsertDefault",
                vec![witness(self, StdTrait::Default)?],
                Panics::May,
            )?,
            // The place of what the result holds; a `&mut` of an object of the runtime's would be
            // the object.
            OptionResultFunction::ResultAsMut => {
                if let Type::Std(StdType::Result, parts) = held.ty.peel_references()
                    && parts.iter().any(changed_in_place)
                {
                    return self.module.unsupported(
                        Some(span),
                        "`as_mut` of a result that holds an object of the runtime's",
                    );
                }
                method("asMut", rest, Panics::Never)
            }
            OptionResultFunction::OptionIterMut | OptionResultFunction::ResultIterMut => {
                return self.module.unsupported(
                    Some(span),
                    &format!("the standard library's `{function:?}`"),
                );
            }
        };
        // A closure the method never calls is dropped as it returns.
        if owned.is_empty() {
            return Some(made);
        }
        self.dropping_after_made(made, owned, output, span)
    }

    /// `as_deref` of `option`, of `ty`: an option of what its payload dereferences to, as the
    /// payload's `Deref` does. A reference is what it refers to, a `String` its text and a vector
    /// its elements; a box and an `Rc` hold their value; a type of the crate's dereferences
    /// through its own impl, which `proofs` selects, and a type parameter through the witness of
    /// its bound, whose `Target` is what it gives.
    fn dereferenced_payload(
        &mut self,
        option: SwiftExpression,
        ty: &Type,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let refused = |lowering: &Self| {
            lowering
                .module
                .unsupported(Some(span), "`as_deref` of an option of this type")
        };
        let Some(held) = payload(ty) else {
            return refused(self);
        };
        let name = self.fresh("held");
        let bound = SwiftExpression::Name(name.clone());
        let (output, dereferenced, panics) = match held {
            // A shared reference is the value, and a `&mut` of an object of the runtime's the
            // object, either of which is what a shared one of it is.
            Type::Reference { mutable: false, .. } => return Some(option),
            Type::Reference {
                mutable: true,
                pointee,
            } if changed_in_place(pointee) => return Some(option),
            Type::Reference {
                mutable: true,
                pointee,
            } => (
                self.named_ty(pointee, span)?,
                bound.member("value"),
                Panics::Never,
            ),
            Type::Std(StdType::String, _) => (
                self.named_ty(&Type::Str, span)?,
                bound.member("str"),
                Panics::Never,
            ),
            Type::Std(StdType::Vec, elements) if let Some(element) = elements.first() => (
                self.named_ty(&Type::Slice(Box::new(element.clone())), span)?,
                SwiftExpression::Whole(Box::new(bound.member("elements"))),
                Panics::Never,
            ),
            // A box of a function is the function's `Owning`, which holds no `value`.
            Type::Std(StdType::Box | StdType::Rc, parts)
                if let Some(inner) = parts.first()
                    && self.module.callable_signature(inner).is_none() =>
            {
                (
                    self.named_ty(inner, span)?,
                    bound.member("value"),
                    Panics::Never,
                )
            }
            Type::Adt(..) => {
                let (target, witness) = self.deref_impl(proofs, span)?;
                let called = deref_call(witness, bound);
                (self.named_ty(&target, span)?, called, Panics::May)
            }
            Type::Parameter(_) => {
                let Some(proof) = proof_of(proofs, StdTrait::Deref) else {
                    self.module.error(
                        span,
                        "rydshift: a method of an option or a result without the impl it calls",
                    );
                    return None;
                };
                let witness = self.module.witness_type(proof, span)?;
                let target = witness.clone().member("Target", Vec::new());
                (target, deref_call(witness, bound), Panics::May)
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Std(..)
            | Type::Projection { .. }
            | Type::Host(_) => return refused(self),
        };
        let params = vec![(name, self.named_ty(held, span)?)];
        let throws = match panics {
            Panics::Never => None,
            Panics::May => Some(crate::runtime::panics()),
        };
        let mapped = option.member("map").call(vec![SwiftExpression::Closure {
            params,
            throws,
            output,
            body: vec![Statement::Return(Some(dereferenced))],
        }]);
        Some(match panics {
            Panics::Never => mapped,
            Panics::May => mapped.tried(),
        })
    }

    /// The target of the crate's `Deref` impl among `proofs`, at the proof's types, and the
    /// impl's witness.
    fn deref_impl(&self, proofs: &[Proof], span: SpanId) -> Option<(Type, SwiftType)> {
        let Some(proof) = proof_of(proofs, StdTrait::Deref) else {
            self.module.error(
                span,
                "rydshift: a method of an option or a result without the impl it calls",
            );
            return None;
        };
        let ProofSource::Local(symbol) = &proof.source else {
            return self
                .module
                .unsupported(Some(span), "`as_deref` of an option of this type");
        };
        let unavailable = "rydshift: the selected `Deref` impl is unavailable";
        let Some(implementation) = self.module.context.index.implementation(*symbol) else {
            self.module.error(span, unavailable);
            return None;
        };
        let Some(target) = implementation
            .associated_types
            .iter()
            .find(|associated| associated.id == AssociatedTypeId::Std(StdAssociatedType::Target))
        else {
            self.module.error(span, unavailable);
            return None;
        };
        let target = substituted(
            &target.ty,
            &implementation.generics.params,
            &proof.type_arguments,
        );
        Some((target, self.module.witness_type(proof, span)?))
    }

    /// `as_deref_mut` of `option`, a `&mut` of an option of `ty`: an option of a `&mut` of
    /// what the box it holds holds, which is the object where that is one of the runtime's, or
    /// of the elements of the vector it holds. A box and a vector are objects, so a write through
    /// one reaches the option's.
    fn mutably_dereferenced_payload(
        &mut self,
        option: SwiftExpression,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let refused = |lowering: &Self| {
            lowering
                .module
                .unsupported(Some(span), "`as_deref_mut` of an option of this type")
        };
        let Type::Reference {
            mutable: true,
            pointee,
        } = ty
        else {
            return refused(self);
        };
        let Some(held) = payload(pointee) else {
            return refused(self);
        };
        let name = self.fresh("held");
        let bound = SwiftExpression::Name(name.clone());
        let (target, lent) = match held {
            Type::Std(StdType::Vec, elements) if let Some(element) = elements.first() => (
                Type::Slice(Box::new(element.clone())),
                self.mutable_slice(bound, held, span)?,
            ),
            Type::Std(StdType::Box, parts)
                if let Some(inner) = parts.first()
                    && !matches!(inner, Type::Function { .. }) =>
            {
                let contents = bound.member("value");
                let lent = if changed_in_place(inner) {
                    contents
                } else {
                    self.place_reference(contents, inner, span)?
                };
                (inner.clone(), lent)
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => return refused(self),
        };
        let params = vec![(name, self.named_ty(held, span)?)];
        let output = self.named_ty(
            &Type::Reference {
                mutable: true,
                pointee: Box::new(target),
            },
            span,
        )?;
        // The option is read through the `MutRef` a `&mut` of it is.
        Some(
            option
                .member("value")
                .member("map")
                .call(vec![SwiftExpression::Closure {
                    params,
                    throws: None,
                    output,
                    body: vec![Statement::Return(Some(lent))],
                }]),
        )
    }

    /// An iterator of what `Ok` holds of `result`, of `ty`: its `iter`, and its `into_iter`,
    /// which are one where a borrow is what it borrows.
    pub(super) fn result_items(
        &mut self,
        result: SwiftExpression,
        ty: &Type,
        call: &'ir Call,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Type::Std(StdType::Result, parts) = ty.peel_references() else {
            self.module
                .error(span, "rydshift: an iterator of a result of no result");
            return None;
        };
        let ok = result.member("ok").call(Vec::new());
        let option = Type::Std(StdType::Option, parts.iter().take(1).cloned().collect());
        self.iterator_of(ok, &option, &call.proofs, span)
    }
}

/// `Deref::deref` of `value` by `witness`, the impl's or a bound's.
fn deref_call(witness: SwiftType, value: SwiftExpression) -> SwiftExpression {
    SwiftExpression::TypeName(witness)
        .member(&method_name("deref", TraitId::Std(StdTrait::Deref)))
        .call(vec![value])
        .tried()
}

/// What an option of `ty`, behind any references, holds.
fn payload(ty: &Type) -> Option<&Type> {
    if let Type::Std(StdType::Option, parts) = ty.peel_references() {
        parts.first()
    } else {
        None
    }
}
