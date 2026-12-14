//! A generic island function as generated code has it: its slots' records are bound as
//! any generic function's are, and the call hands the island, beside its arguments, the entry of
//! each value of the program's it holds through a proxy, and the program's implementation of
//! each method a proxy forwards (`docs/whitepaper/generic-islands.md`, `island/proxies.ts`).

use oxc_ast::ast::{Expression as JsExpression, Statement};
use rydshift_ir::generics::Generics;
use rydshift_ir::island::classification::crossing::{Access, Borrowed};
use rydshift_ir::island::classification::proxies::{Answered, Handed, Receiver};
use rydshift_ir::island::home::{Island, Proxied, ProxiedMethod};
use rydshift_ir::item::Function;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use super::super::TsCodegen;
use super::super::js::{Function as JsFunction, Param as JsParam};
use super::super::names::value_case;
use super::super::runtime::RuntimeValue;
use super::super::runtime::island::IslandMember;
use super::super::runtime::island_codecs::CodecMethod;
use super::super::runtime::javascript::ReferenceField;
use super::wire::untyped;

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
        (export, proxied): (&str, &'ir Proxied),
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
        match self.fixed_bounds(function, proxied) {
            Some(bounds) => {
                self.generic_params_bounded(function, parent, &bounds, &mut params);
                // What the forwarding calls is written within the bounds at the fixed types.
                *self.bounds.borrow_mut() = parent
                    .into_iter()
                    .flat_map(|generics| &generics.bounds)
                    .chain(&bounds)
                    .cloned()
                    .collect();
            }
            None => self.generic_params(function, parent, &mut params),
        }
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
        for (slot, holder) in proxied.slots.iter().zip(&proxies.holders) {
            let made = self.slot_holder(slot, &proxies.proxies);
            body.push(self.js.let_decl(holder, None, Some(made), true));
        }
        let arguments = island
            .params
            .iter()
            .zip(&params)
            .map(|(param, bound)| (&param.ty, bound.name.as_str()));
        let mut call = Vec::new();
        self.bytes_call(
            export,
            &function.output,
            arguments,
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
        JsFunction {
            type_params: self.generic_type_params(function, parent, unresolved.len()),
            params,
            return_type: self.compile_type(&function.output),
            body,
        }
    }

    /// The holder of the values of the slot `slot`: how generated code makes a
    /// mutable reference to one and reads what one refers to, and drops one.
    fn slot_holder(&self, slot: &Type, proxies: &str) -> JsExpression<'a> {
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
        let mut arguments = vec![self.js.ident(proxies), to_reference, from_reference];
        if let Some(dropped) = self.drop_call(slot, self.js.ident(&value)) {
            arguments.push(self.js.arrow(
                vec![untyped(&value)],
                None,
                vec![dropped, self.js.ret(Some(self.js.undefined()))],
            ));
        }
        self.js.call_typed(
            self.island_member(IslandMember::ProxySlot),
            vec![self.compile_type(slot), self.compile_type(&mutable)],
            arguments,
        )
    }

    /// The program's implementation of `method`, as the island calls it: what calls it is
    /// declared into `body`, and what reads its arguments, calls it and writes what it gives is
    /// the function given back.
    fn forwarding(
        &self,
        method: &'ir ProxiedMethod,
        proxies: &CallProxies<'_>,
        span: SpanId,
        body: &mut Vec<Statement<'a>>,
    ) -> JsExpression<'a> {
        let calling = self.names.borrow_mut().fresh("forwarded");
        body.extend(self.collect(|| {
            let closure = self.compile_expr(&method.call);
            self.push(self.js.let_decl(&calling, None, Some(closure), true));
        }));
        let receiver = self.names.borrow_mut().fresh("receiver");
        let input = self.names.borrow_mut().fresh("input");
        let output = self.names.borrow_mut().fresh("output");
        let mut statements = Vec::new();
        let mut arguments = Vec::new();
        // Each formatter the island lent, whose text goes back after the answer.
        let mut formatters = Vec::new();
        // What the first argument is bound to, which a reference given back may be to.
        let mut receiver_name = None;
        for (index, (ty, handed)) in method.inputs.iter().enumerate() {
            let value = match handed {
                Handed::Formatter => self.codec_call(
                    self.island_member(IslandMember::LentFormatter),
                    CodecMethod::Decode,
                    [self.js.ident(&input)],
                ),
                Handed::Proxy { slot, access } => {
                    let Some(holder) = proxies.holders.get(*slot) else {
                        return self.rejected(
                            span,
                            "rydshift: a proxy hands a value of a slot the function does not have",
                        );
                    };
                    // The receiver is the value the island calls the method on; any other is
                    // by the entry it writes.
                    let at = if index == 0 && method.receiver == Receiver::Taken {
                        self.js.ident(&receiver)
                    } else {
                        self.js.ident(&input)
                    };
                    let read = match access {
                        Access::Moved | Access::Copied => IslandMember::ProxyMoved,
                        Access::Shared => IslandMember::ProxyRead,
                        Access::Mutable => IslandMember::ProxyChanged,
                    };
                    self.js
                        .call(self.island_member(read), [self.js.ident(holder), at])
                }
                // An island value is a record of the program's that holds its entry, and a value
                // the island keeps is read as its handle.
                Handed::Encoded | Handed::IslandValue { .. } | Handed::Kept { .. } => self
                    .codec_call(
                        self.wire(ty, span),
                        CodecMethod::Decode,
                        [self.js.ident(&input)],
                    ),
                // What holds a value of a slot reads it moved into the call, or where the
                // island lends it.
                Handed::Given | Handed::Lent => {
                    let member = if *handed == Handed::Given {
                        SLOT_MOVING
                    } else {
                        SLOT_READING
                    };
                    let wire = self.slot_wire(proxies, member, ty, span);
                    self.codec_call(wire, CodecMethod::Decode, [self.js.ident(&input)])
                }
            };
            let name = self.names.borrow_mut().fresh(&format!("argument{index}"));
            if index == 0 {
                receiver_name = Some(name.clone());
            }
            statements.push(self.js.let_decl(&name, None, Some(value), true));
            arguments.push(self.js.ident(&name));
            if *handed == Handed::Formatter {
                formatters.push(name);
            }
        }
        statements.push(self.js.expr_stmt(self.js.call(
            self.island_member(IslandMember::Finish),
            [self.js.ident(&input)],
        )));
        let given = self.js.call(self.js.ident(&calling), arguments);
        let written = match &method.answered {
            // Each value of a slot the answer holds is kept as a new entry, and each island
            // value is the record of its entry.
            Answered::Decoded => self.codec_call(
                self.slot_wire(proxies, SLOT_MOVING, &method.output, span),
                CodecMethod::Encode,
                [self.js.ident(&output), given],
            ),
            Answered::IslandValue { .. } => self.codec_call(
                self.wire(&method.output, span),
                CodecMethod::Encode,
                [self.js.ident(&output), given],
            ),
            Answered::Proxy { slot } => {
                let Some(holder) = proxies.holders.get(*slot) else {
                    return self.rejected(
                        span,
                        "rydshift: a proxy gives back a value of a slot the function does not have",
                    );
                };
                self.js.call(
                    self.island_member(IslandMember::ProxyOwned),
                    [self.js.ident(holder), self.js.ident(&output), given],
                )
            }
            // The receiver is what the reference may be to, where it is the slot's value
            // borrowed as the reference is.
            Answered::Referenced { slot, borrowed } => {
                let Some(holder) = proxies.holders.get(*slot) else {
                    return self.rejected(
                        span,
                        "rydshift: a proxy gives back a value of a slot the function does not have",
                    );
                };
                let wanted = match borrowed {
                    Borrowed::Shared => Access::Shared,
                    Borrowed::Mutable => Access::Mutable,
                };
                let receiver = match (
                    method.receiver,
                    method.inputs.first(),
                    receiver_name.as_ref(),
                ) {
                    (
                        Receiver::Taken,
                        Some((_, Handed::Proxy { slot: at, access })),
                        Some(name),
                    ) if at == slot && *access == wanted => self.js.ident(name),
                    _ => self.js.undefined(),
                };
                let member = match borrowed {
                    Borrowed::Shared => IslandMember::ProxyReferenced,
                    Borrowed::Mutable => IslandMember::ProxyReferencedMutable,
                };
                self.js.call(
                    self.island_member(member),
                    [
                        self.js.ident(holder),
                        self.js.ident(&output),
                        given,
                        receiver,
                    ],
                )
            }
        };
        statements.push(self.js.expr_stmt(written));
        for formatter in &formatters {
            statements.push(self.js.expr_stmt(self.codec_call(
                self.island_member(IslandMember::LentFormatter),
                CodecMethod::Encode,
                [self.js.ident(&output), self.js.ident(formatter)],
            )));
        }
        statements.push(self.js.ret(Some(self.js.undefined())));
        self.js.arrow(
            vec![untyped(&receiver), untyped(&input), untyped(&output)],
            None,
            statements,
        )
    }
}
