//! The program's implementation of each method a proxy forwards, as the island calls it: it reads
//! its arguments, calls the program's, and writes what that gives and what it left of what the
//! island lent it to change.

use rydshift_ir::expression::ExpressionKind;
use rydshift_ir::island::classification::crossing::{Access, Borrowed};
use rydshift_ir::island::classification::proxies::{
    Answered, Handed, Place, Receiver, ReferenceIn,
};
use rydshift_ir::island::home::ProxiedMethod;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::island_member;
use super::{CallProxies, SLOT_MOVING, SLOT_READING, inout};
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::body::addressed_references::{fixed, unplaced_slice};
use crate::items::recast::recast;
use crate::runtime::island::IslandMember;
use crate::runtime::thrown::panics;
use crate::runtime::{IslandType, Runtime};
use crate::swift::{Expression, Literal, Statement, Type as SwiftType};
use crate::types::mutable_reference_is_object;
use crate::types::passed::WrittenFor;

impl<'ir> SwiftCodegen<'ir> {
    /// The codec of a value of type `ty` that crosses as its value, each reference inside it
    /// too: what a proxy reads and writes, made the program's around it (`held_by_program`).
    fn plain_codec(&self, ty: &Type, place: SpanId) -> Option<Expression> {
        self.written_for(WrittenFor::Values, || self.island_codec(ty, place))
    }

    /// The same, each value of a slot it holds crossing by its holder's codec `member`.
    fn plain_slot_codec(
        &self,
        proxies: &CallProxies<'_>,
        member: &'static str,
        ty: &Type,
        place: SpanId,
    ) -> Option<Expression> {
        self.written_for(WrittenFor::Values, || {
            self.slot_codec(proxies, member, ty, place)
        })
    }

    /// `value`, a `ty` as its codec reads it, as the program holds it: each slice inside it whose
    /// addresses the program reads a window of its elements, which lie where the island says.
    fn held_by_program(&self, value: Expression, ty: &Type, place: SpanId) -> Option<Expression> {
        let own = self.called_by_program(|| self.swift_type(ty, Some(place)))?;
        let plain = self.called_by_program(|| {
            self.written_for(WrittenFor::Values, || self.swift_type(ty, Some(place)))
        })?;
        if own == plain {
            return Some(value);
        }
        let held = recast(value, &plain, &own, &|_, _| false);
        if held.is_none() {
            self.error(
                place,
                "rydshift: a value an island hands a method of the program's that the program holds as nothing it is read as",
            );
        }
        held
    }

    /// What the island lends to change behind a mutable reference of type `ty`, which it moved to
    /// the program for the call: the reference `name` is bound to, made of what the input of
    /// `call` holds, and what writes what is there to its `left` as the call ends.
    fn moved_to_change(
        &self,
        proxies: &CallProxies<'_>,
        ty: &Type,
        (name, call): (&str, &str),
        place: SpanId,
    ) -> Option<(Expression, Expression)> {
        let held = match ty {
            Type::Reference { pointee, .. } => pointee,
            _ => ty,
        };
        let codec = || self.slot_codec(proxies, SLOT_MOVING, held, place);
        let read = codec()?
            .member(IslandMember::Decode.as_str())
            .call(vec![inout(Expression::name(call).member("input"))])
            .tried();
        let holding = |value| Runtime::MutRef.value().call_labelled("holding", value);
        let named = Expression::name(name);
        let (reference, value) = match held {
            Type::Slice(_) => (
                Runtime::MutSlice
                    .value()
                    .call_labelled("slice", holding(read)),
                named.member("shared"),
            ),
            _ if mutable_reference_is_object(held) => (read, named),
            _ => (holding(read), named.member("value")),
        };
        let write = codec()?
            .member(IslandMember::Encode.as_str())
            .call(vec![value, inout(Expression::name(call).member("left"))])
            .tried();
        Some((reference, write))
    }

