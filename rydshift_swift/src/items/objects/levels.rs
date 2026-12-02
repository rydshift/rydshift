//! The structs of the crate's between a pointer and the trait object the last of them holds in
//! its last field, unsized through them: each is made again around the object, its other fields
//! read from the value it was made of. A `&mut` of one is a place that makes the struct again each
//! time it is read, and writes its other fields back to the value it was made of.

use rydshift_ir::adt::{AdtKind, Field, Variant};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{TraitObject, Type};

use super::counted::undropped;
use super::made::unpinned;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::body::adts::built;
use crate::items::field_name;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement, Type as SwiftType};

/// The pointer a struct that holds a trait object is behind.
#[derive(Clone, Copy)]
pub(super) enum Holder {
    /// A box, which owns the value and drops it.
    Boxed,
    Shared,
    /// A `&mut`, through which the other fields are written.
    Mutable,
    /// An `Rc`, which shares the counts of the one it was made of and drops the value with the
    /// last of them.
    Counted,
}

/// The pointer `source` and `target` both are, with what each points to. A pin is what it pins.
pub(super) fn holder_of<'ty>(
    source: &'ty Type,
    target: &'ty Type,
) -> Option<(Holder, &'ty Type, &'ty Type)> {
    let (source, target) = (unpinned(source), unpinned(target));
    if let (Type::Std(StdType::Box, held), Type::Std(StdType::Box, targets)) = (source, target) {
        return Some((Holder::Boxed, held.first()?, targets.first()?));
    }
    if let (Type::Std(StdType::Rc, held), Type::Std(StdType::Rc, targets)) = (source, target) {
        return Some((Holder::Counted, held.first()?, targets.first()?));
    }
    if let (
        Type::Reference {
            mutable: source_mutable,
            pointee,
        },
        Type::Reference {
            mutable: target_mutable,
            pointee: object,
        },
    ) = (source, target)
        && source_mutable == target_mutable
    {
        let holder = if *source_mutable {
            Holder::Mutable
        } else {
            Holder::Shared
        };
        return Some((holder, pointee, object));
    }
    None
}

/// A struct on the way from the pointer to the trait object: its one variant, its type as it is
/// made again, and its last field, which holds the rest of the way, with its position.
pub(super) struct Level<'ir> {
    declared: &'ir Variant,
    target: Type,
    field: &'ir Field,
    last: usize,
}

