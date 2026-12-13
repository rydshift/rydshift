//! A `&mut` of a function value handed to generic code that takes it as a function and may keep
//! it or give it back: the `Owning` that calls what the borrow reaches when it is called, which
//! keeps the borrow for the caller.

use rydshift_ir::generics::GenericParamId;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use super::{Instantiation, Toward};
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};

impl SwiftCodegen<'_> {
    /// Whether `ty` is a `&mut` of a function value, or of another borrow of one.
    pub(crate) fn lent_function(&self, ty: &Type) -> bool {
        matches!(ty, Type::Reference { mutable: true, .. }) && self.called_signature(ty).is_some()
    }
}

impl Lowering<'_, '_> {
    /// `value`, of `declared`, which is `param` and a `&mut` of a function at the caller, as the
    /// side `toward` holds it: the callee's `Owning`, which reads the borrow where the callee
    /// keeps it, and toward the caller the borrow the `Owning` keeps.
    pub(super) fn crossed_lent_function(
        &mut self,
        value: SwiftExpression,
        declared: &Type,
        param: &GenericParamId,
        (instantiation, toward): (&Instantiation, Toward),
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let borrow = instantiation.instantiated(declared);
        if toward == Toward::Caller {
            let ty = self.ty(&borrow, span)?;
            return Some(
                value
                    .member("programValue")
                    .call(vec![SwiftExpression::Metatype(ty)]),
            );
        }
        let kept = Runtime::MutRef.value().call_with(vec![Argument {
            label: Some("holding".to_owned()),
            value,
        }]);
        let kept = self.spill(kept, out);
        let place = Type::Reference {
            mutable: true,
            pointee: Ty::new(borrow.clone()),
        };
        let owned = self.owning_through_borrow(kept.clone(), &place, span, out)?;
        let crossed =
            self.crossed_owned(owned, (declared, &borrow), param, instantiation, span, out)?;
        Some(crossed.member("keeping").call(vec![kept]))
    }
}
