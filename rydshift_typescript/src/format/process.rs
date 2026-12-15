//! A call of a function of `std::process` that runs a child, or of a method of one of its types:
//! the runtime's function of the `Process` namespace, handed the bytes of each text and path it
//! views by `AsRef`, and the stream it takes as the `Stdio` its `Into` makes of it. What it takes
//! by value to view is dropped as it returns.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::descriptors::DescriptorTrait;
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::std_item::process::{ProcessFunction, ProcessType, ProcessViewed};
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::{CallerLocation, SpanId, StdPanicSite};
use rydshift_ir::types::{Type, Tys};

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::trait_records::TraitMethod;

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
        if let Some(site) = function.stream_site() {
            return self.process_stream(function, site, impls, arguments, values, span);
        }
        if function == ProcessFunction::Fchown {
            return self.owner_changed(impls, arguments, output, values, span);
        }
        if function.sets_up_child() {
            return self.rejected(
                span,
                "rydshift: no JavaScript host starts a child with a process group, supplementary groups or a root directory of its own, or runs code in it before its program",
            );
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

    /// `fchown` of the descriptor `values` begin with, lent by the `AsFd` it is bound by, which is
    /// dropped once its owner is changed.
    fn owner_changed(
        &self,
        impls: &[Proof],
        arguments: &[&Expression],
        output: &Type,
        values: Vec<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let as_fd = DescriptorTrait::AsFd;
        let record = impls
            .iter()
            .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Descriptor(as_fd)))
            .and_then(|proof| self.trait_record(proof, span));
        let mut values = values.into_iter();
        let (Some(record), Some(value), Some(argument)) =
            (record, values.next(), arguments.first())
        else {
            return self.rejected(
                span,
                "rydshift: an `fchown` without the `AsFd` it is bound by",
            );
        };
        let mut released = Vec::new();
        let held = if self.needs_drop(&argument.ty) {
            let name = self.spill("owned", value, &argument.ty);
            released.push((name.clone(), argument.ty.clone()));
            js.ident(&name)
        } else {
            value
        };
        let lent = js.call(
            js.member(record, TraitMethod::Descriptor(as_fd).as_str()),
            [held],
        );
        let made = js.call(
            self.runtime_member(
                RuntimeValue::Process,
                ProcessFunction::Fchown.runtime_name(),
            ),
            std::iter::once(lent).chain(values),
        );
        self.closures_released(made, &released, output)
    }

    /// `stdin`, `stdout` or `stderr` of the command and the stream `values` hold: the stream made
    /// a `Stdio` by the `Into` it is bound by, where it is not one.
    fn process_stream(
        &self,
        function: ProcessFunction,
        site: LibrarySite,
        impls: &[Proof],
        arguments: &[&Expression],
        mut values: Vec<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let made = Type::Std(StdType::Process(ProcessType::Stdio), Tys::new(Vec::new()));
        if arguments.get(1).map(|argument| &argument.ty) != Some(&made) {
            let record = impls
                .iter()
                .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Into))
                .and_then(|proof| self.trait_record(proof, span));
            let (Some(record), Some(value)) = (record, values.pop()) else {
                return self.rejected(
                    span,
                    "rydshift: a child's stream without the `Into<Stdio>` it is bound by",
                );
            };
            let mut handed = vec![value];
            handed.extend(
                self.caller_location(CallerLocation::Std(StdPanicSite::Library(site)), span),
            );
            values.push(js.call(js.member(record, TraitMethod::Into.as_str()), handed));
        }
        js.call(
            self.runtime_member(RuntimeValue::Process, function.runtime_name()),
            values,
        )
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
