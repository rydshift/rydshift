//! A generic island function as generated code has it: its slots' records are bound as
//! any generic function's are, and the call hands the island, beside its arguments, the entry of
//! each value of the program's it holds through a proxy, and the program's implementation of
//! each method a proxy forwards (`docs/whitepaper/generic-islands.md`, `island/proxies.ts`).

use oxc_ast::ast::{Expression as JsExpression, Statement};
use rydshift_ir::body::Body;
use rydshift_ir::generics::Generics;
use rydshift_ir::island::home::{Island, IslandExport, Proxied};
use rydshift_ir::item::Function;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use super::super::TsCodegen;
use super::super::js::{Function as JsFunction, Param as JsParam};
use super::super::names::value_case;
use super::super::runtime::RuntimeValue;
use super::super::runtime::island::IslandMember;
use super::super::runtime::javascript::ReferenceField;
use super::wire::untyped;

mod forwarding;

/// The proxies of a call of a generic export: the local they are held by, and the local of the
/// holder of each slot's values.
pub(super) struct CallProxies<'p> {
    pub(super) proxied: &'p Proxied,
    pub(super) proxies: String,
    pub(super) holders: Vec<String>,
}

impl CallProxies<'_> {
    /// The holder of the values of the slot `ty` is, where it is one.
    pub(super) fn holder(&self, ty: &Type) -> Option<&str> {
        let place = self.proxied.slots.iter().position(|slot| slot == ty)?;
        self.holders.get(place).map(String::as_str)
    }

    /// How a value of `ty` is handed to the island where it is one of the program's a proxy
    /// holds, or a reference to one, and the holder of its slot's values.
    pub(super) fn argument(&self, ty: &Type) -> Option<(IslandMember, &str)> {
        match ty {
            Type::Reference { mutable, pointee } => self.holder(pointee).map(|holder| {
                let handed = if *mutable {
                    IslandMember::ProxyMutable
                } else {
                    IslandMember::ProxyShared
                };
                (handed, holder)
            }),
            _ => self
                .holder(ty)
                .map(|holder| (IslandMember::ProxyOwned, holder)),
        }
    }
}

