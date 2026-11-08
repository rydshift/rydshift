//! What a method of a fat pointer gives, paired again with the vtable the pointer carried: a
//! method works on the wrapper the pair holds, and what comes back still points to the trait
//! object, directly or inside an option, a result or a lock's error.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::dynamic::{DynField, LockErrorMethod};
use super::super::runtime::option_result::OptionResultMethod;

/// Where a value a fat pointer's method gives holds what it pairs: in each of a result's two
/// parts, or in the one part of an option or a lock's error, which a function of the runtime maps.
enum Holding<'ty> {
    Result {
        value: &'ty Type,
        error: &'ty Type,
    },
    Mapped {
        namespace: RuntimeValue,
        map: &'static str,
        part: &'ty Type,
    },
}

/// The standard types of one part a lock's guard can be, and what maps that part.
const MAPPED: [(StdType, RuntimeValue, &str); 3] = [
    (
        StdType::Option,
        RuntimeValue::Option,
        OptionResultMethod::Map.as_str(),
    ),
    (
        StdType::PoisonError,
        RuntimeValue::PoisonError,
        LockErrorMethod::Map.as_str(),
    ),
    (
        StdType::TryLockError,
        RuntimeValue::TryLockError,
        LockErrorMethod::Map.as_str(),
    ),
];

fn holding(ty: &Type) -> Option<Holding<'_>> {
    let Type::Std(std_type, parts) = ty else {
        return None;
    };
    if let (StdType::Result, [value, error, ..]) = (std_type, parts.as_slice()) {
        return Some(Holding::Result { value, error });
    }
    let (_, namespace, map) = MAPPED.into_iter().find(|(held, ..)| held == std_type)?;
    parts.first().map(|part| Holding::Mapped {
        namespace,
        map,
        part,
    })
}

impl<'a> TsCodegen<'_, 'a> {
    /// `value`, of `ty`, with each trait object it reaches paired with the layout and vtable of
    /// the fat pointer `holder` names.
    pub(super) fn paired_fat(
        &self,
        value: JsExpression<'a>,
        ty: &Type,
        holder: &str,
    ) -> JsExpression<'a> {
        let js = &self.js;
        if self.dyn_tail(ty).is_some() {
            return js.object([
                (DynField::Data.as_str().to_string(), value),
                (
                    DynField::Layout.as_str().to_string(),
                    js.member(js.ident(holder), DynField::Layout.as_str()),
                ),
                (
                    DynField::Vtable.as_str().to_string(),
                    js.member(js.ident(holder), DynField::Vtable.as_str()),
                ),
            ]);
        }
        let mapped = |made: JsExpression<'a>, namespace: RuntimeValue, name: &str, part: &Type| {
            if !self.reaches_object(part) {
                return made;
            }
            js.call(
                self.runtime_member(namespace, name),
                [made, self.pairing(part, holder)],
            )
        };
        match holding(ty) {
            Some(Holding::Result { value: ok, error }) => {
                let made = mapped(
                    value,
                    RuntimeValue::Result,
                    OptionResultMethod::Map.as_str(),
                    ok,
                );
                mapped(
                    made,
                    RuntimeValue::Result,
                    OptionResultMethod::MapErr.as_str(),
                    error,
                )
            }
            Some(Holding::Mapped {
                namespace,
                map,
                part,
            }) => mapped(value, namespace, map, part),
            None => value,
        }
    }

    /// Whether a value of `ty` reaches a trait object that `paired_fat` pairs.
    pub(super) fn reaches_object(&self, ty: &Type) -> bool {
        if self.dyn_tail(ty).is_some() {
            return true;
        }
        match holding(ty) {
            Some(Holding::Result { value, error }) => {
                self.reaches_object(value) || self.reaches_object(error)
            }
            Some(Holding::Mapped { part, .. }) => self.reaches_object(part),
            None => false,
        }
    }

    /// The function that pairs a value of `ty` as `paired_fat` does.
    fn pairing(&self, ty: &Type, holder: &str) -> JsExpression<'a> {
        let name = self.names.borrow_mut().fresh("data");
        let paired = self.paired_fat(self.js.ident(&name), ty, holder);
        self.js.arrow_expr(
            vec![JsParam {
                name,
                ty: None,
                optional: false,
            }],
            paired,
        )
    }
}
