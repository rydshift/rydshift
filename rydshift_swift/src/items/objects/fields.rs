//! A trait object a struct of the crate's holds in its last field, unsized through the struct
//! behind a box, a shared reference or an `Rc`. The struct is made again around the object, its
//! other fields read from the value it was made of, and the object reads its field through that
//! value and drops it where the pointer owns it. Nothing reaches the old value but through the
//! object, so the fields read are the fields; a `&mut` of one would write them, and is refused.

use rydshift_ir::adt::{AdtKind, Field, Variant};
use rydshift_ir::call::Proof;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{TraitObject, Type};

use super::made::{Made, ObjectImpl, Pointer};
use super::standard::Principal;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::body::adts::built;
use crate::body::references::mut_ref;
use crate::items::field_name;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::mutable_reference_is_object;

/// The pointer a struct that holds a trait object is behind.
#[derive(Clone, Copy)]
enum Holder {
    /// A box, which owns the value and drops it.
    Boxed,
    Shared,
    /// An `Rc`, which shares the counts of the one it was made of and drops the value with the
    /// last of them.
    Counted,
}

/// The pointer `source` and `target` both are, with what each points to.
fn holder_of<'ty>(source: &'ty Type, target: &'ty Type) -> Option<(Holder, &'ty Type, &'ty Type)> {
    if let (Type::Std(StdType::Box, held), Type::Std(StdType::Box, targets)) = (source, target) {
        return Some((Holder::Boxed, held.first()?, targets.first()?));
    }
    if let (Type::Std(StdType::Rc, held), Type::Std(StdType::Rc, targets)) = (source, target) {
        return Some((Holder::Counted, held.first()?, targets.first()?));
    }
    if let (
        Type::Reference {
            mutable: false,
            pointee,
        },
        Type::Reference {
            mutable: false,
            pointee: object,
        },
    ) = (source, target)
    {
        return Some((Holder::Shared, pointee, object));
    }
    None
}

/// A struct on the way from the pointer to the trait object: its one variant, its type as it is
/// made again, and its last field, which holds the rest of the way, with its position.
struct Level<'ir> {
    declared: &'ir Variant,
    target: Type,
    field: &'ir Field,
    last: usize,
}

/// The way from a pointer to the trait object a struct holds: each struct on it, the type the
/// object is made of, and the object.
struct Fielded<'ir> {
    levels: Vec<Level<'ir>>,
    concrete: Type,
    object: TraitObject,
    principal: Principal,
    /// The layout of the value the object is made of.
    layout: SwiftExpression,
}

impl<'ir> SwiftCodegen<'ir> {
    /// The structs from `source` to the value of its last field that `target` makes a trait
    /// object of, each a struct of the crate's with no destructor, and that value's type and the
    /// object. A destructor receives the rebuilt target struct, then its fields are dropped.
    fn fielded_levels(
        &self,
        source: &Type,
        target: &Type,
        span: SpanId,
    ) -> Option<(Vec<Level<'ir>>, Type, TraitObject)> {
        let mut levels = Vec::new();
        let (mut source, mut target) = (source.clone(), target.clone());
        loop {
            if let Type::TraitObject(object) = target {
                return Some((levels, source, *object));
            }
            let (
                Type::Adt(symbol, source_arguments, _),
                Type::Adt(target_symbol, target_arguments, _),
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
            let next_source = adt.field_type(&field.ty, source_arguments);
            let next_target = adt.field_type(&field.ty, target_arguments);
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

impl<'ir> Lowering<'ir, '_> {
    /// `operand`, a box of, a shared reference to or an `Rc` of a struct whose last field holds a
    /// value whose impl `implementation` is, as the pointer `ty` of the struct made again around
    /// the trait object of that value.
    pub(super) fn fielded_object(
        &mut self,
        implementation: ObjectImpl<'_>,
        operand: &'ir Expression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let ObjectImpl {
            principal,
            proof,
            layout,
        } = implementation;
        let Some((holder, source, target)) = holder_of(&operand.ty, ty) else {
            return self.module.unsupported(
                Some(span),
                "a trait object held other than right behind a box, a reference or an `Rc`",
            );
        };
        let (levels, concrete, object) = self.module.fielded_levels(source, target, span)?;
        let fielded = Fielded {
            levels,
            concrete,
            object,
            principal,
            layout,
        };
        let value = self.value(operand, out)?;
        let value = self.spill_typed(value, &operand.ty, span, out)?;
        match holder {
            Holder::Shared => self.fielded_value(&fielded, proof, holder, value, span, out),
            Holder::Boxed => {
                let made =
                    self.fielded_value(&fielded, proof, holder, value.member("value"), span, out)?;
                Some(SwiftExpression::TypeName(self.ty(ty, span)?).call(vec![made]))
            }
            Holder::Counted => {
                let place = self.fresh("place");
                let mut body = Vec::new();
                let made = self.fielded_value(
                    &fielded,
                    proof,
                    holder,
                    SwiftExpression::Name(place.clone()).member("value"),
                    span,
                    &mut body,
                )?;
                body.push(Statement::Return(Some(made)));
                let making = SwiftExpression::Closure {
                    params: vec![(place, Runtime::MutRef.ty(vec![self.ty(source, span)?]))],
                    throws: None,
                    output: self.ty(target, span)?,
                    body,
                };
                Some(value.member("unsized").call(vec![making]))
            }
        }
    }

    /// The struct `fielded` makes again of `base`, the value behind a pointer `holder` is, around
    /// the trait object of what its last field holds, read and dropped where it is.
    fn fielded_value(
        &mut self,
        fielded: &Fielded<'_>,
        proof: &Proof,
        holder: Holder,
        base: SwiftExpression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        // Each struct on the way, read through the one before it, then the value it holds.
        let mut reads = Vec::new();
        let mut leaf = base;
        for level in &fielded.levels {
            let next = leaf.clone().member(&field_name(level.field, level.last));
            reads.push(std::mem::replace(&mut leaf, next));
        }
        let concrete = &fielded.concrete;
        let (pointer, owned) = match holder {
            Holder::Shared => (Pointer::Shared, None),
            Holder::Boxed | Holder::Counted => (Pointer::Mutable, Some(concrete)),
        };
        let owning = match owned {
            Some(owned) if self.module.has_glue(owned, span)? => Some(owned),
            Some(_) | None => None,
        };
        let held = match pointer {
            Pointer::Mutable if !mutable_reference_is_object(concrete) => {
                let written = self.fresh("written");
                mut_ref(leaf.clone(), self.ty(concrete, span)?, written)
            }
            Pointer::Boxed | Pointer::Shared | Pointer::Mutable => leaf.clone(),
        };
        let glue = self.object_glue(owning, leaf, span)?;
        let glue = self.spill(glue, out);
        let made = Made {
            concrete,
            pointer,
            held,
            layout: Some(fielded.layout.clone()),
            glue,
        };
        let mut value = self.made_object(fielded.principal, proof, &made, &fielded.object, span)?;
        for (level, read) in fielded.levels.iter().zip(&reads).rev() {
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
}
