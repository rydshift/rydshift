//! A generic island function as generated code has it: declared generic as any function of its
//! member is, with the witnesses of its bounds, and its call hands the island, beside its
//! arguments, the entry of each value of the program's it holds through a proxy, and the
//! program's implementation of each method a proxy forwards (`docs/whitepaper/generic-islands.md`,
//! `IslandProxies.swift`).

use rydshift_ir::island::classification::crossing::{Access, Borrowed};
use rydshift_ir::island::classification::proxies::{Answered, Handed, Receiver};
use rydshift_ir::island::home::{Island, Proxied, ProxiedMethod};
use rydshift_ir::item::{Function, Lending};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{island_member, param_name};
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::body::scope::MachineScope;
use crate::items::Member;
use crate::items::inout::member_place;
use crate::runtime::island::IslandMember;
use crate::runtime::thrown::panics;
use crate::runtime::{IslandType, Runtime};
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Literal, Param, Statement,
    Type as SwiftType,
};

/// `&name`.
fn inout(name: Expression) -> Expression {
    Expression::InOut(Box::new(name))
}

/// The proxies of a call of a generic export: the constant they are held by, and the constant of
/// the holder of each slot's values.
pub(in crate::island) struct CallProxies<'p> {
    proxied: &'p Proxied,
    proxies: String,
    holders: Vec<String>,
}

impl CallProxies<'_> {
    /// The holder of the values of the slot `ty` is, where it is one.
    fn holder(&self, ty: &Type) -> Option<&str> {
        let place = self.proxied.slots.iter().position(|slot| slot == ty)?;
        self.holders.get(place).map(String::as_str)
    }

    /// What writes the entry of each slot's implementations into `writer`.
    pub(super) fn types(&self, writer: &str) -> Statement {
        Statement::Expression(island_member(IslandMember::ProxyTypes).call(vec![
            Expression::name(&self.proxies),
            inout(Expression::name(writer)),
        ]))
    }

    /// What hands the island the argument `name`, of type `ty`, into `writer`, where it is a
    /// value of the program's a proxy holds, or a reference to one.
    pub(super) fn argument(&self, ty: &Type, name: &str, writer: &str) -> Option<Statement> {
        let (handed, holder) = match ty {
            Type::Reference { mutable, pointee } => {
                let handed = if *mutable {
                    IslandMember::ProxyMutable
                } else {
                    IslandMember::ProxyShared
                };
                (handed, self.holder(pointee)?)
            }
            _ => (IslandMember::ProxyOwned, self.holder(ty)?),
        };
        Some(Statement::Expression(island_member(handed).call(vec![
            Expression::name(holder),
            inout(Expression::name(writer)),
            Expression::name(name),
        ])))
    }

    /// What reads from `reader` a value of `ty` the island gives back, where a proxy holds it.
    pub(super) fn moved(&self, ty: &Type, reader: &str) -> Option<Expression> {
        let holder = self.holder(ty)?;
        Some(
            island_member(IslandMember::ProxyMoved)
                .call(vec![
                    Expression::name(holder),
                    inout(Expression::name(reader)),
                ])
                .tried(),
        )
    }
}

/// The member of a slot's holder that is the codec of its values moved, or lent.
pub(super) const SLOT_MOVING: &str = "moving";
pub(super) const SLOT_READING: &str = "reading";

impl<'ir> SwiftCodegen<'ir> {
    /// The codec of `ty` in a call of an export, each value of a slot it holds, where the call
    /// has `proxies`, crossing by its holder's codec `member`.
    pub(super) fn call_codec(
        &self,
        proxies: Option<&CallProxies<'_>>,
        member: &'static str,
        ty: &Type,
        place: SpanId,
    ) -> Option<Expression> {
        match proxies {
            Some(proxies) => self.slot_codec(proxies, member, ty, place),
            None => self.island_codec(ty, place),
        }
    }

    /// The codec of `ty`, each value of a slot it holds crossing by its holder's codec
    /// `member`.
    fn slot_codec(
        &self,
        proxies: &CallProxies<'_>,
        member: &'static str,
        ty: &Type,
        place: SpanId,
    ) -> Option<Expression> {
        *self.slot_codecs.borrow_mut() = proxies
            .proxied
            .slots
            .iter()
            .zip(&proxies.holders)
            .map(|(slot, holder)| (slot.clone(), holder.clone(), member))
            .collect();
        let codec = self.island_codec(ty, place);
        self.slot_codecs.borrow_mut().clear();
        codec
    }

