//! A trait object a worker's message can hold: its place registers, under a key its vtables
//! carry, the codec of the value it is made of and what makes its vtable, which the module runs
//! before anything of it does.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::coercion::ObjectCopy;
use rydshift_ir::symbol::SpanId;

use super::super::super::TsCodegen;
use super::super::super::runtime::island::IslandMember;
use super::MadeObject;

impl<'a> TsCodegen<'_, 'a> {
    /// The key `made`, an object made at `span`, is copied by, registered the first time.
    pub(super) fn object_copy_key(
        &self,
        made: &MadeObject<'_>,
        copy: &ObjectCopy,
        span: SpanId,
    ) -> String {
        let key = format!("{}:{}", span.krate.0, span.index);
        if self.registered_objects.borrow().contains(&key) {
            return key;
        }
        self.registered_objects.borrow_mut().push(key.clone());
        let mut vtable: Option<JsExpression<'a>> = None;
        let mut statements = self.collect(|| {
            vtable = self.object_vtable(made.trait_id, made.proof, made.owned, Some(&key), span);
        });
        let Some(vtable) = vtable else {
            return key;
        };
        statements.push(self.js.ret(Some(vtable)));
        let layout = self
            .site_layouts(made.layout, span)
            .into_iter()
            .next()
            .unwrap_or_else(|| self.js.undefined());
        let wire = self.message_wire(&made.proof.trait_ref.self_ty, &copy.proofs, span);
        let registration = self.js.expr_stmt(self.js.call(
            self.island_member(IslandMember::RegisterObject),
            [
                self.js.string(&key),
                wire,
                self.js.arrow(Vec::new(), None, statements),
                layout,
            ],
        ));
        self.object_registrations.borrow_mut().push(registration);
        key
    }
}
