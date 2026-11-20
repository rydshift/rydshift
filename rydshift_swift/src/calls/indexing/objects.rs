//! An index of a trait object of `Index` or `IndexMut`: through the object's own witness, which
//! calls the impl its vtable holds.

use rydshift_ir::call::Proof;
use rydshift_ir::expression::Expression;
use rydshift_ir::symbol::{CallerLocation, SpanId};
use rydshift_ir::types::Type;

use super::{Access, IndexSite};
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};
use crate::types::lends_object;

impl<'ir> Lowering<'ir, '_> {
    /// What the object `base` gives at `index` by `proof`, its `Index` or `IndexMut`: the value
    /// read, or the place written, which the object lends through a `MutRef` of it.
    pub(crate) fn object_indexed(
        &mut self,
        site: IndexSite<'ir>,
        access: Access,
        proof: &'ir Proof,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let IndexSite {
            base,
            index,
            caller,
        } = site;
        let (witness, object, position, at) =
            self.object_index_parts(base, index, caller, proof, span, out)?;
        Some(match access {
            Access::Read => witness
                .member("index")
                .call_with(vec![
                    Argument::unlabelled(object),
                    Argument::unlabelled(position),
                    at,
                ])
                .tried(),
            Access::Write => {
                let object = Self::object_place(object, &base.ty);
                Self::object_lending(witness, object, position, at).member("value")
            }
        })
    }

    /// `IndexMut::index_mut` of the object `base` at `index` by `proof`: the `&mut` it lends.
    pub(crate) fn object_index_mut(
        &mut self,
        base: &'ir Expression,
        index: &'ir Expression,
        caller: Option<CallerLocation>,
        proof: &'ir Proof,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let (witness, object, position, at) =
            self.object_index_parts(base, index, caller, proof, span, out)?;
        let object = Self::object_place(object, &base.ty);
        Some(Self::object_lending(witness, object, position, at))
    }

    /// The `MutRef` of `object`, of `ty`, its witness lends through: a `&mut` of a trait object is
    /// its `MutRef` already, and anything else, the object or a `&mut` that is the object, is
    /// handed a `MutRef` of it.
    fn object_place(object: SwiftExpression, ty: &Type) -> SwiftExpression {
        if matches!(ty, Type::Reference { mutable: true, .. }) && !lends_object(ty) {
            object
        } else {
            Runtime::MutRef.value().member("of").call(vec![object])
        }
    }

    /// The witness of `proof`, the object and the position evaluated, and where the index is.
    fn object_index_parts(
        &mut self,
        base: &'ir Expression,
        index: &'ir Expression,
        caller: Option<CallerLocation>,
        proof: &'ir Proof,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<(SwiftExpression, SwiftExpression, SwiftExpression, Argument)> {
        let Some(caller) = caller else {
            self.module.error(
                span,
                "rydshift: a checked index without its caller location",
            );
            return None;
        };
        let location = self.caller_location(caller, span)?;
        let witness = self.witness(proof, span)?;
        let mut values = self.operands([base, index].into_iter(), out)?.into_iter();
        let (Some(object), Some(position)) = (values.next(), values.next()) else {
            self.module.error(
                span,
                "rydshift: an index with other than a base and a position",
            );
            return None;
        };
        let at = Argument {
            label: Some("at".to_owned()),
            value: location,
        };
        Some((witness, object, position, at))
    }

    /// The `MutRef` the object's `indexMut` lends, handed the object's `MutRef`.
    fn object_lending(
        witness: SwiftExpression,
        object: SwiftExpression,
        position: SwiftExpression,
        at: Argument,
    ) -> SwiftExpression {
        witness
            .member("indexMut")
            .call_with(vec![
                Argument::unlabelled(object),
                Argument::unlabelled(position),
                at,
            ])
            .tried()
    }
}