    /// The function generated for `function`, a member of `member`, a generic one reached through
    /// an export at the proxies `proxied` describes.
    pub(crate) fn proxied_binding(
        &self,
        function: &'ir Function,
        member: Member<'ir>,
        island: &'ir Island,
        proxied: &'ir Proxied,
    ) -> Option<Declaration> {
        let Some(place) = self.symbol_span(function.symbol) else {
            self.error_unplaced("rydshift: a function with no place in the source");
            return None;
        };
        let Some(rust_name) = self
            .context
            .index
            .item_name(self.context.krate, function.symbol)
        else {
            self.error_unplaced("rydshift: a function the symbol table does not name");
            return None;
        };
        self.import_island()?;
        let (mut signature, mut lowering) =
            self.member_signature(function, member, rust_name, place, &proxied.body)?;
        let mut params = Vec::new();
        let mut arguments = Vec::new();
        for (index, param) in island.params.iter().enumerate() {
            let bound = lowering.fresh(&param_name(&param.name, index));
            let passed = member_place(self.context, function, index)
                .filter(|pointee| !self.kept_elements(pointee));
            params.push(Param {
                escaping: true,
                label: None,
                name: bound.clone(),
                ty: match passed {
                    Some(pointee) => self.swift_inout_type(pointee, Some(place))?,
                    None => self.swift_type(&param.ty, Some(place))?,
                },
                inout: passed.is_some(),
            });
            let lending = if passed.is_some() {
                Lending::Passed
            } else {
                Lending::Kept
            };
            arguments.push((&param.ty, bound, lending));
        }
        self.trailing_params(function, member, &mut signature, &mut params);
        lowering.set_machine_scope(MachineScope {
            generics: signature.witnesses.generics.clone(),
            requirements: signature.witnesses.requirements.clone(),
            inputs: params.clone(),
            conforming: match member {
                Member::TraitDefault(trait_item) => Some(self.default_scope(trait_item)?),
                Member::Module
                | Member::Inherent(_)
                | Member::Platform(_)
                | Member::TraitImpl { .. } => None,
            },
        });
        let proxies = CallProxies {
            proxied,
            proxies: lowering.fresh("proxies"),
            holders: proxied
                .slots
                .iter()
                .map(|_| lowering.fresh("held"))
                .collect(),
        };
        let mut body = vec![Statement::Let {
            name: proxies.proxies.clone(),
            ty: None,
            value: Some(island_member(IslandMember::Proxies).call(Vec::new())),
        }];
        for (slot, holder) in proxied.slots.iter().zip(&proxies.holders) {
            let made = self.slot_holder(slot, &proxies.proxies, place)?;
            body.push(Statement::Let {
                name: holder.clone(),
                ty: None,
                value: Some(made),
            });
        }
        // Each method is bound to a `let` of its type before the array names it: Swift 6.4
        // crashes lowering a typed-throws closure written inside an array literal.
        let mut methods = Vec::new();
        for method in &proxied.methods {
            let forwarding =
                self.proxy_forwarding(&mut lowering, method, &proxies, place, &mut body)?;
            let name = lowering.fresh("method");
            body.push(Statement::Let {
                name: name.clone(),
                ty: Some(Runtime::Island(IslandType::ProxyMethod).ty(Vec::new())),
                value: Some(forwarding),
            });
            methods.push(Expression::name(&name));
        }
        body.push(Statement::Expression(
            island_member(IslandMember::ProxyMethods).call(vec![
                Expression::name(&proxies.proxies),
                Expression::Array(methods),
            ]),
        ));
        // What the island borrowed ends with the call, however it ends.
        body.push(Statement::Defer(vec![Statement::Expression(
            island_member(IslandMember::ProxiesEnd).call(vec![Expression::name(&proxies.proxies)]),
        )]));
        body.extend(self.bytes_call(
            function,
            island,
            &arguments,
            &mut lowering,
            place,
            Some(&proxies),
        )?);
        Some(Declaration::Function(SwiftFunction {
            name: signature.name,
            is_static: true,
            generics: signature.witnesses.generics,
            params,
            throws: Some(panics()),
            output: self.swift_type(&function.output, Some(place))?,
            requirements: signature.witnesses.requirements,
            body: Some(body),
        }))
    }

    /// The holder of the values of the slot `slot`, which drops one by its glue.
    fn slot_holder(&self, slot: &Type, proxies: &str, place: SpanId) -> Option<Expression> {
        let dropped = if self.has_glue(slot, place)? {
            self.dropping_closure(slot, place)?
        } else {
            Expression::Literal(Literal::Nil)
        };
        Some(island_member(IslandMember::ProxySlot).call(vec![
            Expression::name(proxies),
            Expression::Metatype(self.swift_type(slot, Some(place))?),
            dropped,
        ]))
    }

