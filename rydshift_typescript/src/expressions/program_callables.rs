//! A value of a type of the program's that implements the function traits, handed to generic code
//! that takes it as a function: the function that calls the impl's method the bound names, handed
//! the value and the tuple of what it takes, as Rust's call of it does. One moved inside an option,
//! a tuple, an array, a vector or a box is made that function in place of itself, as the caller no
//! longer holds what it moved.

use oxc_ast::ast::Expression as JsExpression;
use oxc_span::SPAN;
use rydshift_ir::call::{Call, TraitId};
use rydshift_ir::generics::Generics;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::names::{Positional, value_case};
use super::super::runtime::RuntimeValue;
use super::super::runtime::dynamic::ClosureMethod;
use super::super::runtime::option_result::OptionResultMethod;
use crate::index_number;

impl<'a> TsCodegen<'_, 'a> {
    /// `value`, of `ty`, as the function generic code takes where `ty` is a type of the program's
    /// that implements a function trait the call's proofs select; `value` itself otherwise.
    pub(super) fn program_callable(
        &self,
        value: JsExpression<'a>,
        ty: &Type,
        call: &Call,
        span: SpanId,
    ) -> JsExpression<'a> {
        let held = ty.peel_references();
        if !matches!(held, Type::Adt(..)) {
            return value;
        }
        let Some((proof, method)) = call.proofs.iter().find_map(|proof| {
            let method = match proof.trait_ref.trait_id {
                TraitId::Std(StdTrait::Fn) => "call",
                TraitId::Std(StdTrait::FnMut) => "call_mut",
                TraitId::Std(StdTrait::FnOnce) => "call_once",
                TraitId::Std(_) | TraitId::User(_) => return None,
            };
            (proof.trait_ref.self_ty.peel_references() == held).then_some((proof, method))
        }) else {
            return value;
        };
        let Some(record) = self.trait_record(proof, span) else {
            return value;
        };
        let taken = match proof.trait_ref.arguments.first() {
            Some(Type::Tuple(parts)) => parts.as_slice(),
            Some(_) | None => &[],
        };
        let held_value = self.spill("callable", value, ty);
        let params: Vec<JsParam<'a>> = taken
            .iter()
            .enumerate()
            .map(|(index, part)| JsParam {
                name: Positional::Argument.name(index),
                ty: Some(self.compile_type(part)),
                optional: false,
            })
            .collect();
        let handed = self
            .js
            .array((0..taken.len()).map(|index| self.js.ident(&Positional::Argument.name(index))));
        let called = self.js.call(
            self.js.member(record, &value_case(method)),
            [self.js.ident(&held_value), handed],
        );
        // What generic code gives back of it is the value again.
        self.js.call(
            self.runtime_member(RuntimeValue::Closure, ClosureMethod::Callable.as_str()),
            [
                self.js.arrow_expr(params, called),
                self.js.ident(&held_value),
            ],
        )
    }

    /// `value`, which a call gives back as the callee declares `declared`, of the caller's type
    /// `actual`: each function generic code was handed for a value of the program's that
    /// implements a function trait, that value again.
    pub(super) fn program_values_in(
        &self,
        value: JsExpression<'a>,
        declared: &Type,
        actual: &Type,
        call: &Call,
        generics: (Option<&Generics>, &Generics),
        span: SpanId,
    ) -> JsExpression<'a> {
        let (parent, own) = generics;
        if !self.holds_program_callable(declared, actual, call, generics) {
            return value;
        }
        let direct = self
            .callable_parameter_type(declared, parent, own)
            .is_some()
            || matches!(declared, Type::Reference { pointee, .. }
                if self.callable_parameter_type(pointee, parent, own).is_some());
        if direct {
            let held = self.js.call(
                self.runtime_member(RuntimeValue::Closure, ClosureMethod::HeldBy.as_str()),
                [value],
            );
            return JsExpression::new_ts_as_expression(
                SPAN,
                held,
                self.compile_type(actual),
                &self.js,
            );
        }
        let mapping = |held: &Type, made: &Type| {
            let name = self.temp("given");
            let inner =
                self.program_values_in(self.js.ident(&name), held, made, call, generics, span);
            self.js.arrow_expr(
                vec![JsParam {
                    name,
                    ty: None,
                    optional: false,
                }],
                inner,
            )
        };
        if let Some((held, made)) = held_by(declared, actual, StdType::Box) {
            return self.program_values_in(value, held, made, call, generics, span);
        }
        if let Some((held, made)) = held_by(declared, actual, StdType::Option) {
            return self.js.call(
                self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
                [value, mapping(held, made)],
            );
        }
        if let Some((held, made)) = held_by(declared, actual, StdType::Vec).or_else(|| {
            if let (Type::Array { element: held, .. }, Type::Array { element: made, .. }) =
                (declared, actual)
            {
                Some((held.as_ref(), made.as_ref()))
            } else {
                None
            }
        }) {
            return self.js.call(
                self.runtime_member(RuntimeValue::Closure, ClosureMethod::CallablesOf.as_str()),
                [value, mapping(held, made)],
            );
        }
        if let (Type::Tuple(held), Type::Tuple(made)) = (declared, actual)
            && held.len() == made.len()
        {
            let tuple = self.spill("given", value, actual);
            let parts: Vec<_> = held
                .iter()
                .zip(made)
                .enumerate()
                .map(|(position, (held, made))| {
                    let part = self.js.index(
                        self.js.ident(&tuple),
                        self.js.number(index_number(position)),
                    );
                    self.program_values_in(part, held, made, call, generics, span)
                })
                .collect();
            return self.js.array(parts);
        }
        self.rejected(
            span,
            "rydshift: a value of the program's that implements a function trait, given back by generic code that takes it as a function inside what no conversion of it is written of",
        )
    }

    /// `value`, moved to a parameter the callee declares as `declared`, of the caller's type
    /// `actual`: each value of a type of the program's that implements a function trait, where the
    /// callee takes one of its type parameters as a function, made that function.
    pub(super) fn program_callables_in(
        &self,
        value: JsExpression<'a>,
        declared: &Type,
        actual: &Type,
        call: &Call,
        generics: (Option<&Generics>, &Generics),
        span: SpanId,
    ) -> JsExpression<'a> {
        let (parent, own) = generics;
        if !self.holds_program_callable(declared, actual, call, generics) {
            return value;
        }
        if self
            .callable_parameter_type(declared, parent, own)
            .is_some()
        {
            return self.program_callable(value, actual, call, span);
        }
        // A borrow of one is the function that calls it through the borrow.
        if let (Type::Reference { pointee, .. }, Type::Reference { .. }) = (declared, actual)
            && self.callable_parameter_type(pointee, parent, own).is_some()
        {
            return self.program_callable(value, actual, call, span);
        }
        if let Some((held, made)) = held_by(declared, actual, StdType::Box) {
            return self.program_callables_in(value, held, made, call, generics, span);
        }
        if let Some((held, made)) = held_by(declared, actual, StdType::Option) {
            let mapping = self.callables_mapping(held, made, call, generics, span);
            return self.js.call(
                self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
                [value, mapping],
            );
        }
        if let Some((held, made)) = held_by(declared, actual, StdType::Vec).or_else(|| {
            if let (Type::Array { element: held, .. }, Type::Array { element: made, .. }) =
                (declared, actual)
            {
                Some((held.as_ref(), made.as_ref()))
            } else {
                None
            }
        }) {
            let mapping = self.callables_mapping(held, made, call, generics, span);
            return self.js.call(
                self.runtime_member(RuntimeValue::Closure, ClosureMethod::CallablesOf.as_str()),
                [value, mapping],
            );
        }
        if let (Type::Tuple(held), Type::Tuple(made)) = (declared, actual)
            && held.len() == made.len()
        {
            let tuple = self.spill("tuple", value, actual);
            let parts: Vec<_> = held
                .iter()
                .zip(made)
                .enumerate()
                .map(|(position, (held, made))| {
                    let part = self.js.index(
                        self.js.ident(&tuple),
                        self.js.number(index_number(position)),
                    );
                    self.program_callables_in(part, held, made, call, generics, span)
                })
                .collect();
            return self.js.array(parts);
        }
        self.rejected(
            span,
            "rydshift: a value of the program's that implements a function trait, handed to generic code that takes it as a function inside what no conversion of it is written of",
        )
    }

    /// The function that makes each value `made`, which the callee declares `held`, the function
    /// it takes.
    fn callables_mapping(
        &self,
        held: &Type,
        made: &Type,
        call: &Call,
        generics: (Option<&Generics>, &Generics),
        span: SpanId,
    ) -> JsExpression<'a> {
        let name = self.temp("held");
        let inner =
            self.program_callables_in(self.js.ident(&name), held, made, call, generics, span);
        self.js.arrow_expr(
            vec![JsParam {
                name,
                ty: Some(self.compile_type(made)),
                optional: false,
            }],
            inner,
        )
    }

    /// Whether the caller's `actual` holds, where the callee declares `declared` to hold a type
    /// parameter it takes as a function, a value of the program's that implements a function
    /// trait the call's proofs select.
    pub(super) fn holds_program_callable(
        &self,
        declared: &Type,
        actual: &Type,
        call: &Call,
        generics: (Option<&Generics>, &Generics),
    ) -> bool {
        let (parent, own) = generics;
        if self
            .callable_parameter_type(declared, parent, own)
            .is_some()
        {
            let held = actual.peel_references();
            return matches!(held, Type::Adt(..))
                && call.proofs.iter().any(|proof| {
                    matches!(
                        proof.trait_ref.trait_id,
                        TraitId::Std(StdTrait::Fn | StdTrait::FnMut | StdTrait::FnOnce)
                    ) && proof.trait_ref.self_ty.peel_references() == held
                });
        }
        if let (Type::Std(_, held), Type::Std(_, made)) | (Type::Tuple(held), Type::Tuple(made)) =
            (declared, actual)
        {
            return held
                .iter()
                .zip(made)
                .any(|(held, made)| self.holds_program_callable(held, made, call, generics));
        }
        if let (Type::Array { element: held, .. }, Type::Array { element: made, .. })
        | (Type::Slice(held), Type::Slice(made))
        | (Type::Reference { pointee: held, .. }, Type::Reference { pointee: made, .. }) =
            (declared, actual)
        {
            return self.holds_program_callable(held, made, call, generics);
        }
        false
    }
}

/// What `declared` and `actual` hold, where both are `holder`s of one type argument.
fn held_by<'ty>(
    declared: &'ty Type,
    actual: &'ty Type,
    holder: StdType,
) -> Option<(&'ty Type, &'ty Type)> {
    if let (Type::Std(declared_holder, held), Type::Std(actual_holder, made)) = (declared, actual)
        && *declared_holder == holder
        && *actual_holder == holder
    {
        return Some((held.first()?, made.first()?));
    }
    None
}
