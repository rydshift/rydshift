//! Stores into a place whose old value has drop glue.

use oxc_ast::ast::{AssignmentTarget, Expression as JsExpression};

use crate::codegen::traits::Codegen;
use crate::codegen::typescript::TsCodegen;
use crate::codegen::typescript::expressions::properties::is_total_statement;
use crate::codegen::typescript::index::CrateIndex;
use crate::codegen::typescript::runtime::{MemMethod, RuntimeValue};
use crate::codegen::typescript::types::boxed_mutable_reference;
use crate::ir::expression::{Expression, ExpressionKind, PlaceStep};
use crate::ir::std_item::StdType;
use crate::ir::symbol::SpanId;
use crate::ir::types::Type;

/// Where an assignment puts its value, computed before the old value there is dropped.
enum Replaced<'a> {
    /// What a mutable reference leads to, replaced in place so that whoever holds the
    /// reference sees the new value.
    InPlace {
        reference: String,
        method: MemMethod,
    },
    /// What a reference to a type parameter leads to, taken out as it is replaced: a caller
    /// that keeps the value as an object goes on naming the same object.
    Through(String),
    /// A place that is read and written where it is.
    Place {
        read: JsExpression<'a>,
        write: AssignmentTarget<'a>,
    },
}

impl<'a> TsCodegen<'_, 'a> {
    /// Stores `value` in a place whose old value has drop glue. Rust computes the new value,
    /// then the place, drops the old value, and stores the new one even when that drop panics.
    /// When computing the place panics, the new value is dropped instead.
    pub(super) fn assign_dropping(
        &self,
        target: &Expression,
        value: JsExpression<'a>,
        span: SpanId,
    ) {
        if let Some(PlaceStep::Local(local)) = target.place_step() {
            self.assign_dropping_local(local, value, span);
            return;
        }
        let mut place = None;
        let computing = self.collect(|| place = self.replaced_place(target, span));
        let Some(place) = place else {
            return;
        };
        if computing.iter().all(is_total_statement) {
            for statement in computing {
                self.push(statement);
            }
            self.replace(place, value, target, span);
            return;
        }
        let held = match &value {
            JsExpression::Identifier(identifier) => identifier.name.to_string(),
            _ => self.spill("new", value, &target.ty),
        };
        let storing = self.collect(|| self.replace(place, self.js.ident(&held), target, span));
        for statement in self.dropped_unless_completed(&held, &target.ty, span, computing, storing)
        {
            self.push(statement);
        }
    }

    /// Computes the place `target` names, holding what it is computed from.
    fn replaced_place(&self, target: &Expression, span: SpanId) -> Option<Replaced<'a>> {
        if let Some(replaced) = replaced_in_place(target, self.index) {
            // The reference is evaluated once and named: both the drop and the store use it.
            let reference = self.held_base(
                self.compile_expr(replaced.reference),
                &replaced.reference.ty,
            );
            return Some(Replaced::InPlace {
                reference,
                method: replaced.method,
            });
        }
        if let ExpressionKind::Deref(reference) = &target.kind
            && self.generic_reference(&reference.ty)
        {
            let reference = self.held_base(self.compile_expr(reference), &reference.ty);
            return Some(Replaced::Through(reference));
        }
        let (read, write) = self.read_and_write(target, span)?;
        Some(Replaced::Place { read, write })
    }

    /// Drops the old value of `place` and stores `value` there.
    fn replace(
        &self,
        place: Replaced<'a>,
        value: JsExpression<'a>,
        target: &Expression,
        span: SpanId,
    ) {
        let js = &self.js;
        match place {
            Replaced::InPlace { reference, method } => {
                let replace = js.expr_stmt(js.call(
                    self.runtime_member(RuntimeValue::Mem, method.as_str()),
                    [js.ident(&reference), value],
                ));
                match self.drop_statement(&target.ty, js.ident(&reference), span) {
                    Some(drop) => self.push(self.cleanup(vec![drop], vec![replace])),
                    None => self.push(replace),
                }
            }
            Replaced::Through(reference) => {
                let replaced = js.call(
                    self.runtime_member(RuntimeValue::Mem, MemMethod::ReplaceThrough.as_str()),
                    [js.ident(&reference), value],
                );
                let old = self.spill("old", replaced, &target.ty);
                if let Some(drop) = self.drop_statement(&target.ty, js.ident(&old), span) {
                    self.push(drop);
                }
            }
            Replaced::Place { read, write } => {
                let old = self.spill("old", read, &target.ty);
                self.push(js.expr_stmt(js.assign(write, value)));
                // A part of a local that moved out has nothing left to drop, and is whole
                // again.
                if let Some((local, path)) = target.part_of_local() {
                    for statement in self.replaced_part_drops(local, &path, &target.ty, &old) {
                        self.push(statement);
                    }
                    return;
                }
                if let Some(drop) = self.drop_statement(&target.ty, js.ident(&old), span) {
                    self.push(drop);
                }
            }
        }
    }
}

/// An assignment through a mutable reference that overwrites the value it points at.
pub(super) struct ReplacedInPlace<'ir> {
    pub(super) reference: &'ir Expression,
    pub(super) method: MemMethod,
}

pub(super) fn replaced_in_place<'target>(
    target: &'target Expression,
    index: &CrateIndex<'_>,
) -> Option<ReplacedInPlace<'target>> {
    let ExpressionKind::Deref(reference) = &target.kind else {
        return None;
    };
    let Type::Reference {
        mutable: true,
        pointee,
    } = &reference.ty
    else {
        return None;
    };
    if boxed_mutable_reference(pointee, index) {
        return None;
    }
    let method = if matches!(
        pointee.peel_references(),
        Type::Array { .. } | Type::Slice(_) | Type::Std(StdType::Vec, _)
    ) {
        MemMethod::ReplaceArray
    } else {
        MemMethod::ReplaceObject
    };
    Some(ReplacedInPlace { reference, method })
}
