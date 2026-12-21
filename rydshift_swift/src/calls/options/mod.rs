//! The methods of `Option` and `Result`, and `bool::then`: each a method of the runtime's on the
//! value, or on a `&mut` of an option for those that change it in place.

mod derefs;

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::option_result::OptionResultFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::iterators::owning::Called;
use super::option_parts::{deref_call, payload};
use crate::body::Lowering;
use crate::calls::proof_of;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::mutable_reference_is_object;

/// Whether a method of the runtime's may panic, and so is tried.
#[derive(Clone, Copy)]
pub(super) enum Panics {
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
        // Of the flow a short-circuiting fold an impl writes its own of steps with, what goes on,
        // what stops, and the `ControlFlow` of either; elsewhere the same of the impl of `Try`,
        // or of `FromResidual`, the call's proof selects.
        let operation = if function == OptionResultFunction::TryFromOutput {
            Some(("proceed", "fromOutput"))
        } else if function == OptionResultFunction::TryFromResidual {
            Some(("stop", "fromResidual"))
        } else if function == OptionResultFunction::TryBranch {
            Some(("branched", "branch"))
        } else {
            None
        };
        if let Some((flowing, witnessed)) = operation {
            let (Some(value), true) = (values.pop(), values.is_empty()) else {
                self.module.error(
                    span,
                    "rydshift: an operation of a fold's flow without one value",
                );
                return None;
            };
            if let Some(proof) = call.proofs.first() {
                return Some(
                    SwiftExpression::TypeName(self.module.witness_type(proof, span)?)
                        .member(witnessed)
                        .call(vec![value])
                        .tried(),
                );
            }
            return Some(if function == OptionResultFunction::TryBranch {
                value.member(flowing)
            } else {
                SwiftExpression::TypeName(self.ty(output, span)?)
                    .member(flowing)
                    .call(vec![value])
            });
        }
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
        let lent = |name: &str, rest: Vec<SwiftExpression>, panics: Panics| {
            let lent = method(name, rest, panics);
            Some(
                if payload(&held.ty).is_some_and(mutable_reference_is_object) {
                    lent.member("value")
                } else {
                    lent
                },
            )
        };
        let made = match function {
            OptionResultFunction::TryFromOutput
            | OptionResultFunction::TryBranch
            | OptionResultFunction::TryFromResidual => {
                self.module.error(
                    span,
                    "rydshift: an operation of a fold's flow without one value",
                );
                return None;
            }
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
            OptionResultFunction::OptionUnwrapOrDefault => method(
                "unwrapOrDefault",
                vec![witness(self, StdTrait::Default)?],
                Panics::May,
            ),
            OptionResultFunction::ResultUnwrapOrDefault => {
                let mut handed = vec![witness(self, StdTrait::Default)?];
                let Type::Std(StdType::Result, parts) = &held.ty else {
                    self.module.error(
                        span,
                        "rydshift: `Result::unwrap_or_default` called on no result",
                    );
                    return None;
                };
                if let Some(error) = parts.get(1)
                    && self.module.has_glue(error, span)?
                {
                    handed.push(self.module.dropping_closure(error, span)?);
                }
                method("unwrapOrDefault", handed, Panics::May)
            }
            OptionResultFunction::OptionOkOr => method("okOr", rest, Panics::Never),
            OptionResultFunction::OptionOkOrElse => method("okOrElse", rest, Panics::May),
            OptionResultFunction::OptionZip => method("zip", rest, Panics::Never),
            OptionResultFunction::OptionFlatten => method("flatten", rest, Panics::Never),
            OptionResultFunction::OptionUnzip => method("unzip", rest, Panics::Never),
            OptionResultFunction::OptionIsSomeAnd => method("isSomeAnd", rest, Panics::May),
            OptionResultFunction::OptionIsNoneOr => method("isNoneOr", rest, Panics::May),
            OptionResultFunction::OptionMapOr => method("mapOr", rest, Panics::May),
            OptionResultFunction::OptionMapOrElse => method("mapOrElse", rest, Panics::May),
            // A shared reference is the value it refers to, and a copy of one Swift's own; one that
            // keeps where it lies is read for the value.
            OptionResultFunction::OptionCopied | OptionResultFunction::OptionCloned
                if payload(&held.ty).is_some_and(|payload| self.module.held_reference(payload)) =>
            {
                let value = receiver.member("placedValue").call(Vec::new());
                if function == OptionResultFunction::OptionCopied {
                    value
                } else {
                    value
                        .member("cloned")
                        .call(vec![witness(self, StdTrait::Clone)?])
                        .tried()
                }
            }
            OptionResultFunction::OptionAsRef | OptionResultFunction::OptionCopied => receiver,
            OptionResultFunction::OptionCloned | OptionResultFunction::ResultCloned => {
                method("cloned", vec![witness(self, StdTrait::Clone)?], Panics::May)
            }
            OptionResultFunction::OptionAsDeref => {
                self.dereferenced_payload(receiver, &held.ty, output, &call.proofs, span)?
            }
            OptionResultFunction::OptionAsDerefMut => {
                self.mutably_dereferenced_payload(receiver, &held.ty, output, &call.proofs, span)?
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
                lent("insert", handed, panics)?
            }
            OptionResultFunction::OptionGetOrInsert => {
                let mut handed = rest;
                let panics = if let Some(payload) = payload(&held.ty)
                    && self.module.has_glue(payload, span)?
                {
                    handed.push(self.module.dropping_closure(payload, span)?);
                    Panics::May
                } else {
                    Panics::Never
                };
                lent("getOrInsert", handed, panics)?
            }
            OptionResultFunction::OptionGetOrInsertWith => {
                lent("getOrInsertWith", rest, Panics::May)?
            }
            OptionResultFunction::OptionIter | OptionResultFunction::OptionIntoIter => {
                self.iterator_of(receiver, &held.ty, &call.proofs, span)?
            }
            OptionResultFunction::ResultIntoIter => {
                self.result_items(receiver, &held.ty, true, span, out)?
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
                if payload(&held.ty).is_some_and(mutable_reference_is_object) =>
            {
                receiver.member("value")
            }
            OptionResultFunction::OptionAsMut => method("asMut", rest, Panics::Never),
            OptionResultFunction::OptionGetOrInsertDefault => lent(
                "getOrInsertDefault",
                vec![witness(self, StdTrait::Default)?],
                Panics::May,
            )?,
            // The place of what the result holds; a `&mut` of an object of the runtime's would be
            // the object.
            OptionResultFunction::ResultAsMut => self.result_as_mut(receiver, &held.ty, span)?,
            OptionResultFunction::OptionIterMut => {
                let Some(item) = payload(&held.ty) else {
                    self.module
                        .error(span, "rydshift: `Option::iter_mut` without an option");
                    return None;
                };
                let optional = if mutable_reference_is_object(item) {
                    receiver.member("value")
                } else {
                    receiver.member("asMut").call(Vec::new())
                };
                SwiftExpression::TypeName(crate::runtime::Runtime::Elements.ty(Vec::new()))
                    .call_labelled("optional", optional)
            }
            OptionResultFunction::ResultIterMut => {
                let mutable = self.result_as_mut(receiver, &held.ty, span)?;
                let optional = mutable.member("ok").call(Vec::new());
                SwiftExpression::TypeName(crate::runtime::Runtime::Elements.ty(Vec::new()))
                    .call_labelled("optional", optional)
            }
        };
        // A closure the method never calls is dropped as it returns.
        if owned.is_empty() {
            return Some(made);
        }
        self.dropping_after_made(made, owned, output, span)
    }

    /// `Result::as_mut`, selecting the runtime representation of each mutable borrow.
    fn result_as_mut(
        &self,
        result: SwiftExpression,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Type::Std(StdType::Result, parts) = ty.peel_references() else {
            self.module
                .error(span, "rydshift: `Result::as_mut` without a result");
            return None;
        };
        let (Some(ok), Some(error)) = (parts.first(), parts.get(1)) else {
            self.module
                .error(span, "rydshift: a result without both of its parts");
            return None;
        };
        let method = match (
            mutable_reference_is_object(ok),
            mutable_reference_is_object(error),
        ) {
            (false, false) => "asMut",
            (true, false) => "asMutOkObject",
            (false, true) => "asMutErrObject",
            (true, true) => "asMutObjects",
        };
        Some(result.member(method).call(Vec::new()))
    }
}
