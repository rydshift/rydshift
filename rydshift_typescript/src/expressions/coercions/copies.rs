//! What a worker's message can hold that is made at a place: a trait object, whose place
//! registers, under a key its vtables carry, the codec of the value it is made of and what makes
//! its vtable; and a closure made a function pointer, which the module hoists and registers. The
//! module runs each registration before anything of it does.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::coercion::ObjectCopy;
use rydshift_ir::symbol::SpanId;

use super::super::super::TsCodegen;
use super::super::super::host::functions::plain_function;
use super::super::super::runtime::island::IslandMember;
use super::MadeObject;

/// The key of what is made at `span`, the same on every side.
pub(crate) fn place_key(span: SpanId) -> String {
    format!("{}:{}", span.krate.0, span.index)
}

impl<'a> TsCodegen<'_, 'a> {
    /// `closure`, made a function pointer at `span` in code of no type parameters, as the
    /// module's constant, registered under its place's key the first time.
    pub(crate) fn hoisted_pointer(
        &self,
        closure: JsExpression<'a>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let key = place_key(span);
        let known = self
            .hoisted_pointers
            .borrow()
            .iter()
            .find(|(hoisted, _)| *hoisted == key)
            .map(|(_, name)| name.clone());
        if let Some(name) = known {
            return self.js.ident(&name);
        }
        // Module-level, named by the place, as no name of the program's can be.
        let name = format!("pointed${}_{}", span.krate.0, span.index);
        let mut registrations = self.object_registrations.borrow_mut();
        registrations.push(self.js.let_decl(&name, None, Some(closure), true));
        registrations.push(self.js.expr_stmt(self.js.call(
            self.island_member(IslandMember::RegisterValue),
            [self.js.string(&key), self.js.ident(&name)],
        )));
        self.hoisted_pointers.borrow_mut().push((key, name.clone()));
        self.js.ident(&name)
    }

    /// The function value `make` makes at `span`, which in code of no type parameters is the
    /// module's constant, registered under the place's key: the same function wherever it is
    /// evaluated, which a worker's message can name.
    pub(crate) fn hoisted_value(
        &self,
        span: SpanId,
        make: impl FnOnce() -> JsExpression<'a>,
    ) -> JsExpression<'a> {
        if !self
            .item
            .get()
            .is_some_and(|item| plain_function(self.index, item))
        {
            return make();
        }
        let mut made = None;
        let statements = self.collect(|| made = Some(make()));
        let Some(made) = made else {
            return self.js.undefined();
        };
        let value = if statements.is_empty() {
            made
        } else {
            let mut body = statements;
            body.push(self.js.ret(Some(made)));
            self.js
                .call(self.js.arrow(Vec::new(), None, body), Vec::new())
        };
        self.hoisted_pointer(value, span)
    }

    /// The key `made`, an object made at `span`, is copied by, registered the first time.
    pub(super) fn object_copy_key(
        &self,
        made: &MadeObject<'_>,
        copy: &ObjectCopy,
        span: SpanId,
    ) -> String {
        let key = place_key(span);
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
