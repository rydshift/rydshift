//! A value of a type of the program's that implements the function traits, handed to generic code
//! that takes it as a function: the function that calls the impl's method the bound names, handed
//! the value and the tuple of what it takes, as Rust's call of it does. One moved inside an option,
//! a tuple, an array, a vector or a box is made that function in place of itself, as the caller no
//! longer holds what it moved.

use oxc_ast::ast::Expression as JsExpression;
use oxc_span::SPAN;
use rydshift_ir::call::{Call, Proof, ProofSource, TraitId};
use rydshift_ir::generics::Generics;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::{SpanId, StdPanicSite};
use rydshift_ir::types::Type;

pub(in crate::expressions) mod borrows;
pub(crate) mod fields;
mod given_back;
mod holds;
mod lent;
mod records;
pub(crate) mod references;
mod shapes;
mod shared;
mod walked;

use fields::Direction;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::names::Positional;
use super::super::runtime::RuntimeValue;
use super::super::runtime::dynamic::ClosureMethod;
use super::super::runtime::option_result::OptionResultMethod;
use crate::calls::records::members::runtime_dictionary;
use crate::index_number;

/// A call of generic code, and the generics that declare what it takes.
#[derive(Clone, Copy)]
pub(crate) struct Called<'c> {
    pub(crate) call: &'c Call,
    pub(crate) generics: (Option<&'c Generics>, &'c Generics),
}

/// What a conversion turns in the values it walks.
#[derive(Clone, Copy)]
pub(crate) enum Turning<'c> {
    /// Values of the program's that implement a function trait, into the functions a call of
    /// generic code takes, or back.
    Callables(Called<'c>),
    /// Mutable references generic code made, into what code that names their type holds.
    References(Origin),
}

/// Which mutable references generic code may have made.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Origin {
    /// Those whose declared type names a type parameter or an associated type.
    Declared,
    /// Any, where what gives the value does not say who made it.
    Unknown,
}

