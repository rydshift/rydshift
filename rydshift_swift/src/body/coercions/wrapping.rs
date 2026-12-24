//! A raw pointer to a trait object, a slice or text cast as one to a struct that ends in it: a
//! view of the place it points at as the struct made around what that holds, its other fields
//! the zero-sized values the driver hands, read as the struct and written as the field that holds
//! it, lying where it does (`RawPointers.wrapped`). Each struct made keeps its destructor where
//! its type keeps one.

use rydshift_ir::adt::{AdtKind, Field, Variant};
use rydshift_ir::coercion::WrappingLevel;
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::pointers::pointee_of;
use crate::body::Lowering;
use crate::body::adts::built;
use crate::items::field_name;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};
use crate::types::mutable_reference_is_object;

/// A struct on the way from the struct the pointer points at to what it pointed at: its type, its
/// variant, the field that holds the next, and what the driver hands of it.
struct Made<'ir> {
    ty: Type,
    declared: &'ir Variant,
    field: &'ir Field,
    level: &'ir WrappingLevel,
}

impl<'ir> Lowering<'ir, '_> {
    /// `operand`, a pointer to what `levels` wrap, as the pointer of type `ty` to the outermost
    /// of them. A slice's elements lie as the layout `elements` hands.
    pub(super) fn wrapping_pointer(
        &mut self,
        operand: &'ir Expression,
        (levels, elements): (&'ir [WrappingLevel], Option<LayoutSite>),
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let (Some(inner), Some(outer)) = (pointee_of(Some(&operand.ty)), pointee_of(Some(ty)))
        else {
            self.module
                .error(span, "rydshift: a pointer cast of no pointer");
            return None;
        };
        let made = self.made_levels(outer, inner, levels, span)?;
        let pointer = self.value(operand, out)?;
        let inner_type = self.named_ty(inner, span)?;
        let outer_type = self.named_ty(outer, span)?;
        let held = self.fresh("held");
        let mut value = SwiftExpression::Name(held.clone());
        for level in made.iter().rev() {
            let WrappingLevel {
                field,
                others,
                destructor,
            } = level.level;
            let mut fields = Vec::with_capacity(others.len().saturating_add(1));
            for (index, other) in others {
                fields.push((*index, self.value(other, out)?));
            }
            fields.push((*field, value));
            fields.sort_by_key(|(index, _)| *index);
            let kept = self.module.kept_destructor(&level.ty, destructor, span)?;
            value = built(
                AdtKind::Struct,
                level.declared,
                self.ty(&level.ty, span)?,
                fields,
                kept,
            );
        }
        let made_closure = SwiftExpression::Closure {
            params: vec![(held, inner_type.clone())],
            throws: None,
            output: outer_type.clone(),
            body: vec![Statement::Return(Some(value))],
        };
        let wrapped = |callee: SwiftExpression, arguments: Vec<Argument>| {
            Some(callee.member("wrapped").call_with(arguments))
        };
        // An object of the runtime's is the place itself, which no write of the struct replaces.
        if matches!(inner, Type::TraitObject(_)) && mutable_reference_is_object(inner) {
            return wrapped(
                Runtime::RawPointers.value(),
                vec![
                    Argument {
                        label: Some("object".to_owned()),
                        value: pointer,
                    },
                    Argument {
                        label: Some("in".to_owned()),
                        value: made_closure,
                    },
                ],
            );
        }
        let whole = self.fresh("whole");
        let mut field = SwiftExpression::Name(whole.clone());
        for level in &made {
            field = field.member(&field_name(level.field, level.level.field));
        }
        let field_closure = SwiftExpression::Closure {
            params: vec![(whole, outer_type)],
            throws: None,
            output: inner_type,
            body: vec![Statement::Return(Some(field))],
        };
        // Text lies where its first byte does, and a slice where its first element does, at the
        // size of an element the driver hands.
        let callee = if let Type::Slice(_) = inner {
            SwiftExpression::TypeName(self.module.elements_kind(inner, elements, 0, span)?)
        } else if let Type::Str = inner {
            Runtime::RawPointers.value().member("Text")
        } else {
            Runtime::RawPointers.value()
        };
        wrapped(
            callee,
            vec![
                Argument::unlabelled(pointer),
                Argument {
                    label: Some("in".to_owned()),
                    value: made_closure,
                },
                Argument {
                    label: Some("field".to_owned()),
                    value: field_closure,
                },
            ],
        )
    }

    /// Each struct `levels` say `outer` wraps `inner` in, outermost first, with its type.
    fn made_levels(
        &self,
        outer: &Type,
        inner: &Type,
        levels: &'ir [WrappingLevel],
        span: SpanId,
    ) -> Option<Vec<Made<'ir>>> {
        let mut made = Vec::with_capacity(levels.len());
        let mut level_type = outer.clone();
        for level in levels {
            let Type::Adt(symbol, arguments, constants) = &level_type else {
                self.module.error(
                    span,
                    "rydshift: a pointer cast to a struct that wraps what it pointed at through no struct",
                );
                return None;
            };
            let adt = self.module.context.index.adt(*symbol)?;
            let declared = adt.fields()?.variants.first()?;
            let field = declared.fields.get(level.field)?;
            let next = adt.field_type(&field.ty, arguments, constants);
            made.push(Made {
                ty: level_type,
                declared,
                field,
                level,
            });
            level_type = next;
        }
        if level_type != *inner {
            self.module.error(
                span,
                "rydshift: a pointer cast to a struct that wraps what it pointed at through no struct",
            );
            return None;
        }
        Some(made)
    }
}
