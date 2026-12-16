//! A trait object in an allocation the program shares with its crate's island, an `Rc<dyn Trait>`
//! or an `Arc<dyn Trait>` (`island/objects.ts`). Each trait object has three functions the driver
//! writes: one makes the object of the island value the program holds an object of the island's
//! as; an island function generic over the object is generated as what makes the holder of the
//! program's objects, which the island holds proxies of; and one calls it at the object.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::body::Body;
use rydshift_ir::generics::Generics;
use rydshift_ir::island::home::{Island, Proxied, SharedObject};
use rydshift_ir::item::Function;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use super::super::TsCodegen;
use super::super::js::{Function as JsFunction, Param as JsParam};
use super::super::runtime::island::IslandMember;
use super::super::runtime::types::RuntimeType;
use super::wire::Crossing;

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    /// The trait object whose holder of the program's objects `function` makes, where it makes
    /// one.
    pub(crate) fn makes_object_holder(&self, function: &Function) -> bool {
        self.krate
            .island_objects
            .iter()
            .any(|object| object.registers == function.symbol)
    }

    /// The codec of the trait object `ty` an `Rc` or an `Arc` that crosses to the island holds.
    pub(super) fn shared_object_wire(&self, ty: &Type, span: SpanId) -> JsExpression<'a> {
        let found = self.krate.island_objects.iter().find_map(|object| {
            let shares = self.index.function(object.shares)?.function;
            let boxed_object = matches!(&shares.output, Type::Std(StdType::Box, arguments)
                if arguments.first() == Some(ty));
            if !boxed_object {
                return None;
            }
            let stand_in = match shares.parameter_type(0)?.into_owned() {
                Type::Std(StdType::Box, arguments) => arguments.into_iter().next()?,
                _ => return None,
            };
            Some((*object, stand_in))
        });
        let Some((SharedObject { shares, holds, .. }, stand_in)) = found else {
            return self.uncrossed(
                span,
                Crossing::Island,
                "a trait object the driver wrote no functions for",
            );
        };
        let made = self.js.call(
            self.island_member(IslandMember::ObjectShares),
            [self.symbol(shares, span), self.symbol(holds, span)],
        );
        self.js.call(
            self.island_member(IslandMember::IslandObject),
            [
                self.island_instance(),
                made,
                self.crossing_wire(&stand_in, Crossing::Island, span),
            ],
        )
    }

    /// The function generated for `function`, which makes a holder of the program's objects of
    /// the trait object its one slot is, and calls nothing: the island reaches each by its entry
    /// in it.
    pub(crate) fn object_holder_binding(
        &self,
        function: &'ir Function,
        parent: Option<&Generics>,
        island: &'ir Island,
        (body, proxied): (&'ir Body, &'ir Proxied),
    ) -> JsFunction<'a> {
        let Some(span) = self.symbol_span(function.symbol) else {
            return self.unplaced_binding();
        };
        self.start_body(body);
        let unresolved = self.enter_generics(
            function,
            parent,
            island
                .params
                .iter()
                .map(|param| &param.ty)
                .chain(std::iter::once(&function.output)),
        );
        let mut params: Vec<JsParam<'a>> = Vec::new();
        self.proxied_generic_params(function, parent, Some(proxied), &mut params);
        let (proxies, mut statements) = self.made_proxies(proxied, span);
        let (Some(slot), Some(holder)) = (proxied.slots.first(), proxies.holders.first()) else {
            self.error(
                span,
                "rydshift: the island function of a shared trait object has no slot; this is a bug in rydshift",
            );
            return self.unplaced_binding();
        };
        statements.push(self.js.ret(Some(self.js.ident(holder))));
        let mutable = Type::Reference {
            mutable: true,
            pointee: Ty::new(slot.clone()),
        };
        JsFunction {
            type_params: self.generic_type_params(function, parent, unresolved.len()),
            params,
            return_type: self.runtime_type_with_arguments(
                RuntimeType::ProxySlot,
                vec![self.compile_type(slot), self.compile_type(&mutable)],
            ),
            body: statements,
        }
    }

    /// The trait object whose holder `function` gives, where it is the program's function that
    /// calls the island function at the object.
    pub(crate) fn holds_object(&self, function: &Function) -> Option<SharedObject> {
        self.krate
            .island_objects
            .iter()
            .find(|object| object.holds == function.symbol)
            .copied()
    }

    /// The function generated for `function`, of `body`, the program's that calls the island
    /// function of `object` at the trait object: the holder that call makes, which the object's
    /// codec makes the holder of the program's objects of it with.
    pub(crate) fn object_holds_binding(
        &self,
        function: &'ir Function,
        object: SharedObject,
        body: &'ir Body,
    ) -> JsFunction<'a> {
        let Some(span) = self.symbol_span(function.symbol) else {
            return self.unplaced_binding();
        };
        let Some((call, trait_object)) = object.holder_call(body) else {
            self.error(
                span,
                "rydshift: the function that holds a shared trait object's objects does not call its island function; this is a bug in rydshift",
            );
            return self.unplaced_binding();
        };
        self.start_body(body);
        let mut holder = None;
        let mut statements = self.collect(|| holder = Some(self.compile_expr(call)));
        statements.extend(holder.map(|holder| self.js.ret(Some(holder))));
        let mutable = Type::Reference {
            mutable: true,
            pointee: Ty::new(trait_object.clone()),
        };
        JsFunction {
            type_params: Vec::new(),
            params: Vec::new(),
            return_type: self.runtime_type_with_arguments(
                RuntimeType::ProxySlot,
                vec![self.compile_type(trait_object), self.compile_type(&mutable)],
            ),
            body: statements,
        }
    }
}
