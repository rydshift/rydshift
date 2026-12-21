//! A generic island function reached through an export for each instance the program makes of it:
//! its generic arguments pick the instance as it runs, whose arguments and answer cross as the
//! types they are there (`docs/whitepaper/generic-islands.md`).

use oxc_ast::ast::{Expression as JsExpression, Statement};
use rydshift_ir::generics::Generics;
use rydshift_ir::island::home::{Instance, Instances, Island};
use rydshift_ir::item::Function;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::{Function as JsFunction, Param as JsParam};
use super::super::names::value_case;
use super::super::runtime::RuntimeValue;
use super::super::runtime::island::IslandMember;

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    /// The function generated for `function`, a generic one reached at each of `instances`.
    pub(crate) fn instances_binding(
        &self,
        function: &'ir Function,
        parent: Option<&Generics>,
        island: &'ir Island,
        instances: &'ir Instances,
    ) -> JsFunction<'a> {
        let Some(span) = self.symbol_span(function.symbol) else {
            return self.unplaced_binding();
        };
        self.start_body(&instances.body);
        let unresolved = self.enter_generics(
            function,
            parent,
            island
                .params
                .iter()
                .map(|param| &param.ty)
                .chain(std::iter::once(&function.output)),
        );
        let mut params: Vec<JsParam<'a>> = island
            .params
            .iter()
            .map(|param| {
                // The name is taken before the type, which may take names of its own.
                let name = self.names.borrow_mut().fresh(&value_case(&param.name));
                JsParam {
                    name,
                    ty: Some(self.compile_type(&param.ty)),
                    optional: false,
                }
            })
            .collect();
        let names: Vec<String> = params.iter().map(|param| param.name.clone()).collect();
        self.proxied_generic_params(function, parent, island.proxied(), &mut params);
        let mut body = Vec::new();
        for instance in &instances.each {
            let mut condition = None;
            body.extend(self.collect(|| {
                condition = Some(self.compile_expr(&instance.condition));
            }));
            if let Some(condition) = condition {
                let called = self.instance_call(function, island, &names, instance, span);
                body.push(self.js.if_stmt(condition, called, None));
            }
        }
        // Translated code makes no other: what makes one is in an island itself.
        body.push(self.js.ret(Some(
            self.js.call(self.island_member(IslandMember::Unmade), []),
        )));
        JsFunction {
            type_params: self.generic_type_params(function, parent, unresolved.len()),
            params,
            return_type: self.compile_type(&function.output),
            body,
        }
    }

    /// The call of `instance`'s export, each argument of `names` and what it gives written as
    /// the type it is there.
    fn instance_call(
        &self,
        function: &Function,
        island: &Island,
        names: &[String],
        instance: &'ir Instance,
        span: SpanId,
    ) -> Vec<Statement<'a>> {
        let mut statements = Vec::new();
        let mut taken = Vec::new();
        for ((param, ty), name) in island.params.iter().zip(&instance.params).zip(names) {
            if param.ty == *ty {
                taken.push(name.clone());
                continue;
            }
            let own = self.names.borrow_mut().fresh(name);
            let mut value = self.recast(self.js.ident(name), ty);
            // Generic code may hold the place of an object a `&mut` of its type is.
            if self.generic_reference(&param.ty) && self.object_reference(ty) {
                value = self
                    .js
                    .call(self.runtime(RuntimeValue::DerefPlace), [value]);
            }
            statements.push(self.js.let_decl(&own, None, Some(value), true));
            taken.push(own);
        }
        let arguments: Vec<(&Type, &str)> = instance
            .params
            .iter()
            .zip(&taken)
            .map(|(ty, name)| (ty, name.as_str()))
            .collect();
        let mut called = match &instance.proxied {
            Some(proxied) => self.proxied_call(
                (&instance.export, proxied),
                &instance.output,
                &arguments,
                span,
            ),
            None => {
                let mut called = Vec::new();
                self.whole_call(
                    &instance.export,
                    &instance.output,
                    arguments.into_iter(),
                    span,
                    &mut called,
                );
                called
            }
        };
        if instance.output == Type::Unit {
            called.push(self.js.ret(Some(self.js.undefined())));
        }
        if function.output == instance.output {
            statements.extend(called);
            return statements;
        }
        let answered = self.js.call(self.js.arrow(Vec::new(), None, called), []);
        statements.push(self.js.ret(Some(self.recast(answered, &function.output))));
        statements
    }

    /// `value as unknown as ty`: the instance picked is what makes the two one type.
    fn recast(&self, value: JsExpression<'a>, ty: &Type) -> JsExpression<'a> {
        self.js.as_type(
            self.js.as_type(value, self.js.ty_unknown()),
            self.compile_type(ty),
        )
    }
}
