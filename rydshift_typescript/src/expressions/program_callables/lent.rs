//! What a borrow lends to generic code that takes a value of the program's that implements a
//! function trait as a function, inside what it borrows: turned in place into what generic code
//! takes as the call starts, and back as it ends, however it ends. The caller's own container is
//! what the callee reads and changes, as the borrow lends it, and no other code runs on it in
//! between.

use oxc_ast::ast::{Expression as JsExpression, Statement};
use rydshift_ir::call::Call;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::dynamic::ClosureMethod;
use super::super::super::runtime::javascript::ReferenceField;
use super::Called;
use super::fields::Direction;
use super::held_by;
use crate::index_number;

impl<'a> TsCodegen<'_, 'a> {
    /// `value`, a borrow of type `actual` of what the callee declares as `declared` behind a
    /// borrow: what it borrows turned in place for the call, and back once it ends.
    pub(super) fn lent_callables(
        &self,
        value: JsExpression<'a>,
        declared: &Type,
        actual: &Type,
        mutable: bool,
        Called { call, generics }: Called<'_>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        // A value a mutable borrow holds as its reference object is changed through it.
        if mutable && self.reference_is_boxed(actual) {
            let lent = self.spill("lent", value, actual);
            let place = || js.member(js.ident(&lent), ReferenceField::Value.as_str());
            let handed = self.program_callables_in(
                place(),
                declared,
                actual,
                Called { call, generics },
                span,
            );
            self.push(js.expr_stmt(js.assign(
                js.target_member(js.ident(&lent), ReferenceField::Value.as_str()),
                handed,
            )));
            let back =
                self.program_values_in(place(), declared, actual, Called { call, generics }, span);
            let restore = js.expr_stmt(js.assign(
                js.target_member(js.ident(&lent), ReferenceField::Value.as_str()),
                back,
            ));
            self.lent_restores.borrow_mut().push(restore);
            return js.ident(&lent);
        }
        let in_place = matches!(
            actual,
            Type::Std(StdType::Vec, _)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Tuple(_)
                | Type::Adt(..)
        );
        // What a shared borrow lends that is no object of its own is read, never changed: a
        // copy of it made what generic code takes is what it reads.
        if !in_place {
            if let Some((held, made)) = super::transparent(declared, actual) {
                return self.lent_callables(
                    value,
                    held,
                    made,
                    mutable,
                    Called { call, generics },
                    span,
                );
            }
            return self.program_callables_in(
                value,
                declared,
                actual,
                Called { call, generics },
                span,
            );
        }
        let lent = self.spill("lent", value, actual);
        let handed = self.converted_in_place(
            &lent,
            declared,
            actual,
            Called { call, generics },
            Direction::Handed,
            span,
        );
        for statement in handed {
            self.push(statement);
        }
        let back = self.converted_in_place(
            &lent,
            declared,
            actual,
            Called { call, generics },
            Direction::GivenBack,
            span,
        );
        self.lent_restores.borrow_mut().extend(back);
        js.ident(&lent)
    }

    /// `value`, a mutable borrow of type `borrow` of a value of the program's of type `made`,
    /// which the callee takes as a function: a reference that reads the function of what the
    /// caller's place holds as it is read, and writes the value a function written through it was
    /// made of to that place.
    pub(super) fn lent_program_callable(
        &self,
        value: JsExpression<'a>,
        borrow: &Type,
        made: &Type,
        call: &Call,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let lent = self.spill("lent", value, borrow);
        let current = self.temp("current");
        let making = self.collect(|| {
            let function =
                self.program_callable(js.ident(&current), made, call.callable_proofs(), span);
            self.push(js.ret(Some(function)));
        });
        let make = js.arrow(
            vec![JsParam {
                name: current,
                ty: Some(self.compile_type(made)),
                optional: false,
            }],
            None,
            making,
        );
        let read = js.arrow_expr(
            Vec::new(),
            js.call(
                make,
                [js.call(self.runtime(RuntimeValue::Deref), [js.ident(&lent)])],
            ),
        );
        let written = self.temp("written");
        let write = js.arrow_expr(
            vec![JsParam {
                name: written.clone(),
                ty: None,
                optional: false,
            }],
            js.call(
                self.runtime(RuntimeValue::AssignThrough),
                [
                    js.ident(&lent),
                    js.call(
                        self.runtime_member(RuntimeValue::Closure, ClosureMethod::HeldBy.as_str()),
                        [js.ident(&written)],
                    ),
                ],
            ),
        );
        js.call(self.runtime(RuntimeValue::Ref), [read, write])
    }

    /// `called`, a call of type `output` whose arguments lent `restores` turned: what they lent
    /// turned back as it ends, however it ends.
    pub(crate) fn restored_after(
        &self,
        called: JsExpression<'a>,
        restores: Vec<Statement<'a>>,
        output: &Type,
    ) -> JsExpression<'a> {
        let js = &self.js;
        if restores.is_empty() {
            return called;
        }
        if matches!(output, Type::Unit | Type::Never) {
            self.push(self.cleanup(vec![js.expr_stmt(called)], restores));
            return js.undefined();
        }
        let slot = self.temp("given");
        self.push(js.let_decl(&slot, Some(self.compile_type(output)), None, false));
        let store = js.expr_stmt(js.assign(js.target_ident(&slot), called));
        self.push(self.cleanup(vec![store], restores));
        js.ident(&slot)
    }

    /// Statements that turn each element or field of `lent`, a container of type `actual` the
    /// callee declares as `declared`, the way `direction` says, in place.
    fn converted_in_place(
        &self,
        lent: &str,
        declared: &Type,
        actual: &Type,
        Called { call, generics }: Called<'_>,
        direction: Direction,
        span: SpanId,
    ) -> Vec<Statement<'a>> {
        let js = &self.js;
        let element = held_by(declared, actual, StdType::Vec).or_else(|| {
            if let (Type::Array { element: held, .. }, Type::Array { element: made, .. })
            | (Type::Slice(held), Type::Slice(made)) = (declared, actual)
            {
                Some((held.as_ref(), made.as_ref()))
            } else {
                None
            }
        });
        if let Some((held, made)) = element {
            let method = if matches!(actual, Type::Slice(_)) {
                ClosureMethod::MapSliceInPlace
            } else {
                ClosureMethod::MapInPlace
            };
            let mapping =
                self.direction_mapping(held, made, Called { call, generics }, direction, span);
            return vec![js.expr_stmt(js.call(
                self.runtime_member(RuntimeValue::Closure, method.as_str()),
                [js.ident(lent), mapping],
            ))];
        }
        if let (Type::Tuple(held), Type::Tuple(made)) = (declared, actual) {
            return held
                .iter()
                .zip(made)
                .enumerate()
                .filter(|(_, (held, made))| {
                    self.holds_program_callable(held, made, Called { call, generics })
                })
                .map(|(position, (held, made))| {
                    let index = || js.number(index_number(position));
                    let part = js.index(js.ident(lent), index());
                    let converted = match direction {
                        Direction::Handed => self.program_callables_in(
                            part,
                            held,
                            made,
                            Called { call, generics },
                            span,
                        ),
                        Direction::GivenBack => self.program_values_in(
                            part,
                            held,
                            made,
                            Called { call, generics },
                            span,
                        ),
                    };
                    js.expr_stmt(js.assign(js.target_index(js.ident(lent), index()), converted))
                })
                .collect();
        }
        self.adt_fields_converted(
            lent,
            (declared, actual),
            Called { call, generics },
            direction,
            span,
        )
    }

    /// The function that turns each element of type `made`, which the callee declares as `held`,
    /// the way `direction` says.
    pub(super) fn direction_mapping(
        &self,
        held: &Type,
        made: &Type,
        Called { call, generics }: Called<'_>,
        direction: Direction,
        span: SpanId,
    ) -> JsExpression<'a> {
        let name = self.temp("element");
        let mut converted = None;
        let mut body = self.collect(|| {
            converted = Some(match direction {
                Direction::Handed => self.program_callables_in(
                    self.js.ident(&name),
                    held,
                    made,
                    Called { call, generics },
                    span,
                ),
                Direction::GivenBack => self.program_values_in(
                    self.js.ident(&name),
                    held,
                    made,
                    Called { call, generics },
                    span,
                ),
            });
        });
        body.push(self.js.ret(converted));
        // What is handed is the caller's value, whose type says what it is when the container
        // holds none.
        let ty = match direction {
            Direction::Handed => Some(self.compile_type(made)),
            Direction::GivenBack => None,
        };
        self.js.arrow(
            vec![JsParam {
                name,
                ty,
                optional: false,
            }],
            None,
            body,
        )
    }
}
