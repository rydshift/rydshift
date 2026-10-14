//! Locals that lose a part: a part moved out on its own leaves the rest of the local to drop.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, Statement};

use super::super::TsCodegen;
use super::super::place::{PatternIndex, PatternPlace};
use super::super::runtime::javascript::{AdtField, ResultField};
use crate::ir::body::{MoveSite, PartStep, StdPayload, UnsupportedMoveKind};
use crate::ir::expression::Expression;
use crate::ir::std_item::StdType;
use crate::ir::symbol::LocalId;
use crate::ir::types::Type;

/// A group of parts that exist together: the fields of one variant, or one payload.
struct Parts<'a> {
    /// What holds when the value is this variant. None for a value that has only one.
    when: Option<JsExpression<'a>>,
    parts: Vec<(PartStep, PatternPlace, Type)>,
}

impl<'a> TsCodegen<'_, 'a> {
    /// The parts of a value of type `ty` at `place` that can move on their own, in the order
    /// they are dropped, grouped by the variant they belong to.
    fn parts_of(&self, ty: &Type, place: &PatternPlace) -> Vec<Parts<'a>> {
        let js = &self.js;
        match ty {
            Type::Tuple(fields) => vec![Parts {
                when: None,
                parts: fields
                    .iter()
                    .enumerate()
                    .map(|(field, ty)| {
                        (
                            PartStep::Field { variant: 0, field },
                            place.clone().index(PatternIndex::Number(field)),
                            ty.clone(),
                        )
                    })
                    .collect(),
            }],
            Type::Adt(symbol, arguments) => {
                let Some(adt) = self.index.adt(*symbol) else {
                    return Vec::new();
                };
                let Some(fields) = self.built_fields(adt) else {
                    return Vec::new();
                };
                let single = fields.variants.len() == 1;
                fields
                    .variants
                    .iter()
                    .enumerate()
                    .map(|(variant, declared)| Parts {
                        when: (!single).then(|| {
                            js.binary(
                                js.member(place.read(self), AdtField::Tag.as_str()),
                                BinaryOperator::StrictEquality,
                                js.string(&declared.name),
                            )
                        }),
                        parts: declared
                            .fields
                            .iter()
                            .enumerate()
                            .filter_map(|(field, declared)| {
                                let key = self.naming.fields.get(&(*symbol, variant, field))?;
                                Some((
                                    PartStep::Field { variant, field },
                                    place.clone().field(key),
                                    self.adt_field_type(adt, arguments, &declared.ty),
                                ))
                            })
                            .collect(),
                    })
                    .collect()
            }
            // A box is the value it holds.
            Type::Std(StdType::Box, arguments) => arguments
                .first()
                .map(|held| self.parts_of(held, place))
                .unwrap_or_default(),
            Type::Std(StdType::Option, arguments) => arguments
                .first()
                .map(|payload| Parts {
                    when: Some(js.binary(
                        place.read(self),
                        BinaryOperator::StrictInequality,
                        js.null(),
                    )),
                    parts: vec![(
                        PartStep::Payload(StdPayload::Some),
                        place.clone().some_payload(payload.clone()),
                        payload.clone(),
                    )],
                })
                .into_iter()
                .collect(),
            Type::Std(StdType::Result, arguments) => {
                let ok = js.member(place.read(self), ResultField::Ok.as_str());
                let variant = |payload, field: ResultField, when, ty: &Type| Parts {
                    when: Some(when),
                    parts: vec![(
                        PartStep::Payload(payload),
                        place.clone().field(field.as_str()),
                        ty.clone(),
                    )],
                };
                let mut variants = Vec::new();
                if let Some(value) = arguments.first() {
                    variants.push(variant(StdPayload::Ok, ResultField::Value, ok, value));
                }
                if let Some(error) = arguments.get(1) {
                    let failed = js.not(js.member(place.read(self), ResultField::Ok.as_str()));
                    variants.push(variant(StdPayload::Err, ResultField::Error, failed, error));
                }
                variants
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Std(_, _)
            | Type::Parameter(_)
            | Type::Projection { .. } => Vec::new(),
        }
    }

    /// The type of the part of a value of type `ty` that `path` leads to.
    fn part_type(&self, ty: &Type, path: &[PartStep]) -> Option<Type> {
        let Some((step, rest)) = path.split_first() else {
            return Some(ty.clone());
        };
        let (_, _, part) = self
            .parts_of(ty, &PatternPlace::Local(String::new()))
            .into_iter()
            .flat_map(|group| group.parts)
            .find(|(candidate, _, _)| candidate == step)?;
        self.part_type(&part, rest)
    }

    /// Declares a flag for each part of `local` that moves on its own and has drop glue. A
    /// flag says its part is gone.
    pub(in crate::codegen::typescript) fn register_part_flags(
        &self,
        local: LocalId,
    ) -> Vec<Statement<'a>> {
        let Some(body) = self.body.get() else {
            return Vec::new();
        };
        let Some(declared) = body.local(local) else {
            return Vec::new();
        };
        let mut flags = Vec::new();
        for path in body.moved_parts(local) {
            let droppable = self
                .part_type(&declared.ty, path)
                .is_some_and(|part| self.needs_drop(&part));
            if !droppable {
                continue;
            }
            let flag = self.temp("moved");
            self.part_flags
                .borrow_mut()
                .insert((local, path.to_vec()), flag.clone());
            flags.push(
                self.js
                    .let_decl(&flag, None, Some(self.js.bool(false)), false),
            );
        }
        flags
    }

    /// Marks the parts that move at `site`.
    pub(in crate::codegen::typescript) fn mark_moved_parts(&self, site: MoveSite) {
        let Some(body) = self.body.get() else {
            return;
        };
        for moved in body.partial_moves_at(site) {
            let flag = self
                .part_flags
                .borrow()
                .get(&(moved.local, moved.path.clone()))
                .cloned();
            if let Some(flag) = flag {
                let mark = self
                    .js
                    .assign(self.js.target_ident(&flag), self.js.bool(true));
                self.push(self.js.expr_stmt(mark));
            }
        }
    }

    /// Whether a part of `local` at or under `path` has a flag.
    fn has_part_flags(&self, local: LocalId, path: &[PartStep]) -> bool {
        self.part_flags
            .borrow()
            .keys()
            .any(|(owner, flagged)| *owner == local && flagged.starts_with(path))
    }

    /// Drops the part of `local` at `path`, which is the binding `value` and has type `ty`:
    /// all of it, or part by part where a part of it may have moved out.
    pub(in crate::codegen::typescript) fn part_drops(
        &self,
        local: LocalId,
        path: &[PartStep],
        ty: &Type,
        value: &str,
    ) -> Vec<Statement<'a>> {
        self.part_drops_at(
            local,
            &mut path.to_vec(),
            ty,
            &PatternPlace::Local(value.to_string()),
        )
    }

    fn part_drops_at(
        &self,
        local: LocalId,
        path: &mut Vec<PartStep>,
        ty: &Type,
        place: &PatternPlace,
    ) -> Vec<Statement<'a>> {
        let js = &self.js;
        let own_flag = self
            .part_flags
            .borrow()
            .get(&(local, path.clone()))
            .cloned();
        let moves_inside = self.part_flags.borrow().keys().any(|(owner, flagged)| {
            *owner == local && flagged.len() > path.len() && flagged.starts_with(path)
        });
        let whole =
            || -> Vec<Statement<'a>> { self.drop_call(ty, place.read(self)).into_iter().collect() };
        let drops: Vec<Statement<'a>> = if moves_inside {
            // A variant none of whose parts moves is dropped as the whole value is.
            let mut otherwise = Some(whole());
            let mut unconditional = Vec::new();
            for group in self.parts_of(ty, place).into_iter().rev() {
                let touched = group.parts.iter().any(|(step, _, _)| {
                    path.push(*step);
                    let touched = self.has_part_flags(local, path);
                    path.pop();
                    touched
                });
                if !touched && group.when.is_some() {
                    continue;
                }
                let mut parts = Vec::new();
                for (step, part_place, part_ty) in &group.parts {
                    path.push(*step);
                    parts.extend(self.part_drops_at(local, path, part_ty, part_place));
                    path.pop();
                }
                match group.when {
                    Some(when) => {
                        let rest = otherwise.take().filter(|rest| !rest.is_empty());
                        otherwise = Some(vec![js.if_stmt(when, parts, rest)]);
                    }
                    None => unconditional = parts,
                }
            }
            if unconditional.is_empty() {
                otherwise.unwrap_or_default()
            } else {
                unconditional
            }
        } else {
            whole()
        };
        match own_flag {
            Some(_) if drops.is_empty() => drops,
            Some(flag) => vec![js.if_stmt(js.not(js.ident(&flag)), drops, None)],
            None => drops,
        }
    }

    /// Statements that say every part of `local` at or under `path` is in place again.
    fn restore_parts(&self, local: LocalId, path: &[PartStep]) -> Vec<Statement<'a>> {
        let mut flags: Vec<String> = self
            .part_flags
            .borrow()
            .iter()
            .filter(|((owner, flagged), _)| *owner == local && flagged.starts_with(path))
            .map(|(_, flag)| flag.clone())
            .collect();
        flags.sort();
        flags
            .into_iter()
            .map(|flag| {
                self.js.expr_stmt(
                    self.js
                        .assign(self.js.target_ident(&flag), self.js.bool(false)),
                )
            })
            .collect()
    }

    /// Drops what `old` held of the part of `local` at `path`, then marks the part whole: it
    /// has just been assigned.
    pub(in crate::codegen::typescript) fn replaced_part_drops(
        &self,
        local: LocalId,
        path: &[PartStep],
        ty: &Type,
        old: &str,
    ) -> Vec<Statement<'a>> {
        let drops = self.part_drops(local, path, ty, old);
        if !self.has_part_flags(local, path) {
            return drops;
        }
        let restore = self.restore_parts(local, path);
        if drops.is_empty() {
            restore
        } else {
            vec![self.js.try_finally(drops, restore)]
        }
    }

    /// Rejects a scrutinee whose patterns move something out of it that is not a part of a
    /// local, which nothing here keeps track of.
    pub(in crate::codegen::typescript) fn reject_untracked_move(
        &self,
        scrutinee: &Expression,
    ) -> bool {
        let untracked = self
            .body
            .get()
            .and_then(|body| body.unsupported_move_at(scrutinee.span))
            .is_some_and(|kind| {
                matches!(
                    kind,
                    UnsupportedMoveKind::Partial(_) | UnsupportedMoveKind::Place
                )
            });
        untracked && self.reject_unsupported_move(scrutinee)
    }
}
