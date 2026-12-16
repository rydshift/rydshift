//! A generic island function as generated code has it: declared generic as any function of its
//! member is, with the witnesses of its bounds, and its call hands the island, beside its
//! arguments, the entry of each value of the program's it holds through a proxy, and the
//! program's implementation of each method a proxy forwards (`docs/whitepaper/generic-islands.md`,
//! `IslandProxies.swift`).

use rydshift_ir::body::Body;
use rydshift_ir::island::home::{Island, IslandExport, Proxied, SlotCopy};
use rydshift_ir::item::{Function, Lending};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::island_member;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::body::scope::MachineScope;
use crate::items::Member;
use crate::runtime::island::IslandMember;
use crate::runtime::thrown::panics;
use crate::runtime::{IslandType, Runtime};
use crate::swift::{
    Argument, Declaration, Expression, Function as SwiftFunction, Literal, Statement,
};

mod forwarding;

/// `&name`.
fn inout(name: Expression) -> Expression {
    Expression::InOut(Box::new(name))
}

/// The proxies of a call of a generic export: the constant they are held by, and the constant of
/// the holder of each slot's values.
pub(in crate::island) struct CallProxies<'p> {
    proxied: &'p Proxied,
    proxies: String,
    pub(super) holders: Vec<String>,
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
        (export, body, proxied): (&IslandExport, &'ir Body, &'ir Proxied),
    ) -> Option<Declaration> {
        let (place, rust_name) = self.bound_name(function)?;
        self.import_island()?;
        let (mut signature, mut lowering) =
            self.member_signature(function, member, rust_name, place, body)?;
        let (mut params, arguments) =
            self.binding_params(function, island, &mut lowering, place)?;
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
        let body = self.proxied_call(
            &mut lowering,
            (export, proxied),
            &function.output,
            &arguments,
            place,
        )?;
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

    /// The call of `export`, at the proxies `proxied` describes, of `arguments`, which gives an
    /// `output`: the proxies are made, the export called, and the proxies ended however it ends.
    pub(super) fn proxied_call(
        &self,
        lowering: &mut Lowering<'ir, '_>,
        (export, proxied): (&IslandExport, &'ir Proxied),
        output: &Type,
        arguments: &[(&Type, String, Lending)],
        place: SpanId,
    ) -> Option<Vec<Statement>> {
        let (proxies, mut body) = self.made_proxies(lowering, proxied, place)?;
        // What the island borrowed ends with the call, however it ends.
        body.push(Statement::Defer(vec![Statement::Expression(
            island_member(IslandMember::ProxiesEnd).call(vec![Expression::name(&proxies.proxies)]),
        )]));
        body.extend(self.bytes_call(
            (export, output),
            arguments,
            lowering,
            place,
            Some(&proxies),
        )?);
        Some(body)
    }

    /// The statements that make the proxies `proxied` describes, each slot's holder and each
    /// method's forwarding, and the constants that hold them.
    pub(super) fn made_proxies(
        &self,
        lowering: &mut Lowering<'ir, '_>,
        proxied: &'ir Proxied,
        place: SpanId,
    ) -> Option<(CallProxies<'ir>, Vec<Statement>)> {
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
        for (index, (slot, holder)) in proxied.slots.iter().zip(&proxies.holders).enumerate() {
            let copied = proxied.copies.get(index).and_then(Option::as_ref);
            let made = self.slot_holder(slot, copied, &proxies.proxies, place)?;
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
            let forwarding = self.proxy_forwarding(lowering, method, &proxies, place, &mut body)?;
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
        Some((proxies, body))
    }

    /// The holder of the values of the slot `slot`, which drops one by its glue.
    fn slot_holder(
        &self,
        slot: &Type,
        copied: Option<&SlotCopy>,
        proxies: &str,
        place: SpanId,
    ) -> Option<Expression> {
        let dropped = if self.has_glue(slot, place)? {
            self.dropping_closure(slot, place)?
        } else {
            Expression::Literal(Literal::Nil)
        };
        let arguments = vec![
            Expression::name(proxies),
            Expression::Metatype(self.swift_type(slot, Some(place))?),
            dropped,
        ];
        let holder = island_member(IslandMember::ProxySlot);
        Some(match copied {
            None => holder.call(arguments),
            Some(copied) => holder.call_with(
                arguments
                    .into_iter()
                    .map(Argument::unlabelled)
                    .chain([
                        Argument {
                            label: Some("copied".to_owned()),
                            value: Expression::Literal(Literal::Bool(true)),
                        },
                        Argument {
                            label: Some("outlasts".to_owned()),
                            value: Expression::Literal(Literal::Bool(copied.outlasts)),
                        },
                    ])
                    .collect(),
            ),
        })
    }
}
