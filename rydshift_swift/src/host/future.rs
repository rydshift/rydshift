//! Futures that cross to the platform: what an operation Swift awaits gives, the runtime's future
//! whose first poll starts it, and a Rust future a binding is handed, as the runtime's future of it.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::host::HostType;
use rydshift_ir::host::swift::{SwiftCall, SwiftHostType};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::APPLE;
use super::call::Lowered;
use crate::body::Lowering;
use crate::runtime::{Runtime, panic_type};
use crate::swift::{Argument, Expression, Statement, Type as SwiftType};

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
                    throws: Some(panic_type()),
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
        let output = match runtime_output(ty) {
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
    /// the witness of its `Future` among `proofs`, and dropped once it is ready.
    pub(super) fn future_argument(
        &mut self,
        value: Expression,
        ty: &Type,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<Expression> {
        if runtime_output(ty).is_some() {
            return Some(value);
        }
        let witness = self.future_witness(ty, proofs, span)?;
        let held = self.fresh("future");
        let dropping = Expression::Closure {
            params: vec![(held.clone(), self.ty(ty, span)?)],
            throws: Some(panic_type()),
            output: SwiftType::unit(),
            body: self.module.drop_value(ty, Expression::Name(held), span)?,
        };
        Some(
            Expression::TypeName(Runtime::Future.ty(Vec::new()))
                .member("polling")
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

/// What a Rust future of `ty` gives, where it is the runtime's future already: an async body's,
/// or one of what Swift awaits.
fn runtime_output(ty: &Type) -> Option<&Type> {
    match ty {
        Type::Std(StdType::Future, arguments) => arguments.first(),
        Type::Host(host) => match host.as_ref() {
            HostType::Swift(SwiftHostType::Pending { output }) => Some(output),
            HostType::Swift(
                SwiftHostType::Class { .. }
                | SwiftHostType::Existential { .. }
                | SwiftHostType::Structure { .. }
                | SwiftHostType::Error
                | SwiftHostType::Platform
                | SwiftHostType::MainThread
                | SwiftHostType::Available(_)
                | SwiftHostType::Opaque { .. },
            )
            | HostType::Web(_) => None,
        },
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::Slice(_)
        | Type::Array { .. }
        | Type::Tuple(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::TraitObject(_)
        | Type::Function { .. } => None,
    }
}
