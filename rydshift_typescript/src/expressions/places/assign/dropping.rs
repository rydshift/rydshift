//! Stores into a place whose old value has drop glue.

use oxc_ast::ast::{AssignmentTarget, Expression as JsExpression};
use rydshift_ir::adt::AdtKind;
use rydshift_ir::expression::{Expression, ExpressionKind, PlaceStep};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::TsCodegen;
use crate::expressions::properties::is_total_statement;
use crate::index::CrateIndex;
use crate::runtime::RuntimeValue;
use crate::runtime::methods::MemMethod;
use crate::types::boxed::boxed_mutable_reference;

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
            let storage = self.kept_storage(target);
            self.assign_dropping_local(local, value, storage.as_ref(), span);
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
        for statement in self.dropped_unless_completed(&held, &target.ty, computing, storing) {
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
        if let Some(reference) = self.written_reference(target) {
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
                match self.drop_statement(&target.ty, js.ident(&reference)) {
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
                if let Some(drop) = self.drop_statement(&target.ty, js.ident(&old)) {
                    self.push(drop);
                }
            }
            Replaced::Place { read, write } => {
                let old = self.spill("old", read, &target.ty);
                // The object of a place pointers are made of stays, so what it held is dropped
                // before it takes the new value.
                if let Some(storage) = self.kept_storage(target) {
                    let stored = self.overwritten(js.ident(&old), value, &storage, span);
                    let store = js.expr_stmt(js.assign(write, stored));
                    let drops = match target.part_of_local() {
                        Some((local, path)) => {
                            self.replaced_part_drops(local, &path, &target.ty, &old)
                        }
                        None => self
                            .drop_statement(&target.ty, js.ident(&old))
                            .into_iter()
                            .collect(),
                    };
                    self.push(self.cleanup(drops, vec![store]));
                    return;
                }
                self.push(js.expr_stmt(js.assign(write, value)));
                // A part of a local that moved out has nothing left to drop, and is whole
                // again.
                if let Some((local, path)) = target.part_of_local() {
                    for statement in self.replaced_part_drops(local, &path, &target.ty, &old) {
                        self.push(statement);
                    }
                    return;
                }
                if let Some(drop) = self.drop_statement(&target.ty, js.ident(&old)) {
                    self.push(drop);
                }
            }
        }
    }

    /// Assigns fields directly for `*r = new_struct` on a concrete struct without an unsized tail
    /// or destructor, avoiding `Reflect.deleteProperty` in `Mem.replaceObject`.
    pub(super) fn try_assign_struct_fields(
        &self,
        reference: &Expression,
        target_ty: &Type,
        value: JsExpression<'a>,
    ) -> Result<(), JsExpression<'a>> {
        let Type::Adt(symbol, _, _) = target_ty.peel_references() else {
            return Err(value);
        };
        let Some(adt) = self.index.adt(*symbol) else {
            return Err(value);
        };
        if adt.destructor.is_some() || self.unsized_field(target_ty.peel_references()).is_some() {
            return Err(value);
        }
        let Some(definition) = self.built_fields(adt) else {
            return Err(value);
        };
        if definition.kind != AdtKind::Struct {
            return Err(value);
        }
        let Some(variant) = definition.variants.first() else {
            return Err(value);
        };
        let mut keys = Vec::with_capacity(variant.fields.len());
        for field_index in 0..variant.fields.len() {
            let Some(key) = self.naming.fields.get(&(*symbol, 0, field_index)) else {
                return Err(value);
            };
            keys.push(key.as_str());
        }
        let js = &self.js;
        let dst = self.held_base(self.compile_expr(reference), &reference.ty);
        let src = match &value {
            JsExpression::Identifier(identifier) => identifier.name.to_string(),
            _ => self.spill("src", value, target_ty),
        };
        for key in keys {
            self.push(js.expr_stmt(js.assign(
                js.target_member(js.ident(&dst), key),
                js.member(js.ident(&src), key),
            )));
        }
        Ok(())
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
