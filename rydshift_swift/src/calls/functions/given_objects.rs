//! What a generic function that keeps the places of references to its type parameter gives a caller
//! that holds the object it refers to, as one to an object of the runtime's is.

use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

impl Lowering<'_, '_> {
    /// `given`, of `declared` in the callee and of `actual` at the call, with each `MutRef` of a type
    /// parameter's place read as the object it refers to, where that is what the call's type holds.
    pub(super) fn objects_given(
        &mut self,
        given: SwiftExpression,
        declared: &Type,
        actual: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let (Type::Std(StdType::Option, declared), Type::Std(StdType::Option, actual)) =
            (declared, actual)
        else {
            return Some(given);
        };
        let (Some(declared), Some(actual)) = (declared.first(), actual.first()) else {
            return Some(given);
        };
        let Type::Reference {
            mutable: false,
            pointee: parameter,
        } = declared
        else {
            return Some(given);
        };
        let Type::Reference { pointee, .. } = actual else {
            return Some(given);
        };
        if !matches!(**parameter, Type::Parameter(_))
            || !self.module.held_reference(declared)
            || self.module.held_reference(actual)
        {
            return Some(given);
        }
        let kept = self.fresh("kept");
        let held = self.ty(pointee, span)?;
        Some(given.member("map").call(vec![SwiftExpression::Closure {
            params: vec![(kept.clone(), Runtime::MutRef.ty(vec![held.clone()]))],
            throws: None,
            output: held,
            body: vec![Statement::Return(Some(
                SwiftExpression::Name(kept).member("value"),
            ))],
        }]))
    }
}
