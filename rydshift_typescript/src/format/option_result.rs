//! Option and Result calls dispatched from the standard-call entry point.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Proof;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::option_result::OptionResultFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::calls::option_result::option_result_method;
use super::super::calls::string_objects::STRING_TEXT;
use super::super::js::Param as JsParam;
use super::super::place::may_be_nullish;
use super::super::runtime::option_result::OptionResultMethod;
use super::super::runtime::ordering::TraitMethod;
use super::super::runtime::{RuntimeType, RuntimeValue};
use super::super::types::boxed_mutable_reference;

/// `bool::then` in the runtime's `Option` namespace.
const BOOL_THEN: &str = "boolThen";
impl<'a> TsCodegen<'_, 'a> {
    /// A call of an option's or a result's method. One that panics, `unwrap` and `expect` and
    /// their `_err` kin, is handed the location of its call after it; their unchecked forms panic
    /// nowhere and take none.
    pub(super) fn option_result_std_call(
        &self,
        function: OptionResultFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        output: &Type,
        span: SpanId,
        values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        if self.unchecked() {
            self.caller_consumed.set(true);
        }
        self.option_result_call(function, impls, arguments, output, span, values)
    }

    fn option_result_call(
        &self,
        function: OptionResultFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        output: &Type,
        span: SpanId,
        mut values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let js = &self.js;
        // What the receiver holds: an option's payload, or a result's value and error.
        let held: &[Type] = match arguments
            .first()
            .map(|receiver| receiver.ty.peel_references())
        {
            Some(Type::Std(StdType::Option | StdType::Result, held)) => held,
            Some(_) | None => &[],
        };
        // Whether a mutable reference to a part is a reference object.
        let through_reference = |part: Option<&Type>| {
            js.bool(part.is_some_and(|held| boxed_mutable_reference(held, self.index)))
        };
        match function {
            function @ (OptionResultFunction::OptionInsert
            | OptionResultFunction::OptionGetOrInsert
            | OptionResultFunction::OptionIterMut
            | OptionResultFunction::OptionTakeIf
            | OptionResultFunction::ResultIterMut) => {
                let namespace = if function == OptionResultFunction::ResultIterMut {
                    RuntimeValue::Result
                } else {
                    RuntimeValue::Option
                };
                let mut operands: Vec<JsExpression<'a>> = values.collect();
                operands.push(through_reference(held.first()));
                // The payload an insert replaces is dropped by the runtime.
                if matches!(
                    function,
                    OptionResultFunction::OptionInsert | OptionResultFunction::OptionGetOrInsert
                ) {
                    operands.extend(held.first().and_then(|payload| self.drop_function(payload)));
                }
                js.call(
                    self.runtime_member(namespace, option_result_method(function).as_str()),
                    operands,
                )
            }
            OptionResultFunction::OptionGetOrInsertDefault => {
                let Some(record) = impls
                    .first()
                    .and_then(|proof| self.trait_record(proof, span))
                else {
                    return self
                        .rejected(span, "rydshift: get_or_insert_default without its Default");
                };
                let mut operands: Vec<JsExpression<'a>> = values.collect();
                operands.push(record);
                operands.push(through_reference(held.first()));
                js.call(
                    self.runtime_member(
                        RuntimeValue::Option,
                        OptionResultMethod::GetOrInsertDefault.as_str(),
                    ),
                    operands,
                )
            }
            OptionResultFunction::OptionUnzip => {
                let Some(Type::Tuple(pair)) = held.first() else {
                    return self.rejected(span, "rydshift: Option::unzip takes a pair");
                };
                let mut operands: Vec<JsExpression<'a>> = values.collect();
                operands.extend(
                    pair.iter()
                        .take(2)
                        .map(|part| js.bool(may_be_nullish(part))),
                );
                js.call(
                    self.runtime_member(RuntimeValue::Option, OptionResultMethod::Unzip.as_str()),
                    operands,
                )
            }
            function @ (OptionResultFunction::ResultExpect
            | OptionResultFunction::ResultExpectErr)
                if self.unchecked() =>
            {
                let method = if function == OptionResultFunction::ResultExpect {
                    OptionResultMethod::ExpectUnchecked
                } else {
                    OptionResultMethod::ExpectErrUnchecked
                };
                js.call(
                    self.runtime_member(RuntimeValue::Result, method.as_str()),
                    values,
                )
            }
            function @ (OptionResultFunction::ResultExpect
            | OptionResultFunction::ResultExpectErr) => {
                let Some(record) = impls
                    .first()
                    .and_then(|bound| self.fmt_record_for_bound(bound, span))
                else {
                    return self.rejected(span, "rydshift: Result::expect without its Debug impl");
                };
                let mut operands: Vec<JsExpression<'a>> = values.collect();
                operands.push(record);
                js.call(
                    self.runtime_member(
                        RuntimeValue::Result,
                        option_result_method(function).as_str(),
                    ),
                    operands,
                )
            }
            OptionResultFunction::ResultCloned => {
                let mut operands: Vec<JsExpression<'a>> = values.collect();
                operands.extend(
                    impls
                        .first()
                        .and_then(|bound| self.trait_record(bound, span)),
                );
                js.call(
                    self.runtime_member(RuntimeValue::Result, OptionResultMethod::Cloned.as_str()),
                    operands,
                )
            }
            OptionResultFunction::BoolThenSome => {
                let (Some(condition), Some(value)) = (values.next(), values.next()) else {
                    return self.rejected(span, "rydshift: bool::then_some without two operands");
                };
                js.conditional(
                    condition,
                    js.call(self.runtime(RuntimeValue::Some), [value]),
                    js.null(),
                )
            }
            // The runtime's, which drops a closure it does not call.
            OptionResultFunction::BoolThen => {
                let (Some(condition), Some(operation)) = (values.next(), values.next()) else {
                    return self.rejected(span, "rydshift: bool::then without two operands");
                };
                js.call(
                    self.runtime_member(RuntimeValue::Option, BOOL_THEN),
                    [condition, operation],
                )
            }
            OptionResultFunction::OptionUnwrap => self.js.call(
                self.runtime_member(
                    RuntimeValue::Option,
                    if self.unchecked() {
                        OptionResultMethod::UnwrapUnchecked
                    } else {
                        OptionResultMethod::Unwrap
                    }
                    .as_str(),
                ),
                values,
            ),
            OptionResultFunction::OptionExpect => self.js.call(
                self.runtime_member(
                    RuntimeValue::Option,
                    if self.unchecked() {
                        OptionResultMethod::ExpectUnchecked
                    } else {
                        OptionResultMethod::Expect
                    }
                    .as_str(),
                ),
                values,
            ),
            OptionResultFunction::OptionIsSome => self.js.call(
                self.runtime_member(RuntimeValue::Option, OptionResultMethod::IsSome.as_str()),
                values,
            ),
            OptionResultFunction::OptionIsNone => self.js.call(
                self.runtime_member(RuntimeValue::Option, OptionResultMethod::IsNone.as_str()),
                values,
            ),
            OptionResultFunction::OptionMap => self.js.call(
                self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
                values,
            ),

            function @ (OptionResultFunction::OptionAndThen
            | OptionResultFunction::OptionOrElse
            | OptionResultFunction::OptionOr
            | OptionResultFunction::OptionFilter
            | OptionResultFunction::OptionUnwrapOr
            | OptionResultFunction::OptionUnwrapOrElse
            | OptionResultFunction::OptionOkOr
            | OptionResultFunction::OptionOkOrElse
            | OptionResultFunction::OptionTake
            | OptionResultFunction::OptionReplace
            | OptionResultFunction::OptionAsRef
            | OptionResultFunction::OptionZip
            | OptionResultFunction::OptionXor
            | OptionResultFunction::OptionFlatten
            | OptionResultFunction::OptionIsSomeAnd
            | OptionResultFunction::OptionIsNoneOr
            | OptionResultFunction::OptionMapOr
            | OptionResultFunction::OptionMapOrElse
            | OptionResultFunction::OptionCopied) => self.js.call(
                self.runtime_member(
                    RuntimeValue::Option,
                    option_result_method(function).as_str(),
                ),
                values,
            ),
            // A type of the crate is dereferenced through its own `Deref`; any other is the
            // value it dereferences to.
            OptionResultFunction::OptionAsDeref => match impls.first() {
                Some(proof) => {
                    // Through the impl's record, which holds what its bounds hand it.
                    let Some(record) = self.trait_record(proof, span) else {
                        return self
                            .rejected(span, "rydshift: the selected `Deref` impl is unavailable");
                    };
                    let held = self.temp("held");
                    let dereferenced = self.js.call(
                        self.js.member(record, TraitMethod::Deref.as_str()),
                        [self.js.ident(&held)],
                    );
                    self.js.call(
                        self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
                        values.chain([self.js.arrow_expr(
                            vec![JsParam {
                                name: held,
                                ty: Some(self.compile_type(&proof.trait_ref.self_ty)),
                                optional: false,
                            }],
                            dereferenced,
                        )]),
                    )
                }
                // A `String` held as an object dereferences to its text.
                None if held.first().is_some_and(|part| self.string_object(part)) => {
                    let string = self.temp("held");
                    self.js.call(
                        self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
                        values.chain([self.js.arrow_expr(
                            vec![JsParam {
                                name: string.clone(),
                                ty: Some(self.runtime_type(RuntimeType::RustString)),
                                optional: false,
                            }],
                            self.js.member(self.js.ident(&string), STRING_TEXT),
                        )]),
                    )
                }
                None => self.js.call(
                    self.runtime_member(RuntimeValue::Option, OptionResultMethod::AsDeref.as_str()),
                    values,
                ),
            },
            OptionResultFunction::OptionIter => self.js.call_typed(
                self.runtime_member(RuntimeValue::Option, OptionResultMethod::Iter.as_str()),
                held.iter().map(|part| self.compile_type(part)).collect(),
                values,
            ),
            // The iterator owns what it holds: it is handed the glue of each part.
            function @ (OptionResultFunction::OptionIntoIter
            | OptionResultFunction::ResultIntoIter) => {
                let namespace = if function == OptionResultFunction::ResultIntoIter {
                    RuntimeValue::Result
                } else {
                    RuntimeValue::Option
                };
                let mut operands: Vec<JsExpression<'a>> = values.collect();
                let glue: Vec<Option<JsExpression<'a>>> =
                    held.iter().map(|part| self.drop_function(part)).collect();
                if glue.iter().any(Option::is_some) {
                    operands.extend(
                        glue.into_iter()
                            .map(|part| part.unwrap_or_else(|| self.js.undefined())),
                    );
                }
                // What it holds is named, since a `None` written out says nothing of it.
                self.js.call_typed(
                    self.runtime_member(namespace, OptionResultMethod::IntoIter.as_str()),
                    held.iter().map(|part| self.compile_type(part)).collect(),
                    operands,
                )
            }
            OptionResultFunction::OptionCloned => {
                let mut arguments: Vec<_> = values.collect();
                if let Some(record) = impls
                    .first()
                    .and_then(|bound| self.trait_record(bound, span))
                {
                    arguments.push(record);
                }
                self.js.call(
                    self.runtime_member(RuntimeValue::Option, OptionResultMethod::Cloned.as_str()),
                    arguments,
                )
            }

            function @ (OptionResultFunction::OptionAsMut
            | OptionResultFunction::OptionAsDerefMut
            | OptionResultFunction::OptionGetOrInsertWith) => {
                let mut arguments: Vec<JsExpression<'a>> = values.collect();
                let pointee = if let Type::Std(StdType::Option, types) = output {
                    types.first().and_then(|ty| {
                        let Type::Reference { pointee, .. } = ty else {
                            return None;
                        };
                        Some(pointee.as_ref())
                    })
                } else if let Type::Reference { pointee, .. } = output {
                    Some(pointee.as_ref())
                } else {
                    None
                };
                arguments.push(
                    js.bool(pointee.is_some_and(|held| boxed_mutable_reference(held, self.index))),
                );
                self.js.call(
                    self.runtime_member(
                        RuntimeValue::Option,
                        option_result_method(function).as_str(),
                    ),
                    arguments,
                )
            }
            OptionResultFunction::OptionUnwrapOrDefault => {
                let fallback = self.proved_default(output, impls.first(), span);
                self.js.call(
                    self.runtime_member(
                        RuntimeValue::Option,
                        OptionResultMethod::UnwrapOr.as_str(),
                    ),
                    values.chain([fallback]),
                )
            }
            OptionResultFunction::ResultIsOk => self.js.call(
                self.runtime_member(RuntimeValue::Result, OptionResultMethod::IsOk.as_str()),
                values,
            ),
            OptionResultFunction::ResultIsErr => self.js.call(
                self.runtime_member(RuntimeValue::Result, OptionResultMethod::IsErr.as_str()),
                values,
            ),
            OptionResultFunction::ResultMapErr => self.js.call(
                self.runtime_member(RuntimeValue::Result, OptionResultMethod::MapErr.as_str()),
                values,
            ),
            OptionResultFunction::ResultMap => self.js.call(
                self.runtime_member(RuntimeValue::Result, OptionResultMethod::Map.as_str()),
                values,
            ),

            function @ (OptionResultFunction::ResultAndThen
            | OptionResultFunction::ResultUnwrapOr
            | OptionResultFunction::ResultOrElse
            | OptionResultFunction::ResultOk
            | OptionResultFunction::ResultErr) => self.js.call(
                self.runtime_member(
                    RuntimeValue::Result,
                    option_result_method(function).as_str(),
                ),
                values,
            ),
            OptionResultFunction::ResultAsMut => {
                let mut arguments: Vec<JsExpression<'a>> = values.collect();
                let boxed = |ty: Option<&Type>| {
                    ty.is_some_and(|ty| {
                        let Type::Reference { pointee, .. } = ty else {
                            return false;
                        };
                        boxed_mutable_reference(pointee, self.index)
                    })
                };
                let types = if let Type::Std(StdType::Result, types) = output {
                    types.as_slice()
                } else {
                    &[]
                };
                arguments.push(js.bool(boxed(types.first())));
                arguments.push(js.bool(boxed(types.get(1))));
                self.js.call(
                    self.runtime_member(RuntimeValue::Result, OptionResultMethod::AsMut.as_str()),
                    arguments,
                )
            }
            OptionResultFunction::ResultUnwrapOrDefault => {
                let fallback = self.proved_default(output, impls.first(), span);
                self.js.call(
                    self.runtime_member(
                        RuntimeValue::Result,
                        OptionResultMethod::UnwrapOr.as_str(),
                    ),
                    values.chain([fallback]),
                )
            }
            function @ (OptionResultFunction::ResultUnwrap
            | OptionResultFunction::ResultUnwrapErr)
                if self.unchecked() =>
            {
                let method = if function == OptionResultFunction::ResultUnwrap {
                    OptionResultMethod::UnwrapUnchecked
                } else {
                    OptionResultMethod::UnwrapErrUnchecked
                };
                self.js.call(
                    self.runtime_member(RuntimeValue::Result, method.as_str()),
                    values,
                )
            }
            OptionResultFunction::ResultUnwrap => {
                let Some(record) = impls
                    .first()
                    .and_then(|bound| self.fmt_record_for_bound(bound, span))
                else {
                    return self.rejected(span, "rydshift: Result::unwrap without its Debug impl");
                };
                let mut arguments: Vec<JsExpression<'a>> = values.collect();
                arguments.push(record);
                self.js.call(
                    self.runtime_member(RuntimeValue::Result, OptionResultMethod::Unwrap.as_str()),
                    arguments,
                )
            }
            OptionResultFunction::ResultUnwrapErr => {
                let Some(record) = impls
                    .first()
                    .and_then(|bound| self.fmt_record_for_bound(bound, span))
                else {
                    return self
                        .rejected(span, "rydshift: Result::unwrap_err without its Debug impl");
                };
                let mut arguments: Vec<JsExpression<'a>> = values.collect();
                arguments.push(record);
                self.js.call(
                    self.runtime_member(
                        RuntimeValue::Result,
                        OptionResultMethod::UnwrapErr.as_str(),
                    ),
                    arguments,
                )
            }
        }
    }
}
