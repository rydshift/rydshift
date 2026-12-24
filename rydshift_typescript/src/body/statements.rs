//! A statement of the IR, and the `let` that binds one local.

use rydshift_ir::body::{MoveSite, Statement as IrStatement};
use rydshift_ir::expression::Expression;
use rydshift_ir::pattern::{BindingRead, Pattern};
use rydshift_ir::places::Keeping;
use rydshift_ir::symbol::LocalId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::drops::DropFlagState;
use super::super::names::value_case;
use super::Dest;

impl TsCodegen<'_, '_> {
    pub(crate) fn emit_ir_statement(&self, statement: &IrStatement) {
        match statement {
            IrStatement::Expression(expression) => {
                self.expression_into(expression, &Dest::Discard);
            }
            IrStatement::Let {
                pattern,
                initializer,
                otherwise: Some(otherwise),
            } => {
                let place = initializer
                    .as_ref()
                    .map(|value| self.matched_place(value, std::iter::once(pattern)));
                self.declare_pattern_bindings(pattern);
                let condition = match place {
                    Some(place) => self.pattern_place_condition(pattern, &place),
                    None => self.compile_pattern(pattern, self.js.undefined()),
                };
                let body = self.compile_block(otherwise);
                self.push(self.js.if_stmt(self.js.not(condition), body, None));
                if let Some(initializer) = initializer {
                    self.mark_moved_parts(MoveSite::Matched(initializer.span));
                }
            }
            IrStatement::Let {
                pattern,
                initializer,
                otherwise: None,
            } => match pattern {
                Pattern::Binding {
                    read: BindingRead::Mutable,
                    ..
                } => {
                    if let Some(initializer) = initializer {
                        self.bind_pattern_initializer(pattern, initializer);
                    } else {
                        self.declare_pattern_bindings(pattern);
                    }
                }
                Pattern::Binding { local, .. }
                    if self.keeps_template_arguments(*local, initializer.as_deref()) => {}
                Pattern::Binding { local, .. } => {
                    self.let_binding(*local, initializer.as_deref());
                    if let Some(initializer) = initializer {
                        self.keep_referent(*local, initializer);
                    }
                }
                Pattern::Wildcard
                | Pattern::Never
                | Pattern::Literal { .. }
                | Pattern::Range { .. } => {
                    if let Some(initializer) = initializer {
                        self.expression_into(initializer, &Dest::Discard);
                    }
                }
                Pattern::Or { .. }
                | Pattern::Tuple(_)
                | Pattern::Slice { .. }
                | Pattern::BindingAt { .. }
                | Pattern::Deref { .. }
                | Pattern::DerefCall { .. }
                | Pattern::Adt { .. }
                | Pattern::StdAdt { .. } => match initializer {
                    Some(initializer) => self.bind_pattern_initializer(pattern, initializer),
                    // `let (first, second);` declares each local it binds, given its value later.
                    None => self.declare_pattern_bindings(pattern),
                },
            },
        }
    }

    /// `let name: T = initializer;`. The initializer is compiled before the name exists, so it
    /// sees whatever the name shadows.
    fn let_binding(&self, local: LocalId, initializer: Option<&Expression>) {
        let Some(declared) = self.body.get().and_then(|body| body.local(local)) else {
            self.error_unplaced("rydshift: a `let` of a local its body does not declare");
            return;
        };
        let addressed = self.addressed_reference(&declared.ty);
        let value = initializer.map(|initializer| {
            if addressed {
                self.compile_addressed(initializer, Keeping::Local(local))
            } else {
                self.compile_expr(initializer)
            }
        });
        let flag_state = if value.is_some() {
            DropFlagState::Live
        } else {
            DropFlagState::Uninitialized
        };
        let constant = !declared.mutable && value.is_some();
        let name = self.bind_local(local, &value_case(&declared.name));
        // A `super let` local with drop glue is declared by the scope that drops it.
        if let Some(scope) = declared.extended
            && self.needs_drop(&declared.ty)
        {
            // Its part flags are declared with it; here they are only given their names.
            self.allocate_part_flags(local);
            // The statement around the block of the `let` is the one that keeps it.
            self.extended_local(local, &name, value, scope, 1);
            return;
        }
        let ty = match &declared.ty {
            Type::Reference { pointee, .. } if addressed => self.addressed_type(pointee),
            ty => self.compile_type(ty),
        };
        let declaration = self.js.let_decl(&name, Some(ty), value, constant);
        self.push(declaration);
        if let Some(flag) = self.register_drop_flag(local, flag_state) {
            self.push(flag);
        }
        for flag in self.register_part_flags(local) {
            self.push(flag);
        }
    }
}