/// The member of a slot's holder that is the codec of its values moved, or lent.
pub(super) const SLOT_MOVING: &str = "moving";
pub(super) const SLOT_READING: &str = "reading";

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    /// The codec of `ty` in a call of an export, each value of a slot it holds, where the call
    /// has `proxies`, crossing by its holder's codec `member`.
    pub(super) fn call_wire(
        &self,
        proxies: Option<&CallProxies<'_>>,
        member: &'static str,
        ty: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        match proxies {
            Some(proxies) => self.slot_wire(proxies, member, ty, span),
            None => self.wire(ty, span),
        }
    }

    /// The codec of `ty`, each value of a slot it holds crossing by its holder's codec
    /// `member`.
    fn slot_wire(
        &self,
        proxies: &CallProxies<'_>,
        member: &'static str,
        ty: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        *self.slot_codecs.borrow_mut() = proxies
            .proxied
            .slots
            .iter()
            .zip(&proxies.holders)
            .map(|(slot, holder)| (slot.clone(), holder.clone(), member))
            .collect();
        let wire = self.wire(ty, span);
        self.slot_codecs.borrow_mut().clear();
        wire
    }

    /// The function generated for `function`, a generic one reached through an export at the
    /// proxies `proxied` describes.
    pub(crate) fn proxied_binding(
        &self,
        function: &'ir Function,
        parent: Option<&Generics>,
        island: &'ir Island,
        (export, body, proxied): (&IslandExport, &'ir Body, &'ir Proxied),
    ) -> JsFunction<'a> {
        let Some(span) = self.symbol_span(function.symbol) else {
            return self.unplaced_binding();
        };
        self.start_body(&proxied.body);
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
                let name = self.names.borrow_mut().fresh(&value_case(&param.name));
                JsParam {
                    name,
                    ty: Some(self.compile_type(&param.ty)),
                    optional: false,
                }
            })
            .collect();
        self.proxied_generic_params(function, parent, Some(proxied), &mut params);
        let arguments: Vec<(&Type, &str)> = island
            .params
            .iter()
            .zip(&params)
            .map(|(param, bound)| (&param.ty, bound.name.as_str()))
            .collect();
        let body =
            self.proxied_call((export, proxied), &function.output, &arguments, span);
        JsFunction {
            type_params: self.generic_type_params(function, parent, unresolved.len()),
            params,
            return_type: self.compile_type(&function.output),
            body,
        }
    }

    /// The generic parameters of `function`'s binding, where `proxied` is what its proxies
    /// call: within the bounds at the types a bound fixes, where one does.
    pub(super) fn proxied_generic_params(
        &self,
        function: &'ir Function,
        parent: Option<&Generics>,
        proxied: Option<&Proxied>,
        params: &mut Vec<JsParam<'a>>,
    ) {
        match proxied.and_then(|proxied| self.fixed_bounds(function, proxied)) {
            Some(bounds) => {
                self.generic_params_bounded(function, parent, &bounds, params);
                // What the forwarding calls is written within the bounds at the fixed types.
                *self.bounds.borrow_mut() = parent
                    .into_iter()
                    .flat_map(|generics| &generics.bounds)
                    .chain(&bounds)
                    .cloned()
                    .collect();
            }
            None => self.generic_params(function, parent, params),
        }
    }

    /// The call of `export`, at the proxies `proxied` describes, of `arguments`, which gives an
    /// `output`: the proxies are made, the export called, and the proxies ended however it ends.
    pub(super) fn proxied_call(
        &self,
        (export, proxied): (&IslandExport, &'ir Proxied),
        output: &Type,
        arguments: &[(&Type, &str)],
        span: SpanId,
    ) -> Vec<Statement<'a>> {
        let (proxies, mut body) = self.made_proxies(proxied, span);
        let mut call = Vec::new();
        self.bytes_call(
            export,
            output,
            arguments.iter().copied(),
            span,
            &mut call,
            Some(&proxies),
        );
        body.push(self.js.try_finally(
            call,
            vec![self.js.expr_stmt(self.js.call(
                self.island_member(IslandMember::ProxiesEnd),
                [self.js.ident(&proxies.proxies)],
            ))],
        ));
        body
    }

    /// The statements that make the proxies `proxied` describes, each method's forwarding and
    /// each slot's holder, and the locals that hold them.
    pub(super) fn made_proxies(
        &self,
        proxied: &'ir Proxied,
        span: SpanId,
    ) -> (CallProxies<'ir>, Vec<Statement<'a>>) {
        // Each name is taken on its own, as a borrow of the names held for a whole statement
        // would still be held when the next is taken.
        let proxies_name = self.names.borrow_mut().fresh("proxies");
        let holders: Vec<String> = proxied
            .slots
            .iter()
            .map(|_| self.names.borrow_mut().fresh("held"))
            .collect();
        let proxies = CallProxies {
            proxied,
            proxies: proxies_name,
            holders,
        };
        let mut body = Vec::new();
        let methods: Vec<JsExpression<'a>> = proxied
            .methods
            .iter()
            .map(|method| self.forwarding(method, &proxies, span, &mut body))
            .collect();
        body.push(self.js.let_decl(
            &proxies.proxies,
            None,
            Some(self.js.call(
                self.island_member(IslandMember::Proxies),
                [self.island_instance(), self.js.array(methods)],
            )),
            true,
        ));
        for (place, holder) in proxies.holders.iter().enumerate() {
            body.extend(self.collect(|| {
                if let Some(made) = self.slot_holder(proxied, place, &proxies.proxies) {
                    self.push(self.js.let_decl(holder, None, Some(made), true));
                }
            }));
        }
        (proxies, body)
    }

    /// The holder of the values of the slot of `proxied` at `place`: how generated code makes a
    /// mutable reference to one, reads what one refers to, replaces it, drops a value and
    /// copies one.
    fn slot_holder(
        &self,
        proxied: &'ir Proxied,
        place: usize,
        proxies: &str,
    ) -> Option<JsExpression<'a>> {
        let slot = proxied.slots.get(place)?;
        let get = self.names.borrow_mut().fresh("get");
        let set = self.names.borrow_mut().fresh("set");
        let reference = self.names.borrow_mut().fresh("reference");
        let mutable = Type::Reference {
            mutable: true,
            pointee: Ty::new(slot.clone()),
        };
        let (to_reference, from_reference) = if self.reference_is_boxed(slot) {
            // Generic code may hold the value itself or its place.
            let read = if self.generic_reference(&mutable) {
                self.js.call(
                    self.runtime(RuntimeValue::Deref),
                    [self.js.ident(&reference)],
                )
            } else {
                self.js
                    .member(self.js.ident(&reference), ReferenceField::Value.as_str())
            };
            (
                self.js.arrow_expr(
                    vec![untyped(&get), untyped(&set)],
                    self.js.call(
                        self.runtime(RuntimeValue::Ref),
                        [self.js.ident(&get), self.js.ident(&set)],
                    ),
                ),
                self.js.arrow_expr(vec![untyped(&reference)], read),
            )
        } else {
            (
                self.js.arrow_expr(
                    vec![untyped(&get), untyped(&set)],
                    self.js.call(self.js.ident(&get), []),
                ),
                self.js
                    .arrow_expr(vec![untyped(&reference)], self.js.ident(&reference)),
            )
        };
        let value = self.names.borrow_mut().fresh("value");
        let replace = proxied
            .replaces
            .get(place)
            .and_then(Option::as_ref)
            .map_or_else(|| self.js.undefined(), |replace| self.compile_expr(replace));
        let mut arguments = vec![
            self.js.ident(proxies),
            to_reference,
            from_reference,
            replace,
        ];
        let copied = proxied.copies.get(place).and_then(Option::as_ref);
        match self.drop_call(slot, self.js.ident(&value)) {
            Some(dropped) => arguments.push(self.js.arrow(
                vec![untyped(&value)],
                None,
                vec![dropped, self.js.ret(Some(self.js.undefined()))],
            )),
            None if copied.is_some() => arguments.push(self.js.undefined()),
            None => {}
        }
        if let Some(copied) = copied {
            let copy = self.compile_expr(&copied.copy);
            arguments.push(self.js.object(vec![
                ("copy".to_owned(), copy),
                ("outlasts".to_owned(), self.js.bool(copied.outlasts)),
            ]));
        }
        Some(self.js.call_typed(
            self.island_member(IslandMember::ProxySlot),
            vec![self.compile_type(slot), self.compile_type(&mutable)],
            arguments,
        ))
    }
}
