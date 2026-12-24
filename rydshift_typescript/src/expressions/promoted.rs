//! Borrows rustc promotes to a constant of their own, which lie in one place however often they
//! are made: storage the module reserves for one held by value, and one object for one held as
//! an object, whose identity is its address.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Expression;
use rydshift_ir::places::temporary;
use rydshift_ir::symbol::SpanId;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::access::without_copy;

impl<'a> TsCodegen<'_, 'a> {
    /// Where the borrow at `span` lies where rustc promotes it to a constant of its own: in
    /// storage the module reserves once, as Rust's static is one wherever the borrow is made.
    pub(crate) fn promoted_place(&self, span: SpanId) -> Option<JsExpression<'a>> {
        let size = self.body.get()?.promoted(span)?;
        let key = format!("promoted:{}:{}", span.krate.0, span.index);
        let known = self
            .hoisted_pointers
            .borrow()
            .iter()
            .find(|(hoisted, _)| *hoisted == key)
            .map(|(_, name)| name.clone());
        if let Some(name) = known {
            return Some(self.js.ident(&name));
        }
        // Module-level, named by the borrow, as no name of the program's can be.
        let name = format!("promoted${}_{}", span.krate.0, span.index);
        let reserved = self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "storage"),
            [self.js.bigint(&size.to_string())],
        );
        self.object_registrations
            .borrow_mut()
            .push(self.js.let_decl(&name, None, Some(reserved), true));
        self.hoisted_pointers.borrow_mut().push((key, name.clone()));
        Some(self.js.ident(&name))
    }

    /// `place`, the temporary `borrow` borrows, as the one object of its site where rustc promotes
    /// it and the crate reads the address of its type, which TypeScript holds as an object. It is
    /// made the first time the borrow is, as the module could not make it before what it names.
    pub(super) fn promoted_object(
        &self,
        borrow: &Expression,
        place: &Expression,
    ) -> Option<JsExpression<'a>> {
        let place = without_copy(place);
        let promoted = temporary(place)
            && self.body.get()?.promoted(borrow.span).is_some()
            && !place.ty.mentions_parameters()
            && !self.held_by_value(&place.ty);
        if !promoted {
            return None;
        }
        let span = borrow.span;
        // The crate is generated again with one object of the site where it reads the address.
        if !self.addressed.own().holds(&place.ty) {
            self.unplaced(&place.ty, span);
            return None;
        }
        let key = format!("promoted-object:{}:{}", span.krate.0, span.index);
        let known = self
            .hoisted_pointers
            .borrow()
            .iter()
            .find(|(hoisted, _)| *hoisted == key)
            .map(|(_, name)| name.clone());
        let name = match known {
            Some(name) => name,
            None => {
                let name = format!("promotedObject${}_{}", span.krate.0, span.index);
                let ty = self
                    .js
                    .ty_union(vec![self.compile_type(&place.ty), self.js.ty_undefined()]);
                self.object_registrations
                    .borrow_mut()
                    .push(self.js.let_decl(&name, Some(ty), None, false));
                self.hoisted_pointers.borrow_mut().push((key, name.clone()));
                name
            }
        };
        let value = self.compile_expr(place);
        Some(self.js.assign_once(&name, value))
    }
}
