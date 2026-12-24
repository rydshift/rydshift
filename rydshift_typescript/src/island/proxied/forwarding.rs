//! The program's implementation of each method a proxy forwards, as the island calls it: it reads
//! its arguments, calls the program's, and writes what that gives and what it left of what the
//! island lent it to change.

use oxc_ast::ast::{Expression as JsExpression, Statement};
use rydshift_ir::expression::ExpressionKind;
use rydshift_ir::island::classification::crossing::{Access, Borrowed};
use rydshift_ir::island::classification::proxies::{
    Answered, Handed, Place, Receiver, ReferenceIn,
};
use rydshift_ir::island::home::ProxiedMethod;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::island::IslandMember;
use super::super::super::runtime::island_codecs::CodecMethod;
use super::super::wire::untyped;
use super::{CallProxies, SLOT_MOVING, SLOT_READING};

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    /// What the island lends to change behind a mutable reference of type `ty`, which it moved to
    /// the program for the call: the declaration of `name` as what `input` holds, the reference
    /// the method is handed, and what writes what is there to `left` as the call ends.
    fn moved_to_change(
        &self,
        proxies: &CallProxies<'_>,
        ty: &Type,
        name: &str,
        (input, left): (&str, &str),
        span: SpanId,
    ) -> (Statement<'a>, JsExpression<'a>, JsExpression<'a>) {
        let held = match ty {
            Type::Reference { pointee, .. } => pointee,
            _ => ty,
        };
        let read = self.codec_call(
            self.slot_wire(proxies, SLOT_MOVING, held, span),
            CodecMethod::Decode,
            [self.js.ident(input)],
        );
        let is_boxed = self.reference_is_boxed(held);
        let declared = self.js.let_decl(name, None, Some(read), !is_boxed);
        let argument = if is_boxed {
            let value = self.names.borrow_mut().fresh("value");
            self.js.call(
                self.runtime(RuntimeValue::Ref),
                [
                    self.js.arrow_expr(Vec::new(), self.js.ident(name)),
                    self.js.arrow(
                        vec![untyped(&value)],
                        None,
                        vec![
                            self.js.expr_stmt(
                                self.js
                                    .assign(self.js.target_ident(name), self.js.ident(&value)),
                            ),
                            self.js.ret(Some(self.js.undefined())),
                        ],
                    ),
                ],
            )
        } else {
            self.js.ident(name)
        };
        let write = self.codec_call(
            self.slot_wire(proxies, SLOT_MOVING, held, span),
            CodecMethod::Encode,
            [self.js.ident(left), self.js.ident(name)],
        );
        (declared, argument, write)
    }

    /// The program's implementation of `method`, as the island calls it: what calls it is
    /// declared into `body`, and what reads its arguments, calls it and writes what it gives is
    /// the function given back.
    pub(super) fn forwarding(
        &self,
        method: &'ir ProxiedMethod,
        proxies: &CallProxies<'_>,
        span: SpanId,
        body: &mut Vec<Statement<'a>>,
    ) -> JsExpression<'a> {
        let calling = self.names.borrow_mut().fresh("forwarded");
        body.extend(self.collect(|| {
            // What the island lends has no place of the program's but where it says it lies.
            if let ExpressionKind::Closure { params, .. } = &method.call.kind {
                for (position, param) in params.iter().enumerate() {
                    let placed = method.inputs.get(position).is_some_and(|(_, handed)| {
                        matches!(handed, Handed::Placed | Handed::Addressed { .. })
                    });
                    if !placed {
                        self.taint_addressed(param.local);
                    }
                }
            }
            let outer = self.forwarding.replace(true);
            let closure = self.compile_expr(&method.call);
            self.forwarding.set(outer);
            self.push(self.js.let_decl(&calling, None, Some(closure), true));
        }));
        let receiver = self.names.borrow_mut().fresh("receiver");
        let input = self.names.borrow_mut().fresh("input");
        let output = self.names.borrow_mut().fresh("output");
        let mut statements = Vec::new();
        let mut arguments = Vec::new();
        // Each formatter the island lent, whose text goes back after the answer.
        let mut formatters = Vec::new();
        // What writes each value the program leaves in a place the island lent it.
        let mut left = Vec::new();
        let leaving = self.names.borrow_mut().fresh("left");
        // What the first argument is bound to, which a reference given back may be to.
        let mut receiver_name = None;
        for (index, (ty, handed)) in method.inputs.iter().enumerate() {
            // Buffers of vectored io are read into views the program is handed, and written back
            // with what each views.
            if *handed == Handed::Changed(Place::IoSlices) {
                let name = self.names.borrow_mut().fresh(&format!("argument{index}"));
                let codec = || self.island_member(IslandMember::LentIoSlices);
                statements.push(self.js.let_decl(
                    &name,
                    None,
                    Some(self.codec_call(codec(), CodecMethod::Decode, [self.js.ident(&input)])),
                    true,
                ));
                arguments.push(self.js.ident(&name));
                left.push(self.js.expr_stmt(self.codec_call(
                    codec(),
                    CodecMethod::Encode,
                    [self.js.ident(&leaving), self.js.ident(&name)],
                )));
                continue;
            }
            if handed.left() {
                let name = self.names.borrow_mut().fresh(&format!("argument{index}"));
                let (declared, argument, write) =
                    self.moved_to_change(proxies, ty, &name, (&input, &leaving), span);
                statements.push(declared);
                arguments.push(argument);
                left.push(self.js.expr_stmt(write));
                continue;
            }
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
                Handed::Placed => {
                    let row = matches!(ty, Type::Reference { pointee, .. }
                        if matches!(**pointee, Type::Slice(_)));
                    let member = if row {
                        IslandMember::LentRowWhere
                    } else {
                        IslandMember::LentWhere
                    };
                    self.js.call(
                        self.island_member(member),
                        [self.js.ident(&input), self.wire(ty, span)],
                    )
                }
                // An island value is a record of the program's that holds its entry, and a value
                // the island keeps is read as its handle.
                Handed::Encoded { .. }
                | Handed::Addressed { .. }
                | Handed::SharedObject
                | Handed::IslandValue { .. }
                | Handed::Kept { .. }
                | Handed::Changed(_) => self.codec_call(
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
            Answered::Referenced {
                slot,
                borrowed,
                within,
            } => {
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
                let referenced = |answer: JsExpression<'a>| {
                    self.js.call(
                        self.island_member(member),
                        [
                            self.js.ident(holder),
                            self.js.ident(&output),
                            answer,
                            receiver,
                        ],
                    )
                };
                match within {
                    ReferenceIn::Answer => referenced(given),
                    // An option's reference follows whether there is one.
                    ReferenceIn::Option => self.js.call(
                        self.island_member(IslandMember::ProxyOptional),
                        [
                            self.js.ident(&output),
                            given,
                            self.js.arrow_expr(
                                vec![untyped("referred")],
                                referenced(self.js.ident("referred")),
                            ),
                        ],
                    ),
                }
            }
        };
        let written = self.js.expr_stmt(written);
        if left.is_empty() {
            statements.push(written);
        } else {
            // What the program left goes back whether the method returned or panicked.
            let leave = self.js.call(
                self.island_member(IslandMember::ProxyLeft),
                [
                    self.js.ident(&proxies.proxies),
                    self.js.arrow(vec![untyped(&leaving)], None, left),
                ],
            );
            statements.push(
                self.js
                    .try_finally(vec![written], vec![self.js.expr_stmt(leave)]),
            );
        }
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