    /// The program's implementation of `method`, as the island calls it: what calls it is
    /// declared into `body`, and what reads its arguments, calls it and writes what it gives is
    /// the closure given back.
    fn proxy_forwarding(
        &self,
        lowering: &mut Lowering<'ir, '_>,
        method: &'ir ProxiedMethod,
        proxies: &CallProxies<'_>,
        place: SpanId,
        body: &mut Vec<Statement>,
    ) -> Option<Expression> {
        let calling = lowering.fresh("forwarded");
        let closure = lowering.value(&method.call, body)?;
        body.push(Statement::Let {
            name: calling.clone(),
            ty: None,
            value: Some(closure),
        });
        let receiver = lowering.fresh("receiver");
        let call = lowering.fresh("call");
        let input = || Expression::name(&call).member("input");
        let mut statements = Vec::new();
        let mut arguments = Vec::new();
        // Each formatter the island lent, whose text goes back after the answer.
        let mut formatters = Vec::new();
        // What the first argument is bound to, which a reference given back may be to.
        let mut receiver_name = None;
        for (index, (ty, handed)) in method.inputs.iter().enumerate() {
            let value = match handed {
                Handed::Formatter => island_member(IslandMember::LentFormatter)
                    .member(IslandMember::Decode.as_str())
                    .call(vec![inout(input())])
                    .tried(),
                Handed::Proxy { slot, access } => {
                    let Some(holder) = proxies.holders.get(*slot) else {
                        self.error(
                            place,
                            "rydshift: a proxy hands a value of a slot the function does not have",
                        );
                        return None;
                    };
                    let read = island_member(match access {
                        Access::Moved | Access::Copied => IslandMember::ProxyMoved,
                        Access::Shared => IslandMember::ProxyRead,
                        Access::Mutable => IslandMember::ProxyChanged,
                    });
                    // The receiver is the value the island calls the method on; any other is
                    // by the entry it writes.
                    if index == 0 && method.receiver == Receiver::Taken {
                        read.call(vec![Expression::name(holder), Expression::name(&receiver)])
                    } else {
                        read.call(vec![Expression::name(holder), inout(input())])
                            .tried()
                    }
                }
                // An island value is a record of the program's that holds its entry, and a value
                // the island keeps is read as its handle.
                Handed::Encoded | Handed::IslandValue { .. } | Handed::Kept { .. } => self
                    .island_codec(ty, place)?
                    .member(IslandMember::Decode.as_str())
                    .call(vec![inout(input())])
                    .tried(),
                // What holds a value of a slot reads it moved into the call, or where the
                // island lends it.
                Handed::Given | Handed::Lent => {
                    let member = if *handed == Handed::Given {
                        SLOT_MOVING
                    } else {
                        SLOT_READING
                    };
                    self.slot_codec(proxies, member, ty, place)?
                        .member(IslandMember::Decode.as_str())
                        .call(vec![inout(input())])
                        .tried()
                }
            };
            let name = lowering.fresh(&format!("argument{index}"));
            if index == 0 {
                receiver_name = Some(name.clone());
            }
            statements.push(Statement::Let {
                name: name.clone(),
                ty: None,
                value: Some(value),
            });
            arguments.push(Expression::Name(name.clone()));
            if *handed == Handed::Formatter {
                formatters.push(name);
            }
        }
        statements.push(Statement::Expression(
            input()
                .member(IslandMember::Finish.as_str())
                .call(Vec::new())
                .tried(),
        ));
        let given = Expression::Name(calling).call(arguments).tried();
        let output = inout(Expression::name(&call).member("output"));
        let written =
            match &method.answered {
                // Each value of a slot the answer holds is kept as a new entry, and each island
                // value is the record of its entry.
                Answered::Decoded => self
                    .slot_codec(proxies, SLOT_MOVING, &method.output, place)?
                    .member(IslandMember::Encode.as_str())
                    .call(vec![given, output])
                    .tried(),
                Answered::IslandValue { .. } => self
                    .island_codec(&method.output, place)?
                    .member(IslandMember::Encode.as_str())
                    .call(vec![given, output])
                    .tried(),
                Answered::Proxy { slot } => {
                    let Some(holder) = proxies.holders.get(*slot) else {
                        self.error(
                        place,
                        "rydshift: a proxy gives back a value of a slot the function does not have",
                    );
                        return None;
                    };
                    island_member(IslandMember::ProxyOwned).call(vec![
                        Expression::name(holder),
                        output,
                        given,
                    ])
                }
                // The receiver is what the reference may be to, where it is the slot's value
                // borrowed as the reference is.
                Answered::Referenced { slot, borrowed } => {
                    let Some(holder) = proxies.holders.get(*slot) else {
                        self.error(
                        place,
                        "rydshift: a proxy gives back a value of a slot the function does not have",
                    );
                        return None;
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
                        ) if at == slot && *access == wanted => Expression::name(name),
                        _ => Expression::Literal(Literal::Nil),
                    };
                    // A mutable reference has no identity to tell the receiver by.
                    match borrowed {
                        Borrowed::Shared => island_member(IslandMember::ProxyReferenced)
                            .call(vec![Expression::name(holder), output, given, receiver]),
                        Borrowed::Mutable => island_member(IslandMember::ProxyReferencedMutable)
                            .call(vec![Expression::name(holder), output, given]),
                    }
                }
            };
        statements.push(Statement::Expression(written));
        for formatter in formatters {
            statements.push(Statement::Expression(
                island_member(IslandMember::LentFormatter)
                    .member(IslandMember::Encode.as_str())
                    .call(vec![
                        Expression::Name(formatter),
                        inout(Expression::name(&call).member("output")),
                    ])
                    .tried(),
            ));
        }
        Some(Expression::Closure {
            params: vec![
                (receiver, SwiftType::named("Swift", &["UInt64"])),
                (call, Runtime::Island(IslandType::ProxyCall).ty(Vec::new())),
            ],
            throws: Some(panics()),
            output: SwiftType::unit(),
            body: statements,
        })
    }
}
