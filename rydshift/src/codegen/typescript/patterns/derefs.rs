//! The condition of a deref pattern on a type that is not a box.

use oxc_ast::ast::Expression as JsExpression;

use super::super::TsCodegen;
use super::super::place::PatternPlace;
use crate::codegen::traits::Codegen;
use crate::ir::expression::Expression;
use crate::ir::pattern::{Pattern, ReferenceMutability};
use crate::ir::symbol::LocalId;
use crate::ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    /// Borrows the value at `place` into `operand`, calls its `deref` or `deref_mut`, and
    /// matches `pattern` against what the call gives a reference to.
    pub(super) fn deref_call_condition(
        &self,
        operand: LocalId,
        call: &Expression,
        mutability: ReferenceMutability,
        target: &Type,
        pattern: &Pattern,
        place: &PatternPlace,
    ) -> JsExpression<'a> {
        let (Some(operand_name), Some(declared)) = (
            self.local_name(operand),
            self.body.get().and_then(|body| body.local(operand)),
        ) else {
            return self.rejected(
                call.span,
                "rydshift: a deref pattern's operand is undeclared",
            );
        };
        let borrowed = match (mutability, &declared.ty) {
            (ReferenceMutability::Mutable, Type::Reference { pointee, .. }) => {
                place.borrow_mut(self, pointee)
            }
            (ReferenceMutability::Shared | ReferenceMutability::Mutable, _) => place.read(self),
        };
        let mut value = None;
        let statements = self.collect(|| value = Some(self.compile_expr(call)));
        let Some(value) = value else {
            return self.rejected(call.span, "rydshift: a deref pattern's call is missing");
        };
        let derefed = self.temp("derefed");
        self.push(
            self.js
                .let_decl(&derefed, Some(self.compile_type(&call.ty)), None, false),
        );
        let reached = self.js.sequence([
            self.js
                .assign(self.js.target_ident(&operand_name), borrowed),
            self.js.assign(
                self.js.target_ident(&derefed),
                self.wrap_copy_branch(value, statements, &call.ty),
            ),
            self.js.bool(true),
        ]);
        let inner = PatternPlace::Local(derefed).dereference(mutability, target, self.index);
        self.conjunction([reached, self.pattern_place_condition(pattern, &inner)])
    }
}
