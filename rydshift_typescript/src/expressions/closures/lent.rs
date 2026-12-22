//! What a closure borrows shared of a part of a local, which it reads through a binding of its
//! own that owns nothing and lies where the part does.

use rydshift_ir::expression::Capture;
use rydshift_ir::symbol::LocalId;
use rydshift_ir::types::{Ty, Type};

use super::super::super::TsCodegen;
use super::super::super::names::value_case;

impl TsCodegen<'_, '_> {
    /// Declares the binding of each part in `lent`: its local, the name it had outside the
    /// closure, and the name it is read by inside.
    pub(super) fn lent_reads(&self, lent: &[Capture]) -> Vec<(LocalId, Option<String>, String)> {
        let mut reads = Vec::new();
        for capture in lent {
            let hint = self
                .body
                .get()
                .and_then(|body| body.local(capture.local))
                .map_or_else(|| "lent".to_string(), |declared| value_case(&declared.name));
            let value = match self.supplied(capture.local) {
                Some(param) => self.js.ident(&param),
                None => self.compile_expr(&capture.value),
            };
            let read = self.temp(&hint);
            // A slice is held as a reference to it is, which may be a mutable one's view.
            let held = if self.resolved_slice_element(&capture.value.ty).is_some() {
                Type::Reference {
                    mutable: false,
                    pointee: Ty::new(capture.value.ty.clone()),
                }
            } else {
                capture.value.ty.clone()
            };
            self.push(
                self.js
                    .let_decl(&read, Some(self.compile_type(&held)), Some(value), true),
            );
            self.place_lent(capture.local, &capture.value);
            reads.push((capture.local, self.local_name(capture.local), read));
        }
        reads
    }
}
