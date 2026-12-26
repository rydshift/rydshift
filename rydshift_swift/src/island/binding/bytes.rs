//! A binding whose values cross as bytes, each written and read by the codec of its type.

use rydshift_ir::island::classification::crossing::LentValues;
use rydshift_ir::island::home::{IslandExport, LentText};
use rydshift_ir::item::Lending;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::wire::{decoded, encoded, inout};
use super::layouts::lent_layouts;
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
        // An answer that refers into what was lent to change is found among the places of each
        // parameter.
        let placing = self.lends_to_change(output);
        let mut lent_places = Vec::new();
        // Each argument is written in the order the export reads them.
        let mut chunks = Vec::new();
        for ((ty, name, lending), position) in arguments.iter().zip(0_u32..) {
            let mut chunk = Vec::new();
            if let Some(handed) = proxies.and_then(|proxies| proxies.argument(ty, name, &writer)) {
                chunk.push(handed);
                if placing {
                    lent_places.push(Expression::Array(Vec::new()));
                }
                chunks.push(Some(chunk));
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
                chunk.push(Statement::Local(read_back(
                    &back,
                    &changed,
                    std::mem::take(&mut lent.back),
                )));
                chunk.push(Statement::Expression(
                    island_member(IslandMember::GoesHome).call(vec![
                        self.island_entries(),
                        inout(&writer),
                        Expression::Name(back),
                    ]),
                ));
            }
            let nested =
                !matches!(ty, Type::Reference { mutable: true, .. }) && self.lends_to_change(ty);
            // What it lends to change inside another type goes home under a number of its own.
            let home = (nested && export.goes_home.contains(&position)).then(|| {
                let home = names.fresh("home");
                chunk.push(Statement::Let {
                    name: home.clone(),
                    ty: None,
                    value: Some(
                        island_member(IslandMember::HomeNamed)
                            .call(vec![self.island_entries(), inout(&writer)]),
                    ),
                });
                home
            });
            chunk.push(encoded(lent.codec, lent.value, &writer));
            if placing {
                let (kept, places) =
                    self.kept_places(&writer, (ty, name, *lending), names, place)?;
                chunk.extend(kept);
                lent_places.push(Expression::Name(places));
            }
            if nested {
                let taken = Expression::name(&writer)
                    .member(IslandMember::Changes.as_str())
                    .call(Vec::new());
                if let Some(home) = home {
                    chunk.push(Statement::Expression(
                        island_member(IslandMember::ChangesGoHome).call(vec![
                            self.island_entries(),
                            Expression::Name(home),
                            taken,
                        ]),
                    ));
                } else {
                    let places = names.fresh("places");
                    chunk.push(Statement::Let {
                        name: places.clone(),
                        ty: None,
                        value: Some(taken),
                    });
                    written_back.push(Statement::Expression(
                        Expression::Name(places)
                            .member(IslandMember::ReadChanges.as_str())
                            .call(vec![inout(&changed)])
                            .tried(),
                    ));
                }
            }
            written_back.extend(lent.back);
            chunks.push(Some(chunk));
        }
        for position in export.order.positions(chunks.len()) {
            if let Some(chunk) = chunks.get_mut(position).and_then(Option::take) {
                written.extend(chunk);
            }
        }
        let begin = match export.lent_text {
            LentText::Copied => IslandMember::Begin,
            LentText::GivenBack | LentText::Placed => IslandMember::BeginPlacing,
        };
        let begun = island_member(begin).call(Vec::new());
        let begun = Some(match export.lent_values {
            LentValues::Copied => begun,
            LentValues::Placed => island_member(IslandMember::GivingLentValues)
                .call(vec![begun, lent_layouts(&export.lent_layouts)]),
        });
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
        let answer_lent = placing.then(|| {
            let lent = names.fresh("lent");
            // The places of each parameter, none where it lends nothing to change.
            let array = |element: SwiftType| SwiftType::Named {
                path: vec!["Swift".to_owned(), "Array".to_owned()],
                arguments: vec![element],
            };
            body.push(Statement::Let {
                name: lent.clone(),
                ty: Some(array(array(
                    Runtime::Island(IslandType::Place).ty(Vec::new()),
                ))),
                value: Some(Expression::Array(lent_places)),
            });
            lent
        });
        let mut sent = vec![
            self.island_entries(),
            Expression::name(&writer),
            export_call(&export.name),
        ];
        let send = if written_back.is_empty() {
            IslandMember::Send
        } else {
            let receive = names.fresh("receive");
            body.push(Statement::Local(read_back(
                &receive,
                &changed,
                written_back,
            )));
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
        let outer_lent = self.answer_lent.replace(answer_lent);
        let read = match proxies.and_then(|proxies| proxies.moved(output, &reader)) {
            Some(moved) => Some(moved),
            None => self
                .call_codec(proxies, SLOT_MOVING, output, place)
                .map(|codec| decoded(codec, &reader)),
        };
        self.answer_lent.replace(outer_lent);
        body.push(Statement::Let {
            name: value.clone(),
            ty: Some(self.swift_type(output, Some(place))?),
            value: Some(read?),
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

/// The local function `name`, which reads what was lent to change back from its reader `changed`.
fn read_back(name: &str, changed: &str, body: Vec<Statement>) -> SwiftFunction {
    SwiftFunction {
        name: name.to_owned(),
        is_static: false,
        generics: Vec::new(),
        params: vec![Param {
            escaping: true,
            label: None,
            name: changed.to_owned(),
            ty: Runtime::Island(IslandType::Reader).ty(Vec::new()),
            inout: true,
        }],
        throws: Some(panics()),
        output: SwiftType::unit(),
        requirements: Vec::new(),
        body: Some(body),
    }
}
