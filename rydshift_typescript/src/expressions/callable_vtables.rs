//! The vtable a trait object of a callable is made with: one for each type it is made of and each
//! function trait, as rustc's, which `{:p}` of a pointer to it writes and `ptr::eq` compares.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::coercion::CallableVtable;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;

impl<'a> TsCodegen<'_, 'a> {
    /// `callable`, of `ty`, made a trait object of `trait_id`, with the vtable of the type `vtable`
    /// names: an `Rc` or an `Arc` of one keeps it on the callable it shares.
    pub(super) fn callable_with_vtable(
        &self,
        (callable, ty): (JsExpression<'a>, &Type),
        trait_id: StdTrait,
        vtable: CallableVtable,
        span: SpanId,
    ) -> JsExpression<'a> {
        let identity = match vtable {
            CallableVtable::Named(identity) => self.js.string(&identity.to_string()),
            // Generic code is handed the layout of the whole type, which holds its identity.
            CallableVtable::Handed(site) => {
                match self.site_layouts(Some(site), span).into_iter().next() {
                    Some(handed) => self.layout_identity(handed),
                    None => {
                        return self.rejected(
                            span,
                            "rydshift: a callable trait object without the identity of the type it is made of",
                        );
                    }
                }
            }
        };
        let made = match ty {
            Type::Std(StdType::Rc, _) => "countedCallableObject",
            _ => "callableObject",
        };
        self.js.call(
            self.runtime_member(RuntimeValue::Ptr, made),
            [callable, identity, self.js.string(&format!("{trait_id:?}"))],
        )
    }
}
