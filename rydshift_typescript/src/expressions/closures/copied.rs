//! What a closure, or a function made a value, the standard library calls with a reference to a
//! copy of an item it holds is lent: the copy lies in storage of its own, as Rust's lies in a slot of the adapter's, so a
//! pointer made of the reference has an address that is no other place's.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::Type;

use super::super::super::runtime::RuntimeValue;
use super::super::super::{TsCodegen, index_number};
use super::super::addressed::generic_pointee;
use super::super::within::Within;

impl<'a> TsCodegen<'_, 'a> {
    /// The size of the copy the standard library lends the parameter `local`, a shared reference
    /// to `pointee`, where the call it is handed to feeds it `fed`: the item it refers to, which
    /// the call holds as its own. `None` where it is fed anything else, or no size is measured.
    pub(super) fn lent_copy(
        &self,
        local: LocalId,
        pointee: &Type,
        fed: Option<&Option<Type>>,
    ) -> Option<JsExpression<'a>> {
        let Some(Some(item)) = fed else {
            return None;
        };
        if item != pointee {
            return None;
        }
        let within = self.body.get()?.param_referent(local)?;
        self.within_size(Within::from(within))
    }

    /// `[position, size, generic]` of the copy the standard library lends the parameter at
    /// `position` of the function made a value at `span`, a shared reference to `pointee`, where
    /// the call it is handed to feeds it `fed`: the item it refers to, which the call holds as its
    /// own. `generic` where `pointee` is a type parameter's, which may be an object.
    pub(crate) fn lent_value_copy(
        &self,
        (span, position): (SpanId, usize),
        pointee: &Type,
        fed: Option<&Option<Type>>,
    ) -> Option<JsExpression<'a>> {
        let Some(Some(item)) = fed else {
            return None;
        };
        let referent = self.body.get()?.value_referent(span, position)?;
        if referent.referent != *item {
            return None;
        }
        let size = self.within_size(Within::from(referent.within))?;
        Some(self.js.array([
            self.js.number(index_number(position)),
            size,
            self.js.bool(generic_pointee(pointee)),
        ]))
    }

    /// The reference to `pointee` that `handed`, its `Ref` or its value as code hands it, is: an object
    /// a type parameter stands for is itself.
    pub(in crate::expressions) fn kept_handed(
        &self,
        handed: JsExpression<'a>,
        pointee: &Type,
    ) -> JsExpression<'a> {
        let kept = if generic_pointee(pointee) {
            "keptGeneric"
        } else {
            "kept"
        };
        self.js
            .call(self.runtime_member(RuntimeValue::Ptr, kept), [handed])
    }

    /// The `Ref` a closure's parameter to `pointee` is made of what it is `handed`: its `Ref` or
    /// its value as code hands it, or, where it is lent a copy, one in storage of `copied` bytes,
    /// in which a type parameter's object lies in itself.
    pub(super) fn kept_param(
        &self,
        handed: &str,
        pointee: &Type,
        copied: Option<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let handed = self.js.ident(handed);
        let lent = if generic_pointee(pointee) {
            "lentGenericCopy"
        } else {
            "lentCopy"
        };
        match copied {
            Some(size) => self
                .js
                .call(self.runtime_member(RuntimeValue::Ptr, lent), [handed, size]),
            None => self.kept_handed(handed, pointee),
        }
    }
}
