//! A call of a function of `std::env`: the runtime's function of the `Env` namespace, handed the
//! bytes of each name, value and path it views by `AsRef` as text, and how the program holds its
//! strings where it makes some. What it takes by value to view is dropped as it returns.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::env::EnvFunction;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;

/// Whether `proof` is of `AsRef` of `viewed`.
fn views(proof: &Proof, viewed: &Type) -> bool {
    proof.trait_ref.trait_id == TraitId::Std(StdTrait::View(ViewTrait::AsRef))
        && proof.trait_ref.self_ty == *viewed
}

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn env_call(
        &self,
        function: EnvFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        output: &Type,
        mut values: Vec<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        if function == EnvFunction::JoinPaths {
            return self.joined_paths(impls, values, span);
        }
        let mut released = Vec::new();
        if function.views_operands() {
            for (argument, value) in arguments.iter().zip(values.iter_mut()) {
                // `split_paths` borrows what it views; the others take it by value.
                let viewed = if function == EnvFunction::SplitPaths {
                    argument.ty.peel_references()
                } else {
                    &argument.ty
                };
                let Some(proof) = impls.iter().find(|proof| views(proof, viewed)) else {
                    return self.rejected(
                        span,
                        "rydshift: an environment function without the `AsRef` it views its operand by",
                    );
                };
                let made = std::mem::replace(value, js.undefined());
                let held = if function.takes_values() && self.needs_drop(&argument.ty) {
                    let name = self.spill("viewed", made, &argument.ty);
                    released.push((name.clone(), argument.ty.clone()));
                    js.ident(&name)
                } else {
                    made
                };
                *value = self.view_of(held, ViewTrait::AsRef, proof, span);
            }
        }
        // What makes the program's strings is handed how it holds them.
        if matches!(
            function,
            EnvFunction::Args | EnvFunction::Vars | EnvFunction::Var
        ) {
            let holding = if self.holds_string_objects() {
                "STRING_OBJECTS"
            } else {
                "PLAIN_STRINGS"
            };
            values.push(self.runtime_member(RuntimeValue::Env, holding));
        }
        let made = js.call(
            self.runtime_member(RuntimeValue::Env, function.runtime_name()),
            values,
        );
        self.closures_released(made, &released, output)
    }

    /// `join_paths` of the iterator `values` begin with: each item viewed by the `AsRef` it is
    /// bound by, and dropped by its glue once read.
    fn joined_paths(
        &self,
        impls: &[Proof],
        values: Vec<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let iterated = impls
            .iter()
            .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::IntoIterator));
        let view = impls.iter().find(|proof| {
            proof.trait_ref.trait_id == TraitId::Std(StdTrait::View(ViewTrait::AsRef))
        });
        let (Some(iterated), Some(view), Some(paths)) = (iterated, view, values.into_iter().next())
        else {
            return self.rejected(
                span,
                "rydshift: `join_paths` without the iterator or the view of its items",
            );
        };
        let Some(paths) = self.iterated_value(paths, iterated, &[], span) else {
            return js.undefined();
        };
        let item_type = &view.trait_ref.self_ty;
        let item = self.temp("path");
        let viewed = self.view_of(js.ident(&item), ViewTrait::AsRef, view, span);
        let viewer = js.arrow_expr(
            vec![JsParam {
                name: item,
                ty: Some(self.compile_type(item_type)),
                optional: false,
            }],
            viewed,
        );
        let mut handed = vec![paths, viewer];
        handed.extend(self.drop_function(item_type));
        js.call(
            self.runtime_member(RuntimeValue::Env, EnvFunction::JoinPaths.runtime_name()),
            handed,
        )
    }
}