/// The value of each struct on the way from `base`, read through the one before it, and the value
/// the last of them holds.
pub(super) fn level_reads(
    levels: &[Level<'_>],
    base: SwiftExpression,
) -> (Vec<SwiftExpression>, SwiftExpression) {
    let mut reads = Vec::new();
    let mut leaf = base;
    for level in levels {
        let next = leaf.clone().member(&field_name(level.field, level.last));
        reads.push(std::mem::replace(&mut leaf, next));
    }
    (reads, leaf)
}

impl<'ir> SwiftCodegen<'ir> {
    /// The structs from `source` to the value of its last field that `target` makes a trait
    /// object of, each a struct of the crate's with no destructor, and that value's type and the
    /// object. A destructor receives the rebuilt target struct, then its fields are dropped.
    pub(super) fn fielded_levels(
        &self,
        source: &Type,
        target: &Type,
        span: SpanId,
    ) -> Option<(Vec<Level<'ir>>, Type, TraitObject)> {
        let mut levels = Vec::new();
        let (mut source, mut target) = (source.clone(), target.clone());
        loop {
            // A `ManuallyDrop` or an `UnsafeCell` on the way is the value it holds.
            (source, target) = (undropped(&source).clone(), undropped(&target).clone());
            if let Type::TraitObject(object) = target {
                return Some((levels, source, *object));
            }
            let (
                Type::Adt(symbol, source_arguments, source_constants),
                Type::Adt(target_symbol, target_arguments, target_constants),
            ) = (&source, &target)
            else {
                self.error(
                    span,
                    "rydshift: a fielded trait-object coercion has a non-ADT level",
                );
                return None;
            };
            let found = self
                .context
                .index
                .adt(*symbol)
                .filter(|candidate| candidate.symbol == *target_symbol)
                .and_then(|adt| Some((adt, adt.fields()?)))
                .filter(|(_, fields)| fields.kind == AdtKind::Struct);
            let Some((adt, fields)) = found else {
                self.error(
                    span,
                    "rydshift: a fielded trait-object coercion passed the resolver without a local struct",
                );
                return None;
            };
            let Some((declared, (last, field))) = fields.variants.first().and_then(|declared| {
                Some((declared, declared.fields.iter().enumerate().next_back()?))
            }) else {
                self.error(
                    span,
                    "rydshift: a fielded trait-object coercion has no final field to unsize",
                );
                return None;
            };
            let next_source = adt.field_type(&field.ty, source_arguments, source_constants);
            let next_target = adt.field_type(&field.ty, target_arguments, target_constants);
            levels.push(Level {
                declared,
                target: target.clone(),
                field,
                last,
            });
            (source, target) = (next_source, next_target);
        }
    }
}

impl Lowering<'_, '_> {
    /// Each struct of `levels` made again around `object`, the others of its fields those of
    /// `reads`, the values it was made of.
    pub(super) fn rebuilt_levels(
        &self,
        levels: &[Level<'_>],
        reads: &[SwiftExpression],
        object: SwiftExpression,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let mut value = object;
        for (level, read) in levels.iter().zip(reads).rev() {
            let mut fields = Vec::new();
            for (index, field) in level.declared.fields.iter().enumerate() {
                let field_value = if index == level.last {
                    value.clone()
                } else {
                    read.clone().member(&field_name(field, index))
                };
                fields.push((index, field_value));
            }
            value = built(
                AdtKind::Struct,
                level.declared,
                self.ty(&level.target, span)?,
                fields,
                None,
            );
        }
        Some(value)
    }

    /// The `&mut` of `target`, the struct `made` makes again of the value at `base` each time it
    /// is read, whose other fields a write writes back there.
    pub(super) fn written_levels(
        &mut self,
        levels: &[Level<'_>],
        made: SwiftExpression,
        base: SwiftExpression,
        target: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let mut written = self.fresh("written");
        let written_back = written_back(levels, base, SwiftExpression::Name(written.clone()));
        // A struct of the object alone writes nothing back.
        if written_back.is_empty() {
            "_".clone_into(&mut written);
        }
        let made_type = self.ty(target, span)?;
        Some(SwiftExpression::Call {
            callee: Box::new(Runtime::MutRef.value()),
            arguments: vec![
                Argument {
                    label: Some("get".to_owned()),
                    value: SwiftExpression::Closure {
                        params: Vec::new(),
                        throws: None,
                        output: made_type.clone(),
                        body: vec![Statement::Return(Some(made))],
                    },
                },
                Argument {
                    label: Some("set".to_owned()),
                    value: SwiftExpression::Closure {
                        params: vec![(written, made_type)],
                        throws: None,
                        output: SwiftType::unit(),
                        body: written_back,
                    },
                },
            ],
        })
    }
}

/// What writes each field but the one holding the object of `written`, the struct made again, to
/// the value at `base` it was made of, at each struct on the way: Rust assigns no value to the
/// unsized field, whose object writes through to where it was made.
fn written_back(
    levels: &[Level<'_>],
    base: SwiftExpression,
    written: SwiftExpression,
) -> Vec<Statement> {
    let mut statements = Vec::new();
    let (mut source, mut made) = (base, written);
    for level in levels {
        for (index, field) in level.declared.fields.iter().enumerate() {
            if index == level.last {
                continue;
            }
            let name = field_name(field, index);
            statements.push(Statement::Assign {
                target: source.clone().member(&name),
                value: made.clone().member(&name),
            });
        }
        let last = field_name(level.field, level.last);
        source = source.member(&last);
        made = made.member(&last);
    }
    statements
}
