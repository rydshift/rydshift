//! The objects of the standard library's traits that write through the mutable place they were
//! made from: a writer's, a hasher's and a compound assignment's.

use rydshift_ir::call::Proof;
use rydshift_ir::operator::BinaryOp;
use rydshift_ir::symbol::SpanId;

use super::super::made::{Made, Pointer, unwritten};
use crate::body::Lowering;
use crate::body::operators::assign_method;
use crate::runtime::Runtime;
use crate::runtime::dyn_witness::DynWitness;
use crate::swift::Expression as SwiftExpression;
use crate::types::mutable_reference_is_object;

impl Lowering<'_, '_> {
    /// A compound assignment's object, over the mutable place it was made from, made by the
    /// constructor of its operator.
    pub(super) fn assign_value(
        &mut self,
        op: BinaryOp,
        proof: &Proof,
        made: &Made<'_>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let method = assign_method(op);
        let witness = self.module.witness_type(proof, span)?;
        let constructor = match made.pointer {
            Pointer::Mutable => method,
            Pointer::Shared => format!("{method}Shared"),
            Pointer::Boxed => format!("{method}Boxed"),
        };
        let held = self.writer_held(made, span)?;
        Some(
            Runtime::Dyn(DynWitness::Assign)
                .value()
                .member(&constructor)
                .call(vec![
                    held,
                    SwiftExpression::Metatype(witness),
                    made.glue.clone(),
                    made.layout.rust(),
                ]),
        )
    }

    /// A `dyn Hasher` or a `dyn io::Write`, the runtime's `object`, over the mutable place it was
    /// made from, dispatching every method through the concrete writer's witness so its
    /// overrides and Rust's defaults are preserved.
    pub(super) fn writer_value(
        &mut self,
        object: Runtime,
        proof: &Proof,
        made: &Made<'_>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        self.writer_value_with(object, proof, made, Vec::new(), span)
    }

    /// The object, handed the witnesses of `supertraits` after `proof`'s.
    pub(super) fn writer_value_with(
        &mut self,
        object: Runtime,
        proof: &Proof,
        made: &Made<'_>,
        supertraits: Vec<SwiftExpression>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let witness = self.module.witness_type(proof, span)?;
        let constructor = match made.pointer {
            Pointer::Mutable => object.value(),
            Pointer::Shared => object.value().member("shared"),
            Pointer::Boxed => object.value().member("boxed"),
        };
        let held = self.writer_held(made, span)?;
        Some(
            constructor.call(
                [held, SwiftExpression::Metatype(witness)]
                    .into_iter()
                    .chain(supertraits)
                    .chain([made.glue.clone(), made.layout.rust()])
                    .collect(),
            ),
        )
    }

    /// What the object holds: the place it was made from, unwritten where a mutable reference
    /// to it is itself an object.
    fn writer_held(&mut self, made: &Made<'_>, span: SpanId) -> Option<SwiftExpression> {
        Some(
            if matches!(made.pointer, Pointer::Mutable)
                && mutable_reference_is_object(made.concrete)
            {
                unwritten(made.held.clone(), self.ty(made.concrete, span)?)
            } else {
                made.held.clone()
            },
        )
    }
}
