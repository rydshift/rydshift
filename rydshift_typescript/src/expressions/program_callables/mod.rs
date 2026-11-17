//! A value of a type of the program's that implements the function traits, handed to generic code
//! that takes it as a function: the function that calls the impl's method the bound names, handed
//! the value and the tuple of what it takes, as Rust's call of it does. One moved inside an option,
//! a tuple, an array, a vector or a box is made that function in place of itself, as the caller no
//! longer holds what it moved.

use oxc_ast::ast::Expression as JsExpression;
use oxc_span::SPAN;
use rydshift_ir::call::{Call, ProofSource, TraitId};
use rydshift_ir::generics::Generics;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

pub(crate) mod fields;
mod lent;
mod records;
mod shared;

use fields::Direction;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::names::Positional;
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
        // The impl's method, which a call of the value is.
        let ProofSource::Local(implementation) = proof.source else {
            return value;
        };
        let Some(function) = self
            .index
            .implementation_of(implementation)
            .and_then(|implementation| {
                implementation.functions.iter().find(|function| {
                    self.krate
                        .symbols
                        .get(function.symbol)
                        .is_some_and(|symbol| symbol.name == method)
                })
            })
        else {
            return value;
        };
        let taken = match proof.trait_ref.arguments.first() {
            Some(Type::Tuple(parts)) => parts.as_slice(),
            Some(_) | None => &[],
        };
        let held_value = self.spill("held", value, ty);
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
        let made = self.temp("callable");
        // A call by `FnOnce` takes the value, which the function holds no more after it.
        let receiver = if method == "call_once" {
            self.js.call(
                self.runtime_member(RuntimeValue::Closure, ClosureMethod::Taken.as_str()),
                [self.js.ident(&made), self.js.ident(&held_value)],
            )
        } else {
            self.js.ident(&held_value)
        };
        let called = self
            .js
            .call(self.symbol(function.symbol, span), [receiver, handed]);
        // What generic code gives back of it is the value again, and what it drops of it the
        // value, by the value's own glue.
        let mut made_of = vec![
            self.js.arrow_expr(params, called),
            self.js.ident(&held_value),
        ];
        made_of.extend(self.drop_function(held).map(|glue| {
            self.js.arrow_expr(
                Vec::new(),
                self.js.call(glue, [self.js.ident(&held_value)]),
            )
        }));
        let callable = self.js.call(
            self.runtime_member(RuntimeValue::Closure, ClosureMethod::Callable.as_str()),
            made_of,
        );
        self.push(self.js.let_decl(&made, None, Some(callable), true));
        self.js.ident(&made)
    }

    /// Whether `call` hands generic code a value of the program's that implements a function
    /// trait, which it is handed as the function made of it.
    pub(crate) fn converts_program_callables(call: &Call) -> bool {
        call.proofs.iter().any(|proof| {
            matches!(
                proof.trait_ref.trait_id,
                TraitId::Std(StdTrait::Fn | StdTrait::FnMut | StdTrait::FnOnce)
            ) && matches!(proof.trait_ref.self_ty.peel_references(), Type::Adt(..))
        })
    }

    /// `callee`, a function of `count` parameters called with what holds values of the program's
    /// made functions: TypeScript has no type for a value handed as a function and given back as
    /// itself, so the call is of a function of what it is handed, given back as `output`.
    pub(crate) fn erased_call(
        &self,
        callee: JsExpression<'a>,
        values: Vec<JsExpression<'a>>,
        output: &Type,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let params = (0..values.len())
            .map(|index| JsParam {
                name: format!("handed{index}"),
                ty: Some(js.ty_unknown()),
                optional: false,
            })
            .collect();
        let erased = JsExpression::new_ts_as_expression(
            SPAN,
            JsExpression::new_ts_as_expression(SPAN, callee, js.ty_unknown(), js),
            js.ty_function(params, js.ty_unknown()),
            js,
        );
        let called = js.call(erased, values);
        JsExpression::new_ts_as_expression(
            SPAN,
            JsExpression::new_ts_as_expression(SPAN, called, js.ty_unknown(), js),
            self.compile_type(output),
            js,
        )
    }

    /// `glue`, of the argument `argument` handed for `parameter`: where generic code takes the
    /// parameter as a function and the argument is a value of the program's that implements a
    /// function trait, the glue of the value each function made of one holds.
    pub(crate) fn callable_glue(
        &self,
        parameter: &rydshift_ir::generics::GenericParamId,
        argument: &Type,
        glue: JsExpression<'a>,
        call: &Call,
        generics: (Option<&Generics>, &Generics),
    ) -> JsExpression<'a> {
        let declared = Type::Parameter(parameter.clone());
        if !self.holds_program_callable(&declared, argument, call, generics) {
            return glue;
        }
        self.js.call(
            self.runtime_member(RuntimeValue::Closure, ClosureMethod::HeldGlue.as_str()),
            [glue],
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
            self.direction_mapping(held, made, call, generics, Direction::GivenBack, span)
        };
        if let Some((held, made)) = transparent(declared, actual) {
            return self.program_values_in(value, held, made, call, generics, span);
        }
        if let Some((held, made)) = held_by(declared, actual, StdType::Option) {
            return self.js.call(
                self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
                [value, mapping(held, made)],
            );
        }
        // A borrow of what holds one is a borrow of what the caller lent, which is turned back
        // as the call ends.
        if let (Type::Reference { .. }, Type::Reference { .. }) = (declared, actual) {
            return value;
        }
        // A struct or an enum has each field that holds one turned back in place.
        if let (Type::Adt(..), Type::Adt(..)) = (declared, actual) {
            let given = self.spill("given", value, actual);
            let converted = self.adt_fields_converted(
                &given,
                declared,
                actual,
                call,
                generics,
                Direction::GivenBack,
                span,
            );
            for statement in converted {
                self.push(statement);
            }
            return JsExpression::new_ts_as_expression(
                SPAN,
                self.js.ident(&given),
                self.compile_type(actual),
                &self.js,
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
            return JsExpression::new_ts_as_expression(
                SPAN,
                self.js.array(parts),
                self.compile_type(actual),
                &self.js,
            );
        }
        if let Some(container) = shared::in_place(declared, actual) {
            return self.in_place_callables(value, container, actual, call, generics, Direction::GivenBack, span);
        }
        if let Some(parts) = shared::result_parts(declared, actual) {
            return self.result_callables(value, parts, call, generics, Direction::GivenBack, span);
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
        // A borrow of one is the function that calls it through the borrow, and a borrow of what
        // holds one lends it turned in place for the call.
        if let (
            Type::Reference { pointee, .. },
            Type::Reference {
                pointee: made,
                mutable,
            },
        ) = (declared, actual)
        {
            if self.callable_parameter_type(pointee, parent, own).is_some() {
                return self.program_callable(value, actual, call, span);
            }
            return self.lent_callables(value, pointee, made, *mutable, call, generics, span);
        }
        // A struct or an enum moved to it has each field that holds one turned in place.
        if let (Type::Adt(..), Type::Adt(..)) = (declared, actual) {
            let moved = self.spill("moved", value, actual);
            let converted = self.adt_fields_converted(
                &moved,
                declared,
                actual,
                call,
                generics,
                Direction::Handed,
                span,
            );
            for statement in converted {
                self.push(statement);
            }
            return self.js.ident(&moved);
        }
        if let Some((held, made)) = transparent(declared, actual) {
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
        if let Some(container) = shared::in_place(declared, actual) {
            return self.in_place_callables(value, container, actual, call, generics, Direction::Handed, span);
        }
        if let Some(parts) = shared::result_parts(declared, actual) {
            return self.result_callables(value, parts, call, generics, Direction::Handed, span);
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
        self.direction_mapping(held, made, call, generics, Direction::Handed, span)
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
        self.holds_program_callable_within(declared, actual, call, generics, &mut Vec::new())
    }

    /// The same, inside the structs and enums `within`, which a recursive one reaches again.
    pub(super) fn holds_program_callable_within(
        &self,
        declared: &Type,
        actual: &Type,
        call: &Call,
        generics: (Option<&Generics>, &Generics),
        within: &mut Vec<Type>,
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
        // A marker of a type holds no value of it.
        if let Type::Std(StdType::PhantomData, _) = declared {
            return false;
        }
        if let (Type::Std(_, held), Type::Std(_, made)) | (Type::Tuple(held), Type::Tuple(made)) =
            (declared, actual)
        {
            return held.iter().zip(made).any(|(held, made)| {
                self.holds_program_callable_within(held, made, call, generics, within)
            });
        }
        if let (Type::Array { element: held, .. }, Type::Array { element: made, .. })
        | (Type::Slice(held), Type::Slice(made))
        | (Type::Reference { pointee: held, .. }, Type::Reference { pointee: made, .. }) =
            (declared, actual)
        {
            return self.holds_program_callable_within(held, made, call, generics, within);
        }
        self.adt_holds_program_callable(declared, actual, call, generics, within)
    }
}

/// What `declared` and `actual` hold, where both are `holder`s of one type argument.
pub(super) fn held_by<'ty>(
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

/// What `declared` and `actual` hold, where both are a box or another wrapper the runtime holds
/// as the value it wraps.
pub(super) fn transparent<'ty>(declared: &'ty Type, actual: &'ty Type) -> Option<(&'ty Type, &'ty Type)> {
    [
        StdType::Box,
        StdType::ManuallyDrop,
        StdType::MaybeUninit,
        StdType::UnsafeCell,
        StdType::Pin,
        StdType::Wrapping,
        StdType::Saturating,
    ]
    .into_iter()
    .find_map(|holder| held_by(declared, actual, holder))
}
