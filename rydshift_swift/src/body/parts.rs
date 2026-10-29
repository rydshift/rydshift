//! Locals a part of which moves out on its own. Each such part with glue has a flag that says the
//! local still holds it, cleared where the part moves, and the local's drop drops what it still
//! holds part by part, each part in the order Rust declares them, as Rust's drop elaboration does.

use rydshift_ir::adt::AdtKind;
use rydshift_ir::body::{MoveSite, PartStep};
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::Type;

use super::Lowering;
use super::expressions::tuple_field;
use crate::drops::drop_each;
use crate::items::adts::field_name;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Statement, Type as SwiftType};
use crate::types::substituted;

/// The flag of a part of a local, by the local and the part's path.
pub(super) type PartFlag = ((LocalId, Vec<PartStep>), String);

impl Lowering<'_, '_> {
    /// Declares in `out` a flag of each part of `local`, of `ty`, that moves out on its own and
    /// has glue, which says the local still holds it, and gives the flags by their parts.
    pub(super) fn declare_part_flags(
        &mut self,
        local: LocalId,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Vec<PartFlag>> {
        let mut flags = Vec::new();
        for path in self.body.moved_parts(local) {
            let part = self.part_type(ty, path, span)?;
            if !self.module.has_glue(&part, span)? {
                continue;
            }
            let flag = self.fresh("holds_part");
            out.push(Statement::Var {
                name: flag.clone(),
                ty: Some(SwiftType::named("Swift", &["Bool"])),
                value: Some(SwiftExpression::Literal(Literal::Bool(true))),
            });
            flags.push(((local, path.to_vec()), flag));
        }
        Some(flags)
    }

    /// Clears the flag of each part that moves out at `site`.
    pub(crate) fn mark_moved_parts(
        &mut self,
        site: MoveSite,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        for moved in self.body.partial_moves_at(site) {
            let Some(flag) = self
                .part_flags
                .get(&(moved.local, moved.path.clone()))
                .cloned()
            else {
                continue;
            };
            if !moved.through.is_empty() {
                return self.module.unsupported(
                    Some(span),
                    "a part with a destructor that moves out through one alternative of an or-pattern",
                );
            }
            out.push(Statement::Assign {
                target: SwiftExpression::Name(flag),
                value: SwiftExpression::Literal(Literal::Bool(false)),
            });
        }
        Some(())
    }

    /// The drop of what `local`, whose value of `ty` `value` is, still holds: the whole value, or
    /// where a part of it moves out on its own, each part it still holds.
    pub(super) fn local_drop(
        &self,
        local: LocalId,
        ty: &Type,
        value: SwiftExpression,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        self.part_drops(local, &mut Vec::new(), ty, value, span)
    }

    fn part_drops(
        &self,
        local: LocalId,
        path: &mut Vec<PartStep>,
        ty: &Type,
        value: SwiftExpression,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        let moves_inside = self.part_flags.keys().any(|(owner, flagged)| {
            *owner == local && flagged.len() > path.len() && flagged.starts_with(path)
        });
        let drops = if moves_inside {
            let mut each = Vec::new();
            for (step, part, read) in self.parts(ty, &value, span)? {
                path.push(step);
                each.push(self.part_drops(local, path, &part, read, span)?);
                path.pop();
            }
            drop_each(each)
        } else {
            self.module.drop_value(ty, value, span)?
        };
        let own = self.part_flags.get(&(local, path.clone()));
        Some(match own {
            Some(flag) if !drops.is_empty() => vec![Statement::If {
                condition: Runtime::Live
                    .value()
                    .member("holds")
                    .call(vec![SwiftExpression::name(flag)]),
                then: drops,
                otherwise: None,
            }],
            Some(_) | None => drops,
        })
    }

    /// The type of the part of a value of `ty` at `path`.
    fn part_type(&self, ty: &Type, path: &[PartStep], span: SpanId) -> Option<Type> {
        let Some((step, rest)) = path.split_first() else {
            return Some(ty.clone());
        };
        let placeholder = SwiftExpression::name("_");
        let part = self
            .parts(ty, &placeholder, span)?
            .into_iter()
            .find(|(candidate, _, _)| candidate == step)
            .map(|(_, part, _)| part);
        let Some(part) = part else {
            return self
                .module
                .unsupported(Some(span), "a part moved out of a value of this type");
        };
        self.part_type(&part, rest, span)
    }

    /// The parts of `value`, of `ty`, each with its step, its type and how it is read: a tuple's
    /// fields, or a struct's, which has no destructor of its own, since Rust moves nothing out of
    /// one that has.
    fn parts(
        &self,
        ty: &Type,
        value: &SwiftExpression,
        span: SpanId,
    ) -> Option<Vec<(PartStep, Type, SwiftExpression)>> {
        let step = |field: usize| PartStep::Field { variant: 0, field };
        match ty {
            Type::Tuple(parts) => Some(
                parts
                    .iter()
                    .enumerate()
                    .map(|(index, part)| {
                        (
                            step(index),
                            part.clone(),
                            tuple_field(value.clone(), index, parts.len() == 1),
                        )
                    })
                    .collect(),
            ),
            Type::Adt(symbol, arguments) => {
                let fields = self
                    .module
                    .context
                    .index
                    .adt(*symbol)
                    .and_then(|adt| Some((adt, adt.fields()?)))
                    .filter(|(adt, fields)| {
                        fields.kind == AdtKind::Struct && adt.destructor.is_none()
                    });
                let Some((adt, fields)) = fields else {
                    return self
                        .module
                        .unsupported(Some(span), "a part moved out of a value of this type");
                };
                Some(
                    fields
                        .variants
                        .first()
                        .into_iter()
                        .flat_map(|variant| variant.fields.iter().enumerate())
                        .map(|(index, field)| {
                            (
                                step(index),
                                substituted(&field.ty, &adt.generics.params, arguments),
                                value.clone().member(&field_name(field, index)),
                            )
                        })
                        .collect(),
                )
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Slice(_)
            | Type::Array { .. }
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Function { .. } => self
                .module
                .unsupported(Some(span), "a part moved out of a value of this type"),
        }
    }
}