impl Turning<'_> {
    /// What is turned inside a field of a struct or an enum, whose declared type says which
    /// references any code may have put there.
    const fn inside(self) -> Self {
        match self {
            Self::Callables(_) => self,
            Self::References(_) => Self::References(Origin::Declared),
        }
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The proof among `proofs` that `ty`, a type of the program's, implements a function trait,
    /// and the method of the trait a call of the value is.
    pub(super) fn function_proof<'p>(
        ty: &Type,
        proofs: impl IntoIterator<Item = &'p Proof>,
    ) -> Option<(&'p Proof, &'static str)> {
        let held = ty.peel_references();
        if !matches!(held, Type::Adt(..)) {
            return None;
        }
        proofs.into_iter().find_map(|proof| {
            let method = match proof.trait_ref.trait_id {
                TraitId::Std(StdTrait::Fn) => "call",
                TraitId::Std(StdTrait::FnMut) => "call_mut",
                TraitId::Std(StdTrait::FnOnce) => "call_once",
                TraitId::Std(_) | TraitId::User(_) => return None,
            };
            (proof.trait_ref.self_ty.peel_references() == held).then_some((proof, method))
        })
    }

    /// `value`, of `ty`, as the function generic code takes where `ty` is a `&mut` of a function,
    /// or a type of the program's that implements a function trait `proofs` select; `value` itself
    /// otherwise.
    pub(crate) fn program_callable<'p>(
        &self,
        value: JsExpression<'a>,
        ty: &Type,
        proofs: impl IntoIterator<Item = &'p Proof>,
        span: SpanId,
    ) -> JsExpression<'a> {
        if self.callable_borrow(ty) {
            return self.js.call(
                self.runtime_member(RuntimeValue::Closure, ClosureMethod::Borrowed.as_str()),
                [value],
            );
        }
        let held = ty.peel_references();
        let proofs: Vec<&Proof> = proofs.into_iter().collect();
        if let Type::Std(StdType::AssertUnwindSafe, inner) = ty
            && let Some(inner) = inner.first()
        {
            return self.unwind_safe_callable(value, ty, inner, &proofs, span);
        }
        let Some((proof, method)) = Self::function_proof(ty, proofs.iter().copied()) else {
            return value;
        };
        // The impl's method, which a call of the value is.
        let ProofSource::Local(implementation) = proof.source else {
            return value;
        };
        let Some(function) =
            self.index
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
        let taken = match proof.trait_ref.types().next() {
            Some(Type::Tuple(parts)) => parts.as_slice(),
            Some(_) | None => &[],
        };
        let held_value = self.spill("held", value, ty);
        let params: Vec<JsParam<'a>> = taken
            .iter()
            .enumerate()
            .map(|(index, part)| JsParam {
                name: Positional::Argument.name(index),
                ty: Some(match part {
                    Type::Reference { pointee, .. } if self.addressed_reference(part) => self
                        .js
                        .ty_union(vec![self.compile_type(pointee), self.compile_type(part)]),
                    _ => self.compile_type(part),
                }),
                optional: false,
            })
            .collect();
        // What it is called with is Rust's tuple of it, and the unit where it takes nothing.
        let handed = if taken.is_empty() {
            self.js.undefined()
        } else {
            self.js.array(taken.iter().enumerate().map(|(index, part)| {
                let argument = self.js.ident(&Positional::Argument.name(index));
                if self.addressed_reference(part) {
                    self.js
                        .call(self.runtime_member(RuntimeValue::Ptr, "kept"), [argument])
                } else {
                    argument
                }
            }))
        };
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
        // A generic impl's method is handed the record of each of its bounds, which the proof
        // that selected it proves, and the layouts its impl's record hands it.
        let record_layouts = self.bind_layouts(implementation);
        let mut values = vec![receiver, handed];
        for record in proof
            .nested
            .iter()
            .filter(|nested| runtime_dictionary(nested.trait_ref.trait_id))
            .filter_map(|nested| self.trait_record(nested, span))
        {
            // Read here, outside the function that binds the impl's layouts.
            values.push(if record_layouts.is_empty() {
                record
            } else {
                let name = self.temp("record");
                self.push(self.js.let_decl(&name, None, Some(record), true));
                self.js.ident(&name)
            });
        }
        values.extend(self.member_layouts(implementation, function.symbol, span));
        let called = self.js.call(self.symbol(function.symbol, span), values);
        // What generic code gives back of it is the value again, and what it drops of it the
        // value, by the value's own glue.
        let mut made_of = vec![
            self.js.arrow_expr(params, called),
            self.js.ident(&held_value),
        ];
        made_of.extend(self.drop_function(held).map(|glue| {
            self.js
                .arrow_expr(Vec::new(), self.js.call(glue, [self.js.ident(&held_value)]))
        }));
        let mut callable = self.js.call(
            self.runtime_member(RuntimeValue::Closure, ClosureMethod::Callable.as_str()),
            made_of,
        );
        // Bound by the names its member site reads, as the impl's record binds them.
        if !record_layouts.is_empty() {
            let handed = self.site_layouts(proof.layouts, span);
            if handed.len() != record_layouts.len() {
                self.error(span, "rydshift: a function trait's proof hands no layouts");
            }
            callable = self
                .js
                .call(self.js.arrow_expr(record_layouts, callable), handed);
        }
        self.push(self.js.let_decl(&made, None, Some(callable), true));
        self.js.ident(&made)
    }

    /// `value`, an `AssertUnwindSafe` of `ty` that holds `inner`, as the function generic code
    /// takes: its `FnOnce` calls what it holds, from a line of its own, as Rust's impl does.
    fn unwind_safe_callable(
        &self,
        value: JsExpression<'a>,
        ty: &Type,
        inner: &Type,
        proofs: &[&Proof],
        span: SpanId,
    ) -> JsExpression<'a> {
        let held_value = self.spill("held", value, ty);
        let called = self.program_callable(
            self.js.member(self.js.ident(&held_value), "0"),
            inner,
            proofs.iter().flat_map(|proof| &proof.nested),
            span,
        );
        let call = self.js.call(
            called,
            [
                self.std_location(StdPanicSite::Library(LibrarySite::AssertUnwindSafeCallOnce)),
                self.std_location(StdPanicSite::Library(LibrarySite::FnOnceCallOnce)),
            ],
        );
        let mut made_of = vec![
            self.js.arrow_expr(Vec::new(), call),
            self.js.ident(&held_value),
        ];
        made_of.extend(self.drop_function(ty).map(|glue| {
            self.js
                .arrow_expr(Vec::new(), self.js.call(glue, [self.js.ident(&held_value)]))
        }));
        self.js.call(
            self.runtime_member(RuntimeValue::Closure, ClosureMethod::Callable.as_str()),
            made_of,
        )
    }

    /// Whether `call` hands generic code a value of the program's that implements a function
    /// trait, or an `AssertUnwindSafe` of a callable, which it is handed as the function made of it.
    pub(crate) fn converts_program_callables(call: &Call) -> bool {
        call.callable_proofs().any(|proof| {
            matches!(
                proof.trait_ref.trait_id,
                TraitId::Std(StdTrait::Fn | StdTrait::FnMut | StdTrait::FnOnce)
            ) && matches!(
                proof.trait_ref.self_ty.peel_references(),
                Type::Adt(..) | Type::Std(StdType::AssertUnwindSafe, _)
            )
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
        called: Called<'_>,
    ) -> JsExpression<'a> {
        let declared = Type::Parameter(parameter.clone());
        if !self.holds_turned(&declared, argument, Turning::Callables(called)) {
            return glue;
        }
        self.js.call(
            self.runtime_member(RuntimeValue::Closure, ClosureMethod::HeldGlue.as_str()),
            [glue],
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
        turning: Turning<'_>,
        span: SpanId,
    ) -> JsExpression<'a> {
        // A reference is handed to generic code as the caller holds it.
        let Turning::Callables(Called {
            call,
            generics: (parent, own),
        }) = turning
        else {
            return value;
        };
        if !self.holds_turned(declared, actual, turning) {
            return value;
        }
        if self
            .callable_parameter_type(declared, parent, own)
            .is_some()
        {
            return self.program_callable(value, actual, call.callable_proofs(), span);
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
                if *mutable {
                    return self.lent_program_callable(value, actual, made, call, span);
                }
                return self.program_callable(value, actual, call.callable_proofs(), span);
            }
            return self.lent_callables(value, pointee, made, *mutable, turning, span);
        }
        // A struct or an enum moved to it has each field that holds one turned in place.
        if let (Type::Adt(..), Type::Adt(..)) = (declared, actual) {
            let moved = self.spill("moved", value, actual);
            let converted = self.adt_fields_converted(
                &moved,
                (declared, actual),
                turning,
                Direction::Handed,
                span,
            );
            for statement in converted {
                self.push(statement);
            }
            return self.js.ident(&moved);
        }
        if let Some((held, made)) = transparent(declared, actual) {
            return self.program_callables_in(value, held, made, turning, span);
        }
        if let Some((held, made)) = held_by(declared, actual, StdType::Option) {
            let mapping = self.callables_mapping(held, made, turning, span);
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
            let mapping = self.callables_mapping(held, made, turning, span);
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
                    self.program_callables_in(part, held, made, turning, span)
                })
                .collect();
            return self.js.array(parts);
        }
        if let Some(container) = shared::in_place(declared, actual) {
            return self.in_place_callables(
                value,
                container,
                actual,
                turning,
                Direction::Handed,
                span,
            );
        }
        if let Some(items) = shared::iterated_items(declared, actual) {
            return self.iterated_callables(value, items, actual, turning, Direction::Handed, span);
        }
        if let Some(parts) = shared::result_parts(declared, actual) {
            return self.result_callables(value, parts, turning, Direction::Handed, span);
        }
        if let Some(parts) = shared::variant_parts(declared, actual) {
            return self.variant_callables(value, parts, actual, turning, Direction::Handed, span);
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
        turning: Turning<'_>,
        span: SpanId,
    ) -> JsExpression<'a> {
        self.direction_mapping(held, made, turning, Direction::Handed, span)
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
pub(super) fn transparent<'ty>(
    declared: &'ty Type,
    actual: &'ty Type,
) -> Option<(&'ty Type, &'ty Type)> {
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
