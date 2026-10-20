//! Locals that lose a part: a part moved out on its own leaves the rest of the local to drop.

mod marks;
mod structure;

use oxc_ast::ast::Statement;

use super::super::place::{PatternIndex, PatternPlace};
use super::super::runtime::javascript::ArrayMember;
use super::super::{TsCodegen, index_number};
use crate::ir::body::{PartStep, UnsupportedMoveKind};
use crate::ir::expression::Expression;
use crate::ir::symbol::LocalId;
use crate::ir::types::{ArrayLength, Type};

impl<'a> TsCodegen<'_, 'a> {
    /// Declares a flag for each part of `local` that moves on its own and has drop glue. A
    /// flag says its part is gone.
    pub(in crate::codegen::typescript) fn register_part_flags(
        &self,
        local: LocalId,
    ) -> Vec<Statement<'a>> {
        self.allocate_part_flags(local)
            .into_iter()
            .map(|flag| {
                self.js
                    .let_decl(&flag, None, Some(self.js.bool(false)), false)
            })
            .collect()
    }

    /// Names a flag for each part of `local` that moves on its own and has drop glue, for
    /// whoever declares the local to declare.
    pub(in crate::codegen::typescript) fn allocate_part_flags(
        &self,
        local: LocalId,
    ) -> Vec<String> {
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
            flags.push(flag);
        }
        flags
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
        let drops: Vec<Statement<'a>> = if moves_inside
            && let Type::Array {
                element,
                length: ArrayLength::Constant(length),
            } = ty
            && let Ok(length) = usize::try_from(*length)
        {
            self.remaining_elements(local, path, element, length, place)
        } else if moves_inside {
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

    /// Drops the elements of the array at `place`, the part of `local` at `path`, that have
    /// not moved out, as Rust's drop elaboration does: the runs of elements no part of which
    /// moves, each in order, and each element a part of which may move, last first.
    fn remaining_elements(
        &self,
        local: LocalId,
        path: &mut Vec<PartStep>,
        element: &Type,
        length: usize,
        place: &PatternPlace,
    ) -> Vec<Statement<'a>> {
        let js = &self.js;
        // An element some of which moves is kept for its own drops; the others between such
        // elements are dropped together.
        let mut runs: Vec<Result<usize, std::ops::Range<usize>>> = Vec::new();
        let mut start = 0;
        for index in 0..length {
            path.push(PartStep::Element(index));
            let kept = self.has_part_flags(local, path);
            path.pop();
            if kept {
                if start < index {
                    runs.push(Err(start..index));
                }
                runs.push(Ok(index));
                start = index.saturating_add(1);
            }
        }
        if start < length {
            runs.push(Err(start..length));
        }
        let mut drops = Vec::new();
        for run in runs.into_iter().rev() {
            match run {
                Ok(index) => {
                    path.push(PartStep::Element(index));
                    drops.extend(self.part_drops_at(
                        local,
                        path,
                        element,
                        &place.clone().index(PatternIndex::SliceNumber(index)),
                    ));
                    path.pop();
                }
                Err(elements) => {
                    let value = self.temp("element");
                    if let Some(drop) = self.drop_call(element, js.ident(&value)) {
                        let run = js.call(
                            js.member(place.read(self), ArrayMember::Slice.as_str()),
                            [
                                js.number(index_number(elements.start)),
                                js.number(index_number(elements.end)),
                            ],
                        );
                        drops.push(self.each_dropped(run, &value, vec![drop]));
                    }
                }
            }
        }
        self.continuing(drops)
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
            vec![self.cleanup(drops, restore)]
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