    /// The program's implementation of `method`, as the island calls it: what calls it is
    /// declared into `body`, and what reads its arguments, calls it and writes what it gives is
    /// the closure given back.
    pub(super) fn proxy_forwarding(
        &self,
        lowering: &mut Lowering<'ir, '_>,
        method: &'ir ProxiedMethod,
        proxies: &CallProxies<'_>,
        place: SpanId,
        body: &mut Vec<Statement>,
    ) -> Option<Expression> {
        let calling = lowering.fresh("forwarded");
        // What the island lends has no place of the program's but where it says it lies.
        if let ExpressionKind::Closure { params, .. } = &method.call.kind {
            for (position, param) in params.iter().enumerate() {
                let placed = method.inputs.get(position).is_some_and(|(_, handed)| {
                    matches!(handed, Handed::Placed | Handed::Addressed { .. })
                });
                if !placed {
                    lowering.taint_addressed(param.local);
                }
            }
        }
        let outer = std::mem::replace(&mut lowering.forwarding, true);
        let closure = self.called_by_program(|| lowering.value(&method.call, body));
        lowering.forwarding = outer;
        let closure = closure?;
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
        // What writes each value the program leaves in a place the island lent it.
        let mut left = Vec::new();
        // What the first argument is bound to, which a reference given back may be to.
        let mut receiver_name = None;
        for (index, (ty, handed)) in method.inputs.iter().enumerate() {
            // Buffers of vectored io are read into views the program is handed, and written back
            // with what each views.
            if *handed == Handed::Changed(Place::IoSlices) {
                let name = lowering.fresh(&format!("argument{index}"));
                statements.push(Statement::Let {
                    name: name.clone(),
                    ty: None,
                    value: Some(
                        Runtime::Island(IslandType::LentIoSlices)
                            .value()
                            .call_labelled("reading", inout(input()))
                            .tried(),
                    ),
                });
                arguments.push(Expression::name(&name).member("views"));
                left.push(Statement::Expression(
                    Expression::name(&name)
                        .member("encode")
                        .call(vec![inout(Expression::name(&call).member("left"))])
                        .tried(),
                ));
                continue;
            }
            if handed.left() {
                let name = lowering.fresh(&format!("argument{index}"));
                let (value, write) = self.moved_to_change(proxies, ty, (&name, &call), place)?;
                statements.push(Statement::Let {
                    name: name.clone(),
                    ty: None,
                    value: Some(value),
                });
                arguments.push(Expression::Name(name));
                left.push(Statement::Expression(write));
                continue;
            }
            let read_where = || {
                Runtime::Island(IslandType::LentWhere)
                    .value()
                    .call_labelled("reading", inout(input()))
                    .tried()
            };
            // Where a reference the program holds at no place lies is stepped past: text, among
            // them, says where it lies itself.
            let held = self.held_reference(ty);
            if *handed == Handed::Placed && !held {
                statements.push(Statement::Assign {
                    target: Expression::name("_"),
                    value: read_where(),
                });
            }
            let lent_where = (*handed == Handed::Placed && held).then(|| {
                let name = lowering.fresh("lentWhere");
                statements.push(Statement::Let {
                    name: name.clone(),
                    ty: None,
                    value: Some(read_where()),
                });
                Expression::Name(name)
            });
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
                Handed::Encoded { .. }
                | Handed::Placed
                | Handed::Addressed { .. }
                | Handed::SharedObject
                | Handed::IslandValue { .. }
                | Handed::Kept { .. }
                | Handed::Changed(_) => self
                    .plain_codec(ty, place)?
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
                    self.plain_slot_codec(proxies, member, ty, place)?
                        .member(IslandMember::Decode.as_str())
                        .call(vec![inout(input())])
                        .tried()
                }
            };
            // What a codec reads is held as the program holds it.
            let value = match handed {
                Handed::Encoded { .. } | Handed::Placed | Handed::Addressed { .. } => {
                    let read = match ty {
                        Type::Reference { pointee, .. } if self.held_reference(ty) => &**pointee,
                        _ => ty,
                    };
                    self.held_by_program(value, read, place)?
                }
                Handed::Formatter
                | Handed::Proxy { .. }
                | Handed::SharedObject
                | Handed::IslandValue { .. }
                | Handed::Kept { .. }
                | Handed::Changed(_)
                | Handed::Given
                | Handed::Lent => value,
            };
            // What the island lends lies where it says, or at no place of the program's.
            let value = match ty {
                Type::Reference {
                    mutable: false,
                    pointee,
                } if self.held_reference(ty) => match (lent_where, &**pointee) {
                    (Some(place), Type::Slice(_)) => place.member("slice").call(vec![value]),
                    (Some(place), _) => place.member("value").call(vec![value]),
                    (None, Type::Slice(_)) => unplaced_slice(value),
                    (None, _) => fixed(value),
                },
                _ => value,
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
        // The island is written each slice inside what the method gives as the slice.
        let own = self.called_by_program(|| self.swift_type(&method.output, Some(place)))?;
        let plain = self.written_for(WrittenFor::Values, || {
            self.swift_type(&method.output, Some(place))
        })?;
        let inside = !matches!(method.output, Type::Reference { .. });
        let given = if own != plain
            && inside
            && let Some(crossed) = recast(Expression::name("given"), &own, &plain, &|_, _| false)
        {
            statements.push(Statement::Let {
                name: "given".to_owned(),
                ty: None,
                value: Some(given),
            });
            crossed
        } else {
            given
        };
        let output = inout(Expression::name(&call).member("output"));
        let written = match &method.answered {
            // Each value of a slot the answer holds is kept as a new entry, and each island
            // value is the record of its entry.
            Answered::Decoded => self
                .plain_slot_codec(proxies, SLOT_MOVING, &method.output, place)?
                .member(IslandMember::Encode.as_str())
                .call(vec![given, output])
                .tried(),
            Answered::IslandValue { .. } => self
                .plain_codec(&method.output, place)?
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
            Answered::Referenced {
                slot,
                borrowed,
                within,
            } => {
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
                // A mutable reference has no identity to tell the receiver by. An option's
                // reference follows whether there is one.
                let member = match (borrowed, within) {
                    (Borrowed::Shared, ReferenceIn::Answer) => IslandMember::ProxyReferenced,
                    (Borrowed::Shared, ReferenceIn::Option) => {
                        IslandMember::ProxyReferencedOptional
                    }
                    (Borrowed::Mutable, ReferenceIn::Answer) => {
                        IslandMember::ProxyReferencedMutable
                    }
                    (Borrowed::Mutable, ReferenceIn::Option) => {
                        IslandMember::ProxyReferencedMutableOptional
                    }
                };
                match borrowed {
                    Borrowed::Shared => island_member(member).call(vec![
                        Expression::name(holder),
                        output,
                        given,
                        receiver,
                    ]),
                    Borrowed::Mutable => {
                        island_member(member).call(vec![Expression::name(holder), output, given])
                    }
                }
            }
        };
        let written = Statement::Expression(written);
        if left.is_empty() {
            statements.push(written);
        } else {
            // What the program left goes back whether the method returned or panicked.
            let running = |body| Expression::Closure {
                params: Vec::new(),
                throws: Some(panics()),
                output: SwiftType::unit(),
                body,
            };
            statements.push(Statement::Expression(
                island_member(IslandMember::ProxyLeaving)
                    .call(vec![
                        Expression::name(&call),
                        running(vec![written]),
                        running(left),
                    ])
                    .tried(),
            ));
        }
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
