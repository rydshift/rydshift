//! Where parts move out: the flags a site sets, and those an or-pattern sets through the
//! alternative that matched.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};

use super::super::super::{TsCodegen, index_number};
use crate::ir::body::MoveSite;
use crate::ir::pattern::AlternativesId;

impl<'a> TsCodegen<'_, 'a> {
    /// Marks the parts that move at `site`: each that moves through alternatives of
    /// or-patterns only where those matched.
    pub(in crate::codegen::typescript) fn mark_moved_parts(&self, site: MoveSite) {
        let js = &self.js;
        let Some(body) = self.body.get() else {
            return;
        };
        for moved in body.partial_moves_at(site) {
            let flag = self
                .part_flags
                .borrow()
                .get(&(moved.local, moved.path.clone()))
                .cloned();
            let Some(flag) = flag else {
                continue;
            };
            let mark = js.expr_stmt(js.assign(js.target_ident(&flag), js.bool(true)));
            let conditions: Vec<JsExpression<'a>> = moved
                .through
                .iter()
                .filter_map(|(alternatives, index)| {
                    let matched = self
                        .matched_alternatives
                        .borrow()
                        .get(alternatives)
                        .cloned()?;
                    Some(js.binary(
                        js.ident(&matched),
                        BinaryOperator::StrictEquality,
                        js.number(index_number(*index)),
                    ))
                })
                .collect();
            if conditions.is_empty() {
                self.push(mark);
            } else {
                self.push(js.if_stmt(self.conjunction(conditions), vec![mark], None));
            }
        }
    }

    /// The variable the or-pattern `id` keeps the alternative that matched in, declared here,
    /// where a part moves through one of its alternatives. None where none does.
    pub(in crate::codegen::typescript) fn matched_alternative(
        &self,
        id: AlternativesId,
    ) -> Option<String> {
        let body = self.body.get()?;
        let moves_through = body.partial_moves.iter().any(|moved| {
            moved
                .through
                .iter()
                .any(|(alternatives, _)| *alternatives == id)
        });
        if !moves_through {
            return None;
        }
        let name = self.temp("alternative");
        self.push(self.js.let_decl(
            &name,
            Some(self.js.ty_number()),
            Some(self.js.number(-1.0)),
            false,
        ));
        self.matched_alternatives
            .borrow_mut()
            .insert(id, name.clone());
        Some(name)
    }
}
