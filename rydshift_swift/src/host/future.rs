//! Futures as the runtime's: what an operation Swift awaits gives, the runtime's future whose first
//! poll starts it, and a Rust future a binding is handed or a `dyn Future` is made of, as the
//! runtime's future of it.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::host::HostType;
use rydshift_ir::host::swift::{SwiftCall, SwiftHostType};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::APPLE;
use super::call::Lowered;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Argument, Expression, Statement, Type as SwiftType};
use crate::types::runtime_future_output;

impl Lowering<'_, '_> {
    /// What a call of an operation Swift awaits gives, as `ty`, a `Pending`: the runtime's future
    /// of what the operation gives, whose first poll starts the call, `lowered`, as a task of the
    /// main actor's, and converts what it gives there.
    pub(super) fn awaiting(
        &mut self,
        lowered: Lowered,
        call: &SwiftCall,
        ty: &Type,
        span: SpanId,
    ) -> Option<Expression> {
        let output = if let Type::Host(host) = ty
            && let HostType::Swift(SwiftHostType::Pending { output }) = host.as_ref()
        {
            output
        } else {
            self.module.error(
                span,
                "rydshift: a binding Swift awaits gives no future of what it awaits",
            );
            return None;
        };
        if let Lowered::Written { .. } = lowered {
            self.module
                .error(span, "rydshift: a write of the platform's is awaited");
            return None;
        }
        let mut body = Vec::new();
        let given = self.given_where_available(lowered, call, output, span, &mut body)?;
        body.push(Statement::Return(Some(given)));
        Some(
            Expression::name(APPLE)
                .member("awaiting")
                .call(vec![Expression::Asynchronous {
                    throws: Some(panics()),
                    output: self.ty(output, span)?,
                    body,
                }]),
        )
    }

    /// The Swift type of the runtime's future of a Rust future of `ty`: of an async body, of what
    /// Swift awaits, or of the crate's, whose output its witness among `proofs` names.
    pub(super) fn future_type(
        &mut self,
        ty: &Type,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<SwiftType> {
        let output = match runtime_future_output(ty) {
            Some(output) => self.ty(output, span)?,
            None => self
                .future_witness(ty, proofs, span)?
                .member("Output", Vec::new()),
        };
        Some(Runtime::Future.ty(vec![output]))
    }

    /// The witness of the `Future` of `ty`, a type of the crate's, among `proofs`.
    fn future_witness(&mut self, ty: &Type, proofs: &[Proof], span: SpanId) -> Option<SwiftType> {
        let Some(proof) = proofs.iter().find(|proof| {
            proof.trait_ref.trait_id == TraitId::Std(StdTrait::Future)
                && proof.trait_ref.self_ty == *ty
        }) else {
            self.module.error(
                span,
                "rydshift: a future handed to the platform without the proof of its `Future`",
            );
            return None;
        };
        self.module.witness_type(proof, span)
    }

    /// The Rust future `value`, of `ty`, as the runtime's future of what it gives: a future of an
    /// async body or of what Swift awaits is one already, and one of the crate's is polled through
    /// the witness of its `Future` among `proofs`, and dropped as what polls it drops it.
    pub(crate) fn future_argument(
        &mut self,
        value: Expression,
        ty: &Type,
        proofs: &[Proof],
        polled_by: PolledBy,
        span: SpanId,
    ) -> Option<Expression> {
        if runtime_future_output(ty).is_some() {
            return Some(value);
        }
        let witness = self.future_witness(ty, proofs, span)?;
        if polled_by == PolledBy::Lent {
            return Some(
                Expression::TypeName(Runtime::Future.ty(Vec::new()))
                    .member("lending")
                    .call(vec![Expression::Metatype(witness), value]),
            );
        }
        let held = self.fresh("future");
        let dropping = Expression::Closure {
            params: vec![(held.clone(), self.ty(ty, span)?)],
            throws: Some(panics()),
            output: SwiftType::unit(),
            body: self.module.drop_value(ty, Expression::Name(held), span)?,
        };
        Some(
            Expression::TypeName(Runtime::Future.ty(Vec::new()))
                .member(match polled_by {
                    PolledBy::Platform => "polling",
                    PolledBy::Boxed => "boxing",
                    PolledBy::Placed => "placing",
                    PolledBy::Lent => {
                        self.module.error(
                            span,
                            "rydshift: a lent future reached owned future construction",
                        );
                        return None;
                    }
                })
                .call_with(vec![
                    Argument {
                        label: None,
                        value: Expression::Metatype(witness),
                    },
                    Argument { label: None, value },
                    Argument {
                        label: Some("dropping".to_owned()),
                        value: dropping,
                    },
                ]),
        )
    }
}

/// What polls the runtime's future of a future of the crate's.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PolledBy {
    /// The platform, as an executor, which drops it once it is ready or as a poll panics.
    Platform,
    /// A `Box<dyn Future>`, which polls it whatever it gave and drops it with the box.
    Boxed,
    /// A `&mut dyn Future`, which polls the borrowed value and does not drop it.
    Lent,
    /// An `Rc<dyn Future>`, handed the place in the allocation, which polls the value there and
    /// drops it with the allocation.
    Placed,
}
