//! A pointer-sized integer crossing between a crate that holds `isize` and `usize` as bigints
//! and the runtime, which takes and gives them as numbers (`ir/pointer.rs`): each crosses
//! where it is, inside options, results, tuples and the closures the runtime calls.

use oxc_ast::ast::Expression as JsExpression;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::pointer::PointerSizedMethod;
use super::super::runtime::{OptionResultMethod, RuntimeValue};
use crate::ir::PointerSized;
use crate::ir::expression::{Expression, ExpressionKind};
use crate::ir::pointer::{Crossing, PointerSite, PointerStep};
use crate::ir::std_item::StdType;
use crate::ir::symbol::SpanId;
use crate::ir::types::{IntType, Type};

/// The step of each of `sites` at `depth`, where it has one.
fn step_at(site: &PointerSite, depth: usize) -> Option<PointerStep> {
    site.steps.get(depth).copied()
}

impl<'a> TsCodegen<'_, 'a> {
    /// How a type being written holds `isize` and `usize`: as the crate does, or as numbers
    /// where it is the type of a value crossing into the runtime.
    pub(in crate::codegen::typescript) fn held_pointer_sized(&self) -> PointerSized {
        if self.runtime_numbers.get() {
            PointerSized::Number
        } else {
            self.krate.program.pointer_sized
        }
    }

    /// `body`, with the types it writes those of what `expression` compiles to: a value crossing
    /// into the runtime holds its pointer-sized integers as numbers.
    pub(in crate::codegen::typescript) fn as_value<T>(
        &self,
        expression: &Expression,
        body: impl FnOnce() -> T,
    ) -> T {
        let crossing = matches!(
            expression.kind,
            ExpressionKind::PointerCrossing {
                crossing: Crossing::IntoRuntime,
                ..
            }
        );
        let outer = self
            .runtime_numbers
            .replace(crossing || self.runtime_numbers.get());
        let made = body();
        self.runtime_numbers.set(outer);
        made
    }

    /// `value`, an index of type `ty` the runtime reads, as it reads one: a `usize` or a range
    /// of them is a number where the crate holds them as bigints.
    pub(in crate::codegen::typescript) fn runtime_index(
        &self,
        value: JsExpression<'a>,
        ty: &Type,
    ) -> JsExpression<'a> {
        if self.krate.program.pointer_sized != PointerSized::Bigint {
            return value;
        }
        match ty.peel_references() {
            Type::Int(IntType::Usize) => self
                .js
                .call(self.pointer_member(PointerSizedMethod::Narrow), [value]),
            Type::Std(
                StdType::Range
                | StdType::RangeInclusive
                | StdType::RangeFrom
                | StdType::RangeTo
                | StdType::RangeToInclusive,
                parts,
            ) if parts.first() == Some(&Type::Int(IntType::Usize)) => self.js.call(
                self.pointer_member(PointerSizedMethod::NarrowRange),
                [value],
            ),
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
        match self.krate.program.pointer_sized {
            PointerSized::Number => value,
            PointerSized::Bigint => self
                .js
                .call(self.pointer_member(PointerSizedMethod::Wide), [value]),
        }
    }

    /// `hint`, a size hint the runtime gives, as the crate holds its `usize`s.
    pub(in crate::codegen::typescript) fn size_hint_held(
        &self,
        hint: JsExpression<'a>,
        span: SpanId,
    ) -> JsExpression<'a> {
        if self.krate.program.pointer_sized != PointerSized::Bigint {
            return hint;
        }
        let lower = PointerSite {
            steps: vec![PointerStep::Field { index: 0, of: 2 }],
            signed: false,
        };
        let upper = PointerSite {
            steps: vec![PointerStep::Field { index: 1, of: 2 }, PointerStep::Some],
            signed: false,
        };
        self.crossed(hint, &[&lower, &upper], 0, Crossing::OutOfRuntime, span)
    }

    fn pointer_member(&self, method: PointerSizedMethod) -> JsExpression<'a> {
        self.runtime_member(RuntimeValue::PointerSized, method.as_str())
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

    /// `value`, with the pointer-sized integers at `sites`, each past its first `depth` steps,
    /// crossing `crossing`.
    pub(in crate::codegen::typescript) fn crossed(
        &self,
        value: JsExpression<'a>,
        sites: &[&PointerSite],
        depth: usize,
        crossing: Crossing,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        if let Some(site) = sites.iter().find(|site| site.steps.len() == depth) {
            let method = match (crossing, site.signed) {
                (Crossing::IntoRuntime, false) => PointerSizedMethod::Narrow,
                (Crossing::IntoRuntime, true) => PointerSizedMethod::NarrowSigned,
                (Crossing::OutOfRuntime, false) => PointerSizedMethod::Wide,
                (Crossing::OutOfRuntime, true) => PointerSizedMethod::WideSigned,
            };
            return js.call(self.pointer_member(method), [value]);
        }
        let within = |step: PointerStep| -> Vec<&PointerSite> {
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
            PointerStep::Deref => {
                self.crossed(value, &within(PointerStep::Deref), depth.saturating_add(1), crossing, span)
            }
            PointerStep::Some => {
                let inner = within(PointerStep::Some);
                let mapped =
                    self.crossing_function(|held| self.crossed(held, &inner, depth.saturating_add(1), crossing, span));
                js.call(
                    self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
                    [value, mapped],
                )
            }
            PointerStep::Ok | PointerStep::Err => {
                let mut result = value;
                for (step, method) in [
                    (PointerStep::Ok, OptionResultMethod::Map),
                    (PointerStep::Err, OptionResultMethod::MapErr),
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
            PointerStep::Field { of, .. } => {
                let method = match of {
                    2 => PointerSizedMethod::Pair,
                    3 => PointerSizedMethod::Triple,
                    _ => {
                        return self.rejected(
                            span,
                            "rydshift: a tuple of this many fields with a pointer-sized integer the runtime gives is not generated",
                        );
                    }
                };
                let fields = (0..of).map(|index| {
                    let inner = within(PointerStep::Field { index, of });
                    if inner.is_empty() {
                        self.pointer_member(PointerSizedMethod::Same)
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
            PointerStep::Argument { .. } | PointerStep::Returned => {
                self.crossed_closure(value, sites, depth, crossing, span, first)
            }
            // A range the runtime reads is read for its bounds alone.
            PointerStep::Range => match crossing {
                Crossing::IntoRuntime => {
                    js.call(self.pointer_member(PointerSizedMethod::NarrowRange), [value])
                }
                Crossing::OutOfRuntime => self.rejected(
                    span,
                    "rydshift: a range of pointer-sized integers the runtime gives is not generated where its integers are bigints",
                ),
            },
            PointerStep::Item => self.rejected(
                span,
                "rydshift: an iterator whose items hold a pointer-sized integer the runtime counts is not generated where its integers are bigints",
            ),
        }
    }

    /// A closure the runtime calls, `value`, whose arguments cross out of the runtime before it
    /// is called and whose answer crosses back in: `(a, b) => crossed(value(crossed(a), b))`.
    fn crossed_closure(
        &self,
        value: JsExpression<'a>,
        sites: &[&PointerSite],
        depth: usize,
        crossing: Crossing,
        span: SpanId,
        first: PointerStep,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let arity = sites.iter().find_map(|site| match step_at(site, depth) {
            Some(PointerStep::Argument { of, .. }) => Some(of),
            _ => None,
        });
        let Some(arity) = arity.or(match first {
            PointerStep::Returned => None,
            _ => Some(0),
        }) else {
            return self.rejected(
                span,
                "rydshift: a closure the runtime calls whose answer alone is a pointer-sized integer is not generated where its integers are bigints",
            );
        };
        let names: Vec<String> = (0..arity)
            .map(|_| self.names.borrow_mut().fresh("argument"))
            .collect();
        let arguments = names.iter().enumerate().map(|(index, name)| {
            let inner: Vec<&PointerSite> = sites
                .iter()
                .copied()
                .filter(|site| {
                    step_at(site, depth) == Some(PointerStep::Argument { index, of: arity })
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
        let returned: Vec<&PointerSite> = sites
            .iter()
            .copied()
            .filter(|site| step_at(site, depth) == Some(PointerStep::Returned))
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
