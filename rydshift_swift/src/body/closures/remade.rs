//! Closures whose clone copies what they hold. Each is the runtime's `Owning`, made by a local
//! function of what it takes: its clone calls the function again with clones of what it holds
//! then, made in the order it took them, those made dropped, the last first, as one after them
//! panics, and its copy, where it is `Copy`, with copies of them, which a Swift closure shares.

use rydshift_ir::call::Proof;
use rydshift_ir::expression::{Capture, ClosureKind, Expression, ExpressionKind};
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::{SpanId, StdPanicSite};
use rydshift_ir::types::Type;

use super::{Holder, Taken, drop_label};
use crate::body::Lowering;
use crate::body::locations::std_location;
use crate::drops::drop_each;
use crate::runtime::Runtime;
use crate::runtime::thrown::{panic_type, panics};
use crate::swift::{
    Argument, Catch, Expression as SwiftExpression, Function, Literal, Param as SwiftParam,
    Statement, Type as SwiftType,
};

impl<'ir> Lowering<'ir, '_> {
    /// The closure `closure`, which a clone makes again: a call of the local function that makes
    /// it of what it takes, each value evaluated where the closure is made, in Rust's order.
    pub(in crate::body) fn remade_closure(
        &mut self,
        closure: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let span = closure.span;
        let (
            ExpressionKind::Closure {
                kind: kind @ (ClosureKind::Function | ClosureKind::AsyncFunction),
                params,
                body,
                captures,
                lent,
                clone: Some(proofs),
                ..
            },
            Type::Function {
                output,
                captures: owned_types,
                caller,
                ..
            },
        ) = (&closure.kind, &closure.ty)
        else {
            self.module.error(
                span,
                "rydshift: a closure a clone makes again that is no closure of a function's type",
            );
            return None;
        };
        if proofs.len() != captures.len() {
            self.module.error(
                span,
                "rydshift: a closure's clone without the proof of `Clone` of each value it takes",
            );
            return None;
        }
        let owning = self.ty(&closure.ty, span)?;
        let values = self.operands(captures.iter().map(|capture| &capture.value), out)?;
        let make = self.fresh("make");
        let mut made = Vec::new();
        let mut taken = Taken::default();
        // What it borrows is read where it is made, and the maker reads it there.
        self.lend(lent, span, out, &mut taken)?;
        let mut taking = Vec::new();
        for capture in captures {
            let name = self.fresh("taken");
            taking.push(SwiftParam {
                escaping: true,
                label: None,
                name: name.clone(),
                ty: self.named_ty(&capture.value.ty, span)?,
                inout: false,
            });
            self.hold(
                capture,
                SwiftExpression::Name(name),
                Holder::Closure,
                span,
                &mut made,
                &mut taken,
            )?;
        }
        // The flags are the maker's own, as the values it takes are.
        made.append(&mut taken.flags);
        let lowered = self.inside(&taken, false, |lowering| {
            let function = lowering.closure_body(params, body, output, caller.tracks(), span)?;
            let cloned = lowering.clone_remade(&make, &taken, captures, proofs, &owning, span)?;
            Some((function, cloned))
        });
        let (function, cloned) = lowered?;
        let glue = if self.module.owns(owned_types) {
            self.owned_drop(&taken, span)?
        } else {
            SwiftExpression::Literal(Literal::Nil)
        };
        let again = taken
            .copies
            .iter()
            .map(|(_, held, _)| SwiftExpression::name(held))
            .collect();
        let copied = SwiftExpression::Closure {
            params: Vec::new(),
            throws: None,
            output: owning.clone(),
            body: vec![Statement::Return(Some(
                SwiftExpression::name(&make).call(again),
            ))],
        };
        made.push(Statement::Return(Some(Runtime::Owning.value().call_with(
            vec![
                Argument {
                    label: None,
                    value: function,
                },
                Argument {
                    label: Some(drop_label(*kind).to_owned()),
                    value: glue,
                },
                Argument {
                    label: Some("cloned".to_owned()),
                    value: cloned,
                },
                Argument {
                    label: Some("copied".to_owned()),
                    value: copied,
                },
            ],
        ))));
        out.push(Statement::Local(Function {
            name: make.clone(),
            is_static: false,
            generics: Vec::new(),
            params: taking,
            throws: None,
            output: owning,
            requirements: Vec::new(),
            body: Some(made),
        }));
        Some(SwiftExpression::name(&make).call(values))
    }

    /// The closure that clones one that took `taken` of `captures`: each value it holds then
    /// cloned by its proof among `proofs` in turn, those made dropped, the last first, as one
    /// after them panics, and the closure made again by `make` of the clones.
    fn clone_remade(
        &mut self,
        make: &str,
        taken: &Taken<'ir>,
        captures: &'ir [Capture],
        proofs: &'ir [Proof],
        owning: &SwiftType,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let mut body = Vec::new();
        let mut clones: Vec<(String, &'ir Type)> = Vec::new();
        for ((capture, proof), (_, held, _)) in captures.iter().zip(proofs).zip(&taken.copies) {
            let ty = &capture.value.ty;
            let mut clone_steps = Vec::new();
            let cloned = if let Type::Tuple(fields) = ty
                && self.module.drops_partial_clones(fields, span)?
            {
                self.clone_tuple_value(
                    proof,
                    fields,
                    SwiftExpression::name(held),
                    span,
                    &mut clone_steps,
                )?
            } else {
                // A closure's clone is the compiler's, which reports its captures' clones at its
                // site.
                SwiftExpression::TypeName(self.module.witness_type(proof, span)?)
                    .member("clone")
                    .call_with(vec![
                        Argument::unlabelled(SwiftExpression::name(held)),
                        Argument {
                            label: Some("at".to_owned()),
                            value: std_location(StdPanicSite::Library(
                                LibrarySite::ClosureCloneCapture,
                            )),
                        },
                    ])
                    .tried()
            };
            let mut drops = Vec::new();
            for (earlier, earlier_ty) in clones.iter().rev() {
                drops.push(self.module.drop_value(
                    earlier_ty,
                    SwiftExpression::name(earlier),
                    span,
                )?);
            }
            let drops = drop_each(drops);
            let name = self.fresh("cloned");
            let swift_ty = Some(self.ty(ty, span)?);
            if drops.is_empty() {
                body.extend(clone_steps);
                body.push(Statement::Let {
                    name: name.clone(),
                    ty: swift_ty,
                    value: Some(cloned),
                });
            } else {
                let panic = self.fresh("panic");
                body.push(Statement::Let {
                    name: name.clone(),
                    ty: swift_ty,
                    value: None,
                });
                clone_steps.push(Statement::Assign {
                    target: SwiftExpression::name(&name),
                    value: cloned,
                });
                body.push(Statement::Do {
                    label: None,
                    body: clone_steps,
                    catch: Some(Catch {
                        name: panic.clone(),
                        thrown: panic_type(),
                        body: self.unwinding_catch(&panic, drops),
                    }),
                });
            }
            clones.push((name, ty));
        }
        let again = clones
            .iter()
            .map(|(name, _)| SwiftExpression::name(name))
            .collect();
        body.push(Statement::Return(Some(
            SwiftExpression::name(make).call(again),
        )));
        Some(SwiftExpression::Closure {
            params: Vec::new(),
            throws: Some(panics()),
            output: owning.clone(),
            body,
        })
    }
}
