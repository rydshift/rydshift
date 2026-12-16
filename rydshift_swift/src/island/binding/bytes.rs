//! A binding whose values cross as bytes, each written and read by the codec of its type.

use rydshift_ir::island::home::IslandExport;
use rydshift_ir::item::Lending;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::wire::{decoded, encoded, inout};
use super::lent::Call;
use super::proxied::{CallProxies, SLOT_MOVING};
use super::{FreshNames, export_call, island_member};
use crate::SwiftCodegen;
use crate::runtime::island::IslandMember;
use crate::runtime::thrown::panics;
use crate::runtime::{IslandType, Runtime};
use crate::swift::{Expression, Function as SwiftFunction, Param, Statement, Type as SwiftType};

impl SwiftCodegen<'_> {
    /// A call whose values cross as bytes: each argument is written with the codec of its type,
    /// and the answer read with the codec of the function's. What a parameter that is a mutable
    /// reference borrows is written like any other value, and read back into the place it was
    /// borrowed from however the call ends, before the answer is read, or, where the values the
    /// call gives borrow it, among the news of the island's cells once the last of them is gone.
    pub(super) fn bytes_call(
        &self,
        (export, output): (&IslandExport, &Type),
        arguments: &[(&Type, String, Lending)],
        names: &mut impl FreshNames,
        place: SpanId,
        proxies: Option<&CallProxies<'_>>,
    ) -> Option<Vec<Statement>> {
        let writer = names.fresh("writer");
        let changed = names.fresh("changed");
        let mut written = Vec::new();
        let mut written_back = Vec::new();
        if let Some(proxies) = proxies {
            written.push(proxies.types(&writer));
        }
        for (ty, name, lending) in arguments {
            if let Some(handed) = proxies.and_then(|proxies| proxies.argument(ty, name, &writer)) {
                written.push(handed);
                continue;
            }
            let call = Call {
                changed: &changed,
                place,
                proxies,
            };
            let mut lent = self.lent(ty, name, *lending, names, &call)?;
            // Named first, its changes read back when they go home.
            if export.goes_home.contains(&position) && !lent.back.is_empty() {
                let back = names.fresh("back");
                chunk.push(Statement::Local(read_back(&back, &changed, std::mem::take(&mut lent.back))));
                chunk.push(Statement::Expression(
                    island_member(IslandMember::GoesHome).call(vec![
                        self.island_entries(),
                        inout(&writer),
                        Expression::Name(back),
                    ]),
                ));
            }
            chunk.push(encoded(lent.codec, lent.value, &writer));
            if placing {
                let (kept, places) =
                    self.kept_places(&writer, (ty, name, *lending), names, place)?;
                chunk.extend(kept);
                lent_places.push(Expression::Name(places));
            }
            if !matches!(ty, Type::Reference { mutable: true, .. }) && self.lends_to_change(ty) {
                let places = names.fresh("places");
                written.push(Statement::Let {
                    name: places.clone(),
                    ty: None,
                    value: Some(
                        Expression::name(&writer)
                            .member(IslandMember::Changes.as_str())
                            .call(Vec::new()),
                    ),
                });
                written_back.push(Statement::Expression(
                    Expression::Name(places)
                        .member(IslandMember::ReadChanges.as_str())
                        .call(vec![inout(&changed)])
                        .tried(),
                ));
            }
            written_back.extend(lent.back);
        }
        let begun = Some(island_member(IslandMember::Begin).call(Vec::new()));
        let mut body = vec![if written.is_empty() {
            Statement::Let {
                name: writer.clone(),
                ty: None,
                value: begun,
            }
        } else {
            Statement::Var {
                name: writer.clone(),
                ty: None,
                value: begun,
            }
        }];
        body.extend(written);
        let mut sent = vec![
            self.island_entries(),
            Expression::name(&writer),
            export_call(export),
        ];
        let send = if written_back.is_empty() {
            IslandMember::Send
        } else {
            let receive = names.fresh("receive");
            body.push(Statement::Local(SwiftFunction {
                name: receive.clone(),
                is_static: false,
                generics: Vec::new(),
                params: vec![Param {
                    escaping: true,
                    label: None,
                    name: changed,
                    ty: Runtime::Island(IslandType::Reader).ty(Vec::new()),
                    inout: true,
                }],
                throws: Some(panics()),
                output: SwiftType::unit(),
                requirements: Vec::new(),
                body: Some(written_back),
            }));
            sent.push(Expression::Name(receive));
            IslandMember::SendChanging
        };
        let answered = island_member(send).call(sent).tried();
        let reader = names.fresh("reader");
        let finished = Statement::Expression(
            Expression::name(&reader)
                .member(IslandMember::Finish.as_str())
                .call(Vec::new())
                .tried(),
        );
        if *output == Type::Unit {
            body.push(Statement::Let {
                name: reader,
                ty: None,
                value: Some(answered),
            });
            body.push(finished);
            return Some(body);
        }
        let value = names.fresh("value");
        body.push(Statement::Var {
            name: reader.clone(),
            ty: None,
            value: Some(answered),
        });
        // Nothing is after what never returns.
        if *output == Type::Never {
            let codec = self.call_codec(proxies, SLOT_MOVING, output, place)?;
            body.push(Statement::Return(Some(decoded(codec, &reader))));
            return Some(body);
        }
        // Typed, so an answer of `()` inside an optional is not inferred as one Swift warns of.
        body.push(Statement::Let {
            name: value.clone(),
            ty: Some(self.swift_type(output, Some(place))?),
            value: Some(
                match proxies.and_then(|proxies| proxies.moved(output, &reader)) {
                    Some(moved) => moved,
                    None => decoded(
                        self.call_codec(proxies, SLOT_MOVING, output, place)?,
                        &reader,
                    ),
                },
            ),
        });
        body.push(finished);
        body.push(Statement::Return(Some(Expression::Name(value))));
        Some(body)
    }

    /// Whether a value of `ty` may hold a mutable reference, whose place takes what the island
    /// leaves there.
    fn lends_to_change(&self, ty: &Type) -> bool {
        rydshift_ir::island::shared::holds_mutable_reference(ty, &|symbol| {
            self.context.index.adt(symbol).and_then(|adt| adt.fields())
        })
    }
}
