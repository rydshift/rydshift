//! An integer crossing between a program that holds it otherwise than the runtime and the
//! runtime (`ir/crossing.rs`): `isize` and `usize` held as bigints, which the runtime takes and
//! gives as numbers, and the 64- and 128-bit integers held as numbers, which it takes and gives
//! as bigints. Each crosses where it is, inside options, results, tuples and the closures the
//! runtime calls.

use oxc_ast::ast::Expression as JsExpression;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::crossing::CrossingMethod;
use super::super::runtime::{OptionResultMethod, RuntimeValue};
use crate::ir::IntegerHolding;
use crate::ir::crossing::{Crossing, CrossingStep, IntegerSite};
use crate::ir::expression::{Expression, ExpressionKind};
use crate::ir::std_item::StdType;
use crate::ir::symbol::SpanId;
use crate::ir::types::{IntType, Type};

/// The step of each of `sites` at `depth`, where it has one.
fn step_at(site: &IntegerSite, depth: usize) -> Option<CrossingStep> {
    site.steps.get(depth).copied()
}

impl<'a> TsCodegen<'_, 'a> {
    /// How a type being written holds its integers: as the program does, or as the runtime does
    /// where it is the type of a value crossing into the runtime.
    pub(in crate::codegen::typescript) fn held_integers(&self) -> IntegerHolding {
        if self.runtime_held.get() {
            IntegerHolding::Exact
        } else {
            self.krate.program.integers
        }
    }

    /// `body`, with the types it writes those of what `expression` compiles to: a value crossing
    /// into the runtime holds its integers as the runtime does.
    pub(in crate::codegen::typescript) fn as_value<T>(
        &self,
        expression: &Expression,
        body: impl FnOnce() -> T,
    ) -> T {
        let crossing = matches!(
            expression.kind,
            ExpressionKind::IntegerCrossing {
                crossing: Crossing::IntoRuntime,
                ..
            }
        );
        let outer = self
            .runtime_held
            .replace(crossing || self.runtime_held.get());
        let made = body();
        self.runtime_held.set(outer);
        made
    }

    /// `value`, an index of type `ty` the runtime reads, as it reads one: a `usize` or a range
    /// of them is a number where the crate holds them as bigints.
    pub(in crate::codegen::typescript) fn runtime_index(
        &self,
        value: JsExpression<'a>,
        ty: &Type,
    ) -> JsExpression<'a> {
        if self.krate.program.integers != IntegerHolding::Bigint {
            return value;
        }
        match ty.peel_references() {
            Type::Int(IntType::Usize) => self
                .js
                .call(self.pointer_member(CrossingMethod::Narrow), [value]),
            Type::Std(
                StdType::Range
                | StdType::RangeInclusive
                | StdType::RangeFrom
                | StdType::RangeTo
                | StdType::RangeToInclusive,
                parts,
            ) if parts.first() == Some(&Type::Int(IntType::Usize)) => self
                .js
                .call(self.pointer_member(CrossingMethod::NarrowRange), [value]),
            _ => value,
        }
    }

    /// The operands of an indexing, `values` of `arguments`: the receiver, then the index the
    /// runtime reads, as it reads one.
    pub(in crate::codegen::typescript) fn indexed_operands(
        &self,
        values: impl IntoIterator<Item = JsExpression<'a>>,
        arguments: &[&Expression],
    ) -> Vec<JsExpression<'a>> {
        values
            .into_iter()
            .zip(
                arguments
                    .iter()
                    .map(|argument| Some(&argument.ty))
                    .chain(std::iter::repeat(None)),
            )
            .enumerate()
            .map(|(position, (value, ty))| match (position, ty) {
                (1, Some(ty)) => self.runtime_index(value, ty),
                _ => value,
            })
            .collect()
    }

    /// `value`, a `usize` the runtime gives, as the crate holds it.
    pub(in crate::codegen::typescript) fn runtime_index_held(
        &self,
        value: JsExpression<'a>,
    ) -> JsExpression<'a> {
        match self.krate.program.integers {
            IntegerHolding::Exact | IntegerHolding::Number => value,
            IntegerHolding::Bigint => self
                .js
                .call(self.pointer_member(CrossingMethod::Wide), [value]),
        }
    }

    /// `hint`, a size hint the runtime gives, as the crate holds its `usize`s.
    pub(in crate::codegen::typescript) fn size_hint_held(
        &self,
        hint: JsExpression<'a>,
        span: SpanId,
    ) -> JsExpression<'a> {
        if self.krate.program.integers != IntegerHolding::Bigint {
            return hint;
        }
        let lower = IntegerSite {
            steps: vec![CrossingStep::Field { index: 0, of: 2 }],
            int: IntType::Usize,
        };
        let upper = IntegerSite {
            steps: vec![CrossingStep::Field { index: 1, of: 2 }, CrossingStep::Some],
            int: IntType::Usize,
        };
        self.crossed(hint, &[&lower, &upper], 0, Crossing::OutOfRuntime, span)
    }

    fn pointer_member(&self, method: CrossingMethod) -> JsExpression<'a> {
        self.runtime_member(RuntimeValue::IntegerCrossing, method.as_str())
    }

    /// `(value) => body(value)`, a function of a fresh name.
    fn crossing_function(
        &self,
        body: impl FnOnce(JsExpression<'a>) -> JsExpression<'a>,
    ) -> JsExpression<'a> {
        let name = self.names.borrow_mut().fresh("crossed");
        let value = self.js.ident(&name);
        self.js.arrow_expr(
            vec![JsParam {
                name,
                ty: None,
                optional: false,
            }],
            body(value),
        )
    }

    /// `value`, with the integers at `sites`, each past its first `depth` steps, crossing
    /// `crossing`.
    pub(in crate::codegen::typescript) fn crossed(
        &self,
        value: JsExpression<'a>,
        sites: &[&IntegerSite],
        depth: usize,
        crossing: Crossing,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        if let Some(site) = sites.iter().find(|site| site.steps.len() == depth) {
            let method = match (crossing, site.int) {
                (Crossing::IntoRuntime, IntType::Usize) => CrossingMethod::Narrow,
                (Crossing::IntoRuntime, IntType::Isize) => CrossingMethod::NarrowSigned,
                (Crossing::OutOfRuntime, IntType::Usize) => CrossingMethod::Wide,
                (Crossing::OutOfRuntime, IntType::Isize) => CrossingMethod::WideSigned,
                (Crossing::IntoRuntime, IntType::U64) => CrossingMethod::BigU64,
                (Crossing::IntoRuntime, IntType::I64) => CrossingMethod::BigI64,
                (Crossing::IntoRuntime, IntType::U128) => CrossingMethod::BigU128,
                (Crossing::IntoRuntime, IntType::I128) => CrossingMethod::BigI128,
                (
                    Crossing::OutOfRuntime,
                    IntType::U64 | IntType::I64 | IntType::U128 | IntType::I128,
                ) => CrossingMethod::Rounded,
                (
                    Crossing::IntoRuntime | Crossing::OutOfRuntime,
                    IntType::I8
                    | IntType::I16
                    | IntType::I32
                    | IntType::U8
                    | IntType::U16
                    | IntType::U32,
                ) => {
                    return self.rejected(
                        span,
                        "rydshift: an integer of 32 bits or fewer, which every program holds as the runtime does, crossing",
                    );
                }
            };
            return js.call(self.pointer_member(method), [value]);
        }
        let within = |step: CrossingStep| -> Vec<&IntegerSite> {
            sites
                .iter()
                .copied()
                .filter(|site| step_at(site, depth) == Some(step))
                .collect()
        };
        let Some(first) = sites.first().and_then(|site| step_at(site, depth)) else {
            return value;
        };
        match first {
            // A shared reference to a number is the number.
            CrossingStep::Deref => {
                self.crossed(value, &within(CrossingStep::Deref), depth.saturating_add(1), crossing, span)
            }
            CrossingStep::Some => {
                let inner = within(CrossingStep::Some);
                let mapped =
                    self.crossing_function(|held| self.crossed(held, &inner, depth.saturating_add(1), crossing, span));
                js.call(
                    self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
                    [value, mapped],
                )
            }
            CrossingStep::Ok | CrossingStep::Err => {
                let mut result = value;
                for (step, method) in [
                    (CrossingStep::Ok, OptionResultMethod::Map),
                    (CrossingStep::Err, OptionResultMethod::MapErr),
                ] {
                    let inner = within(step);
                    if inner.is_empty() {
                        continue;
                    }
                    let mapped = self.crossing_function(|held| {
                        self.crossed(held, &inner, depth.saturating_add(1), crossing, span)
                    });
                    result = js.call(
                        self.runtime_member(RuntimeValue::Result, method.as_str()),
                        [result, mapped],
                    );
                }
                result
            }
            CrossingStep::Field { of, .. } => {
                let method = match of {
                    2 => CrossingMethod::Pair,
                    3 => CrossingMethod::Triple,
                    _ => {
                        return self.rejected(
                            span,
                            "rydshift: a tuple of this many fields with an integer the program holds otherwise than the runtime is not generated",
                        );
                    }
                };
                let fields = (0..of).map(|index| {
                    let inner = within(CrossingStep::Field { index, of });
                    if inner.is_empty() {
                        self.pointer_member(CrossingMethod::Same)
                    } else {
                        self.crossing_function(|held| {
                            self.crossed(held, &inner, depth.saturating_add(1), crossing, span)
                        })
                    }
                });
                js.call(
                    self.pointer_member(method),
                    std::iter::once(value).chain(fields).collect::<Vec<_>>(),
                )
            }
            CrossingStep::Argument { .. } | CrossingStep::Returned => {
                self.crossed_closure(value, sites, depth, crossing, span, first)
            }
            // A range the runtime reads is read for its bounds alone.
            CrossingStep::Range => match crossing {
                Crossing::IntoRuntime => {
                    js.call(self.pointer_member(CrossingMethod::NarrowRange), [value])
                }
                Crossing::OutOfRuntime => self.rejected(
                    span,
                    "rydshift: a range of integers the runtime gives is not generated where the program holds them otherwise",
                ),
            },
            CrossingStep::Item => self.rejected(
                span,
                "rydshift: an iterator whose items hold an integer the runtime makes is not generated where the program holds it otherwise",
            ),
        }
    }

    /// A closure the runtime calls, `value`, whose arguments cross out of the runtime before it
    /// is called and whose answer crosses back in: `(a, b) => crossed(value(crossed(a), b))`.
    fn crossed_closure(
        &self,
        value: JsExpression<'a>,
        sites: &[&IntegerSite],
        depth: usize,
        crossing: Crossing,
        span: SpanId,
        first: CrossingStep,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let arity = sites.iter().find_map(|site| match step_at(site, depth) {
            Some(CrossingStep::Argument { of, .. }) => Some(of),
            _ => None,
        });
        let Some(arity) = arity.or(match first {
            CrossingStep::Returned => None,
            _ => Some(0),
        }) else {
            return self.rejected(
                span,
                "rydshift: a closure the runtime calls whose answer alone is an integer the program holds otherwise is not generated",
            );
        };
        let names: Vec<String> = (0..arity)
            .map(|_| self.names.borrow_mut().fresh("argument"))
            .collect();
        let arguments = names.iter().enumerate().map(|(index, name)| {
            let inner: Vec<&IntegerSite> = sites
                .iter()
                .copied()
                .filter(|site| {
                    step_at(site, depth) == Some(CrossingStep::Argument { index, of: arity })
                })
                .collect();
            if inner.is_empty() {
                js.ident(name)
            } else {
                self.crossed(
                    js.ident(name),
                    &inner,
                    depth.saturating_add(1),
                    crossing.reversed(),
                    span,
                )
            }
        });
        let called = js.call(value, arguments.collect::<Vec<_>>());
        let returned: Vec<&IntegerSite> = sites
            .iter()
            .copied()
            .filter(|site| step_at(site, depth) == Some(CrossingStep::Returned))
            .collect();
        let body = if returned.is_empty() {
            called
        } else {
            self.crossed(called, &returned, depth.saturating_add(1), crossing, span)
        };
        js.arrow_expr(
            names
                .into_iter()
                .map(|name| JsParam {
                    name,
                    ty: None,
                    optional: false,
                })
                .collect(),
            body,
        )
    }
}
