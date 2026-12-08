//! A call of a function of `std::process` that runs a child, or of a method of one of its types:
//! the runtime's function of the `Process` namespace, handed the bytes of each text and path it
//! views by `AsRef`, and the stream it takes as the `Stdio` it is. What it takes by value to view
//! is dropped as it returns.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::std_item::process::{ProcessFunction, ProcessType, ProcessViewed};
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Type, Tys};

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;

/// Whether `proof` is of `AsRef` of what `viewed` names.
fn views_as(proof: &Proof, viewed: ProcessViewed) -> bool {
    proof.trait_ref.trait_id == TraitId::Std(StdTrait::View(ViewTrait::AsRef))
        && match (viewed, proof.trait_ref.types().next()) {
            (ProcessViewed::OsStr, Some(Type::Std(StdType::Path(PathType::OsStr), _)))
            | (ProcessViewed::Path, Some(Type::Std(StdType::Path(PathType::Path), _))) => true,
            (ProcessViewed::OsStr | ProcessViewed::Path, _) => false,
        }
}

/// Whether `proof` is of `AsRef` of what `viewed` names, for `ty`.
fn views(proof: &Proof, ty: &Type, viewed: ProcessViewed) -> bool {
    proof.trait_ref.self_ty == *ty && views_as(proof, viewed)
}

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn process_call(
        &self,
        function: ProcessFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        output: &Type,
        mut values: Vec<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        if function.takes_iterator() {
            return self.process_iterated(function, impls, values, span);
        }
        if function.takes_stream() {
            // A stream made of anything but a `Stdio` holds a descriptor the command would own.
            let streamed = arguments.get(1).map(|argument| &argument.ty);
            if streamed
                != Some(&Type::Std(
                    StdType::Process(ProcessType::Stdio),
                    Tys::new(Vec::new()),
                ))
            {
                return self.rejected(
                    span,
                    "rydshift: a child's stream made of anything but a `Stdio`",
                );
            }
        }
        let first = usize::from(function.has_receiver());
        let mut released = Vec::new();
        for ((argument, value), viewed) in arguments
            .iter()
            .zip(values.iter_mut())
            .skip(first)
            .zip(function.viewed().iter().copied())
        {
            let Some(proof) = impls
                .iter()
                .find(|proof| views(proof, &argument.ty, viewed))
            else {
                return self.rejected(
                    span,
                    "rydshift: a process function without the `AsRef` it views its operand by",
                );
            };
            let made = std::mem::replace(value, js.undefined());
            let held = if self.needs_drop(&argument.ty) {
                let name = self.spill("viewed", made, &argument.ty);
                released.push((name.clone(), argument.ty.clone()));
                js.ident(&name)
            } else {
                made
            };
            *value = self.view_of(held, ViewTrait::AsRef, proof, span);
        }
        let made = js.call(
            self.runtime_member(RuntimeValue::Process, function.runtime_name()),
            values,
        );
        self.closures_released(made, &released, output)
    }

    /// `args` and `envs` of the command and the iterator `values` begin with: each item viewed
    /// by the `AsRef` each part of it is bound by, an argument or a name and its value, and
    /// dropped by its glue once read.
    fn process_iterated(
        &self,
        function: ProcessFunction,
        impls: &[Proof],
        values: Vec<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let iterated = impls
            .iter()
            .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::IntoIterator));
        // The bounds are in the order the function declares them: the argument's, or the
        // name's and then the value's.
        let mut viewing = impls
            .iter()
            .filter(|proof| views_as(proof, ProcessViewed::OsStr));
        let mut values = values.into_iter();
        let (Some(iterated), Some(command), Some(items)) = (iterated, values.next(), values.next())
        else {
            return self.rejected(
                span,
                "rydshift: a command's `args` or `envs` without its iterator or the views of its items",
            );
        };
        let Some(items) = self.iterated_value(items, iterated, &[], span) else {
            return js.undefined();
        };
        let item = self.temp("item");
        let (item_type, viewed) = if function == ProcessFunction::CommandEnvs {
            let (Some(name), Some(value)) = (viewing.next(), viewing.next()) else {
                return self.rejected(
                        span,
                        "rydshift: a command's `args` or `envs` without its iterator or the views of its items",
                    );
            };
            let pair = Type::Tuple(Tys::new(vec![
                name.trait_ref.self_ty.clone(),
                value.trait_ref.self_ty.clone(),
            ]));
            let viewed = js.array([
                self.view_of(
                    js.index(js.ident(&item), js.number(0.0)),
                    ViewTrait::AsRef,
                    name,
                    span,
                ),
                self.view_of(
                    js.index(js.ident(&item), js.number(1.0)),
                    ViewTrait::AsRef,
                    value,
                    span,
                ),
            ]);
            (pair, viewed)
        } else {
            let Some(view) = viewing.next() else {
                return self.rejected(
                        span,
                        "rydshift: a command's `args` or `envs` without its iterator or the views of its items",
                    );
            };
            let viewed = self.view_of(js.ident(&item), ViewTrait::AsRef, view, span);
            (view.trait_ref.self_ty.clone(), viewed)
        };
        let viewer = js.arrow_expr(
            vec![JsParam {
                name: item,
                ty: Some(self.compile_type(&item_type)),
                optional: false,
            }],
            viewed,
        );
        let mut handed = vec![command, items, viewer];
        handed.extend(self.drop_function(&item_type));
        js.call(
            self.runtime_member(RuntimeValue::Process, function.runtime_name()),
            handed,
        )
    }
}
