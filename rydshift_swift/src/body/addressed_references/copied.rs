//! What a closure, or a function made a value, the standard library calls with a reference to a
//! copy of an item it holds is lent: the copy lies in storage of its own, as Rust's lies in a slot of the adapter's, so a
//! pointer made of the reference has an address that is no other place's.

use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::Type;

use super::super::Lowering;
use super::super::within::Within;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression};

impl Lowering<'_, '_> {
    /// The size of the copy the standard library lends the parameter `local`, a shared reference
    /// to `pointee`, where the call it is handed to feeds it `fed`: the item it refers to, which
    /// the call holds as its own. `None` where it is fed anything else, or no size is measured.
    pub(crate) fn param_lent_copy(
        &self,
        local: LocalId,
        pointee: &Type,
        fed: Option<&Option<Type>>,
    ) -> Option<SwiftExpression> {
        let Some(Some(item)) = fed else {
            return None;
        };
        if item != pointee {
            return None;
        }
        let within = self.body.param_referent(local)?;
        self.within_size(Within::from(within))
    }

    /// The size of the copy of `item` the standard library lends the parameter at `position` of
    /// the function of the program's made a value at `function`, where the body measures what that
    /// parameter refers to and it is the item.
    pub(crate) fn lent_value_copy(
        &self,
        function: SpanId,
        position: usize,
        item: &Type,
    ) -> Option<SwiftExpression> {
        let referent = self.body.value_referent(function, position)?;
        if referent.referent != *item {
            return None;
        }
        self.within_size(Within::from(referent.within))
    }
}

/// The span of the function of the program's `argument` makes a value of, as a call is handed it.
pub(crate) fn function_value_span(argument: &Expression) -> Option<SpanId> {
    if let ExpressionKind::Function(_) | ExpressionKind::Item(_) = &argument.kind {
        return Some(argument.span);
    }
    let (ExpressionKind::Scope { value, .. }
    | ExpressionKind::Temporary { value, .. }
    | ExpressionKind::Borrow { place: value, .. }) = &argument.kind
    else {
        return None;
    };
    function_value_span(value)
}

/// The `MutRef` of the copy `handed` of an item, which lies in storage of `size` bytes of its own.
pub(crate) fn copy_lent(handed: SwiftExpression, size: SwiftExpression) -> SwiftExpression {
    let storage = Runtime::RawPointers
        .value()
        .member("storage")
        .call(vec![size]);
    Runtime::RawPointers.value().member("fixed").call_with(vec![
        Argument::unlabelled(handed),
        Argument {
            label: Some("at".to_owned()),
            value: storage,
        },
    ])
}
