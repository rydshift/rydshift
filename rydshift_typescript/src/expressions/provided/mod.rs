//! A call through a bound of a provided method of an iterator trait: the receiver's impl's own of
//! the method where its record carries one, which Rust calls wherever the call is made; else its
//! own of a method the default reaches, as the default reaches it; else the standard library's.

mod fallbacks;
mod links;

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, Statement};
use rydshift_ir::call::{Call, ProvidedCall};
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::Generics;
use rydshift_ir::provided::ProvidedMethod;
use rydshift_ir::symbol::{SpanId, StdPanicSite};
use rydshift_ir::types::Type;

use self::fallbacks::{FALLBACKS, RUNTIME_CARRIED, Through};
use super::super::TsCodegen;
use super::super::names::value_case;
use crate::calls::records::members::runtime_dictionary;
use crate::runtime::RuntimeValue;
use crate::runtime::dynamic::ClosureMethod;

/// A call through a bound of a provided method, as each branch of it lowers it.
#[derive(Clone, Copy)]
struct Site<'s> {
    provided: &'s ProvidedCall,
    /// What the impl's own of a method is handed, as the method takes it.
    arguments: &'s [Expression],
    span: SpanId,
}

impl<'a> TsCodegen<'_, 'a> {
    /// `call`, a call through a bound of `provided`: the impl's own where the bound's record has
    /// it, else its own of each method the default reaches, else the call as the standard library
    /// makes it. Each is lowered in its own branch, so what the call evaluates is evaluated once.
    pub(super) fn provided_call(
        &self,
        provided: &ProvidedCall,
        call: &Call,
        arguments: &[Expression],
        output: &Type,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        if RUNTIME_CARRIED.contains(&provided.method) {
            return None;
        }
        let site = Site {
            provided,
            arguments: &provided.operands,
            span,
        };
        let js = &self.js;
        let record = self.temp("impl");
        let found = self.trait_record(&provided.receiver, span)?;
        self.push(js.let_decl(&record, None, Some(found), true));
        let result = self.temp("provided");
        self.push(js.let_decl(&result, Some(self.compile_type(output)), None, false));
        let assigned =
            |value: JsExpression<'a>| js.expr_stmt(js.assign(js.target_ident(&result), value));
        // The standard library's, where the impl writes none of them.
        let mut standard_value = None;
        let mut otherwise = self.collect(|| {
            standard_value = Some(self.dispatched_call(call, arguments, output, span));
        });
        let Some(standard_value) = standard_value else {
            return Some(self.rejected(span, "rydshift: a provided call lowered no value"));
        };
        otherwise.push(assigned(standard_value));
        let fallbacks = FALLBACKS
            .iter()
            .find(|(method, _)| *method == provided.method)
            .map_or(&[][..], |(_, fallbacks)| *fallbacks);
        for (position, reached) in fallbacks.iter().enumerate().rev() {
            let Some(link) = provided
                .links
                .iter()
                .find(|link| link.method == reached.method)
            else {
                continue;
            };
            // The default that calls it, in the standard library, is where it reports.
            let calling = match position
                .checked_sub(1)
                .and_then(|before| fallbacks.get(before))
            {
                Some(before) => before.method,
                None => provided.method,
            };
            let Some(reached_at) = calling.reached_at(reached.method) else {
                return Some(self.rejected(
                    span,
                    "rydshift: a provided method reached where the standard library calls it nowhere",
                ));
            };
            let at = || self.std_location(StdPanicSite::Iterators(reached_at));
            otherwise = self.own_branch(
                &record,
                reached.method,
                |member| {
                    let called = match reached.through {
                        Through::Same => self.own_provided_call(member, site, at()),
                        Through::Comparing(comparison) => {
                            self.comparing_call(member, site, link, comparison, at())
                        }
                        Through::Mapping(mapped) => self.mapping_call(member, site, mapped, at()),
                    };
                    self.answered(called, reached.answer)
                },
                &assigned,
                otherwise,
            );
        }
        let own = self.own_branch(
            &record,
            provided.method,
            |member| {
                let at = self
                    .handed_caller(call.site, span)
                    .unwrap_or_else(|| self.js.undefined());
                Some(self.own_provided_call(member, site, at))
            },
            &assigned,
            otherwise,
        );
        for statement in own {
            self.push(statement);
        }
        Some(js.ident(&result))
    }

    /// The statements that take `method` of the impl's record `record`, and run `called` of it
    /// where the impl writes one, else `otherwise`.
    fn own_branch(
        &self,
        record: &str,
        method: ProvidedMethod,
        called: impl FnOnce(&str) -> Option<JsExpression<'a>>,
        assigned: &dyn Fn(JsExpression<'a>) -> Statement<'a>,
        otherwise: Vec<Statement<'a>>,
    ) -> Vec<Statement<'a>> {
        let js = &self.js;
        let member = self.temp("own");
        // The record's static type names only what the runtime steps it by.
        let taken = js.call(
            js.member(js.ident("Reflect"), "get"),
            [js.ident(record), js.string(&value_case(method.rust_name()))],
        );
        let mut value = None;
        let mut body = self.collect(|| value = called(&member));
        if let Some(value) = value {
            body.push(assigned(value));
        }
        vec![
            js.let_decl(&member, None, Some(taken), true),
            js.if_stmt(
                js.binary(
                    js.ident(&member),
                    BinaryOperator::StrictInequality,
                    js.undefined(),
                ),
                body,
                Some(otherwise),
            ),
        ]
    }

    /// The call of the impl's own `own`, handed what the trait declares the method to take: the
    /// receiver and the arguments as generic code holds them, the method's own const arguments,
    /// the record of each bound it declares, the location `at`, and the glue of its own type
    /// parameters.
    fn own_provided_call(
        &self,
        own: &str,
        site: Site<'_>,
        at: JsExpression<'a>,
    ) -> JsExpression<'a> {
        let Site {
            provided,
            arguments,
            span,
        } = site;
        let operands: Vec<&Expression> = arguments.iter().collect();
        let handed = &provided.arguments;
        // A value of the program's that implements the function trait a parameter is bound by
        // is the function the impl's own method takes, as any generic function does.
        let mut values: Vec<JsExpression<'a>> = self
            .operands(&operands)
            .into_iter()
            .zip(arguments)
            .enumerate()
            .map(|(index, (value, argument))| {
                let callable = provided.params.get(index).is_some_and(|param| {
                    self.callable_parameter_type(param, None, &provided.declared)
                        .is_some()
                });
                if callable {
                    self.program_callable(value, &argument.ty, &handed.proofs, span)
                } else {
                    value
                }
            })
            .collect();
        values.extend(
            handed
                .const_arguments
                .iter()
                .map(|argument| self.const_argument(argument, span)),
        );
        values.extend(
            handed
                .proofs
                .iter()
                .filter(|proof| runtime_dictionary(proof.trait_ref.trait_id))
                .filter_map(|proof| self.trait_record(proof, span)),
        );
        values.push(at);
        // The trait's own `Self` comes first, then the method's own type arguments.
        // What it drops of a value it took as a function is the function made of it.
        values.extend(self.own_glue_arguments_with(
            &Generics::default(),
            &provided.declared,
            handed.type_arguments.get(1..).unwrap_or_default(),
            &|parameter, glue| {
                let taken = Type::Parameter(parameter.clone());
                if self
                    .callable_parameter_type(&taken, None, &provided.declared)
                    .is_some()
                {
                    self.js.call(
                        self.runtime_member(
                            RuntimeValue::Closure,
                            ClosureMethod::HeldGlue.as_str(),
                        ),
                        [glue],
                    )
                } else {
                    glue
                }
            },
        ));
        self.js.call(self.js.ident(own), values)
    }
}
