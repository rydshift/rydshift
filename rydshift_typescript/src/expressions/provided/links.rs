//! The call of an impl's own of a method a default reaches, made of the call as the default makes
//! it, and what the default makes of what it gives.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, LogicalOperator};
use rydshift_ir::call::{ProvidedLink, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type, Tys};

use super::Site;
use super::fallbacks::{Answer, Comparison, Mapped};
use crate::TsCodegen;
use crate::calls::records::members::runtime_dictionary;
use crate::js::Param as JsParam;
use crate::runtime::RuntimeValue;

impl<'a> TsCodegen<'_, 'a> {
    /// What the default makes of `called`, where it returns.
    pub(super) fn answered(
        &self,
        called: JsExpression<'a>,
        answer: Answer,
    ) -> Option<JsExpression<'a>> {
        let js = &self.js;
        Some(match answer {
            Answer::Itself => called,
            Answer::Not => js.not(called),
            Answer::Never => {
                self.push(js.expr_stmt(called));
                self.push(js.throw_stmt(js.construct(
                    js.ident("TypeError"),
                    [js.string("an impl's own map gave back a Map")],
                )));
                return None;
            }
            Answer::OneOf(orderings) => {
                let ordering = self.temp("ordering");
                self.push(js.let_decl(&ordering, None, Some(called), true));
                orderings
                    .iter()
                    .map(|name| {
                        js.binary(
                            js.ident(&ordering),
                            BinaryOperator::StrictEquality,
                            js.string(name),
                        )
                    })
                    .reduce(|either, or| js.logical(either, LogicalOperator::Or, or))
                    .unwrap_or_else(|| js.bool(false))
            }
        })
    }

    /// The call of the impl's own `map`, `own`, of the closure the default makes of the call's,
    /// with the glue of what it maps to and of the closure.
    pub(super) fn mapping_call(
        &self,
        own: &str,
        site: Site<'_>,
        mapped: Mapped,
        at: JsExpression<'a>,
    ) -> JsExpression<'a> {
        let Site {
            provided,
            arguments,
            span,
        } = site;
        let js = &self.js;
        let operands: Vec<&Expression> = arguments.iter().collect();
        let mut values = self.operands(&operands).into_iter();
        let receiver = values.next().unwrap_or_else(|| js.undefined());
        // A value of the program's that implements the function trait is called, and handed on,
        // as the function made of it.
        let closure = match (values.next(), arguments.get(1)) {
            (Some(closure), Some(argument)) => {
                self.program_callable(closure, &argument.ty, &provided.arguments.proofs, span)
            }
            (Some(closure), None) => closure,
            (None, _) => js.undefined(),
        };
        let types = &provided.arguments.type_arguments;
        let item = Type::Projection {
            trait_ref: Box::new(provided.receiver.trait_ref.clone()),
            associated: AssociatedTypeId::Std(StdAssociatedType::Item),
        };
        let (handed, mapped_to, closure_ty) = match mapped {
            Mapped::Keyed => {
                let key = self.temp("key");
                self.push(js.let_decl(&key, None, Some(closure), true));
                let item_param = JsParam {
                    name: "item".to_owned(),
                    ty: Some(js.ty_never()),
                    optional: false,
                };
                let keyed = js.arrow_expr(
                    vec![item_param],
                    js.array([
                        js.call(js.ident(&key), [js.ident("item")]),
                        js.ident("item"),
                    ]),
                );
                let keyed_to = types
                    .get(1)
                    .map(|key_ty| Type::Tuple(Tys::new(vec![key_ty.clone(), item.clone()])));
                (keyed, keyed_to, types.get(2))
            }
            Mapped::Itself => (closure, types.get(2).cloned(), types.get(1)),
        };
        let glue = vec![
            mapped_to.as_ref().and_then(|ty| self.drop_function(ty)),
            closure_ty.and_then(|ty| self.drop_function(ty)),
        ];
        let mut called = vec![receiver, handed];
        called.push(at);
        called.extend(self.trailing_optional(glue));
        js.call(js.ident(own), called)
    }

    /// The call of the impl's own `own` of `link`, which takes the call's arguments and the
    /// comparison `comparison` the default makes: the record of each bound `link` declares is
    /// the call's of the same trait, and the comparison, a closure of the standard library's,
    /// has no glue.
    pub(super) fn comparing_call(
        &self,
        own: &str,
        site: Site<'_>,
        link: &ProvidedLink,
        comparison: Comparison,
        at: JsExpression<'a>,
    ) -> JsExpression<'a> {
        let Site {
            provided,
            arguments,
            span,
        } = site;
        let js = &self.js;
        let operands: Vec<&Expression> = arguments.iter().collect();
        let mut values = self.operands(&operands);
        let handed = &provided.arguments;
        let record_of = |trait_id: TraitId| {
            handed
                .proofs
                .iter()
                .find(|proof| proof.trait_ref.trait_id == trait_id)
                .and_then(|proof| self.trait_record(proof, span))
        };
        let compared = record_of(TraitId::Std(comparison.trait_id()))
            .unwrap_or_else(|| self.rejected(span, "rydshift: a comparison without its record"));
        values.push(self.comparison(compared, comparison));
        values.extend(
            link.declared
                .bounds
                .iter()
                .filter(|bound| runtime_dictionary(bound.trait_id) && bound.mentions_parameters())
                .map(|bound| {
                    record_of(bound.trait_id).unwrap_or_else(|| {
                        self.rejected(span, "rydshift: a provided method's bound without a record")
                    })
                }),
        );
        values.push(at);
        // The method's first own type parameter is the call's; the comparison it takes after it
        // holds nothing to drop.
        let mut glue = Vec::new();
        for (position, param) in link
            .declared
            .params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .enumerate()
        {
            if param.may_need_drop {
                glue.push(match (position, handed.type_arguments.get(1)) {
                    (0, Some(argument)) => self.drop_function(argument),
                    (_, _) => None,
                });
            }
        }
        values.extend(self.trailing_optional(glue));
        js.call(js.ident(own), values)
    }

    /// The closure the default hands to compare two items by `record`.
    pub(super) fn comparison(
        &self,
        record: JsExpression<'a>,
        comparison: Comparison,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let held = self.temp("compared");
        self.push(js.let_decl(&held, None, Some(record), true));
        let param = |name: &str| JsParam {
            name: name.to_owned(),
            ty: Some(js.ty_never()),
            optional: false,
        };
        let (left, right) = (js.ident("left"), js.ident("right"));
        let body = match comparison {
            Comparison::Eq => js.call(js.member(js.ident(&held), "eq"), [left, right]),
            Comparison::PartialCmp => {
                js.call(js.member(js.ident(&held), "partialCmp"), [left, right])
            }
            Comparison::Cmp => js.call(js.member(js.ident(&held), "cmp"), [left, right]),
            // `is_sorted_by` hands its comparison borrows of the items.
            Comparison::LessOrEqual => js.call(
                js.member(self.runtime(RuntimeValue::Cmp), "le"),
                [
                    js.ident(&held),
                    js.call(self.runtime(RuntimeValue::Deref), [left]),
                    js.call(self.runtime(RuntimeValue::Deref), [right]),
                ],
            ),
        };
        js.arrow_expr(vec![param("left"), param("right")], body)
    }
}
