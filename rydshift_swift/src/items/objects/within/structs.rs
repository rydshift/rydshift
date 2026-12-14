//! A struct whose last field holds the value that is unsized: made again around what is made of
//! that field, its other fields those of the struct it was made of. A place of one makes it again
//! each time it is read, and a write of it writes those fields back.

use rydshift_ir::adt::{AdtKind, Field, Variant};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{Reached, Unsizing};
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::body::adts::built;
use crate::body::references::mut_ref;
use crate::drops::KEPT_DESTRUCTOR;
use crate::items::field_name;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Argument, Expression as SwiftExpression, Statement, Type as SwiftType};

/// A struct on the way to the value that is unsized: its fields, and the last of them, with its
/// position and its type in the struct as it is and as it is made.
struct Level<'ir> {
    declared: &'ir Variant,
    field: &'ir Field,
    last: usize,
    source: Type,
    target: Type,
    /// Whether a value of it keeps the destructor it was built with.
    keeps_destructor: bool,
}

impl Level<'_> {
    fn last_name(&self) -> String {
        field_name(self.field, self.last)
    }

    fn other_names(&self) -> impl Iterator<Item = String> {
        self.declared
            .fields
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != self.last)
            .map(|(index, field)| field_name(field, index))
    }
}

impl<'ir> SwiftCodegen<'ir> {
    /// The level a struct of `source` is on the way to what `target`, the same struct, holds.
    fn struct_level(&self, source: &Type, target: &Type) -> Option<Level<'ir>> {
        let (
            Type::Adt(symbol, source_arguments, source_constants),
            Type::Adt(target_symbol, target_arguments, target_constants),
        ) = (source, target)
        else {
            return None;
        };
        let adt = self.context.index.adt(*symbol)?;
        let fields = adt.fields()?;
        if symbol != target_symbol || fields.kind != AdtKind::Struct {
            return None;
        }
        let declared = fields.variants.first()?;
        let (last, field) = declared.fields.iter().enumerate().next_back()?;
        Some(Level {
            declared,
            field,
            last,
            source: adt.field_type(&field.ty, source_arguments, source_constants),
            target: adt.field_type(&field.ty, target_arguments, target_constants),
            keeps_destructor: self.kept_destructor_impl(adt).is_some(),
        })
    }

    /// What writes `written`, of `target`, to the value of `source` at `place` it was made of:
    /// each field of a struct but what holds an object, to which Rust assigns no value and which
    /// writes through to where it was made, and the elements of a slice.
    fn written_back(
        &self,
        (source, target): (&Type, &Type),
        place: SwiftExpression,
        written: SwiftExpression,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        if let (Type::Array { .. }, Type::Slice(_)) = (source, target) {
            let array = self.swift_type(source, Some(span))?;
            return Some(vec![Statement::Assign {
                target: place,
                value: SwiftExpression::TypeName(array).call(vec![written]),
            }]);
        }
        let Some(level) = self.struct_level(source, target) else {
            return Some(Vec::new());
        };
        let mut statements: Vec<Statement> = level
            .other_names()
            .map(|name| Statement::Assign {
                target: place.clone().member(&name),
                value: written.clone().member(&name),
            })
            .collect();
        let last = level.last_name();
        statements.extend(self.written_back(
            (&level.source, &level.target),
            place.member(&last),
            written.member(&last),
            span,
        )?);
        Some(statements)
    }
}

impl Lowering<'_, '_> {
    /// The struct `reached` is, made again around what is made of its last field.
    pub(super) fn unsized_struct(
        &mut self,
        reached: Reached,
        unsizing: &Unsizing<'_>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(level) = self.module.struct_level(&reached.source, &reached.target) else {
            return self.not_unsized(span);
        };
        let inner = Reached {
            read: reached.read.clone().member(&level.last_name()),
            place: None,
            lies: false,
            pointer: reached.pointer,
            owned: reached.owned,
            source: level.source.clone(),
            target: level.target.clone(),
        };
        let inner = self.unsized_held(inner, unsizing, span, out)?;
        let fields = level
            .declared
            .fields
            .iter()
            .enumerate()
            .map(|(index, field)| {
                let value = if index == level.last {
                    inner.clone()
                } else {
                    reached.read.clone().member(&field_name(field, index))
                };
                (index, value)
            })
            .collect();
        let target = self.ty(&reached.target, span)?;
        let kept = if level.keeps_destructor {
            Some(self.source_destructor(&level, &reached, target.clone(), span)?)
        } else {
            None
        };
        Some(built(AdtKind::Struct, level.declared, target, fields, kept))
    }

    /// The destructor the struct made of what `reached` is keeps: that of the struct it was made
    /// of, run on that struct, whose other fields then are those of what is dropped.
    fn source_destructor(
        &mut self,
        level: &Level<'_>,
        reached: &Reached,
        target: SwiftType,
        span: SpanId,
    ) -> Option<Argument> {
        let dropped = self.fresh("dropped");
        let written = self.fresh("written");
        let place = match &reached.place {
            Some(place) => place.clone(),
            None => mut_ref(
                reached.read.clone(),
                self.ty(&reached.source, span)?,
                written,
            ),
        };
        let read = || SwiftExpression::Name(dropped.clone()).member("value");
        let left = level
            .other_names()
            .map(|name| Statement::Assign {
                target: read().member(&name),
                value: reached.read.clone().member(&name),
            })
            .collect::<Vec<_>>();
        let destroyed = reached
            .read
            .clone()
            .member(KEPT_DESTRUCTOR)
            .call(vec![place])
            .tried();
        let mut body = Vec::new();
        if !left.is_empty() {
            body.push(Statement::Defer(left));
        }
        body.push(Statement::Expression(destroyed));
        Some(Argument {
            label: Some(KEPT_DESTRUCTOR.to_owned()),
            value: SwiftExpression::Closure {
                params: vec![(dropped, Runtime::MutRef.ty(vec![target]))],
                throws: Some(panics()),
                output: SwiftType::unit(),
                body,
            },
        })
    }

    /// The `MutRef` of what is made of the value `reached` is, which is made again each time it is
    /// read and written back to that value.
    pub(super) fn unsized_place(
        &mut self,
        reached: Reached,
        unsizing: &Unsizing<'_>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let reached = reached.peeled();
        let made_type = self.ty(&reached.target, span)?;
        let name = self.fresh("written");
        let written_back = self.module.written_back(
            (&reached.source, &reached.target),
            reached.read.clone(),
            SwiftExpression::Name(name.clone()),
            span,
        )?;
        // What holds the object alone writes nothing back.
        let name = if written_back.is_empty() {
            "_".to_owned()
        } else {
            name
        };
        let mut read = Vec::new();
        let made = self.unsized_held(reached, unsizing, span, &mut read)?;
        read.push(Statement::Return(Some(made)));
        Some(SwiftExpression::Call {
            callee: Box::new(Runtime::MutRef.value()),
            arguments: vec![
                Argument {
                    label: Some("get".to_owned()),
                    value: SwiftExpression::Closure {
                        params: Vec::new(),
                        throws: None,
                        output: made_type.clone(),
                        body: read,
                    },
                },
                Argument {
                    label: Some("set".to_owned()),
                    value: SwiftExpression::Closure {
                        params: vec![(name, made_type)],
                        throws: None,
                        output: SwiftType::unit(),
                        body: written_back,
                    },
                },
            ],
        })
    }
}
