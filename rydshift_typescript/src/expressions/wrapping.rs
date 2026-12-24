//! A raw pointer to a trait object, a slice or text cast as one to a struct that ends in it: the
//! struct made around what it points at, its other fields the zero-sized values the driver hands,
//! each struct keeping its destructor where it has one, and lying where what it wraps does.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use rydshift_ir::coercion::WrappingLevel;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::javascript::ReferenceField;

impl<'a> TsCodegen<'_, 'a> {
    /// `value`, a pointer of type `from` to what `levels` wrap, as the pointer of type `to` to the
    /// outermost of them; null stays null. A slice's elements lie as the layout `elements` hands.
    pub(super) fn wrapping_pointer(
        &self,
        value: JsExpression<'a>,
        (levels, elements): (&[WrappingLevel], Option<LayoutSite>),
        (from, to): (&Type, &Type),
        span: SpanId,
    ) -> JsExpression<'a> {
        let (Type::RawPointer { pointee: inner, .. }, Type::RawPointer { pointee: outer, .. }) =
            (from, to)
        else {
            return self.rejected(span, "rydshift: a pointer cast of no pointer");
        };
        let Some(symbols) = self.wrapping_symbols(outer, inner, levels.len()) else {
            return self.rejected(
                span,
                "rydshift: a pointer cast to a struct that wraps what it pointed at through no struct",
            );
        };
        // The struct lies where what it wraps does, once the crate places that.
        if matches!(inner.as_ref(), Type::Str | Type::Slice(_))
            && !self.addressed.own().holds(inner)
        {
            self.addresses
                .borrow_mut()
                .through(inner.as_ref().clone(), outer.as_ref().clone());
        }
        let pointer = self.spill("pointer", value, from);
        // Text is held where it lies, which the struct's field reads and writes in its place.
        let mut made = if let Type::Str = inner.as_ref() {
            self.js
                .member(self.js.ident(&pointer), ReferenceField::Value.as_str())
        } else {
            self.js.ident(&pointer)
        };
        let mut path = Vec::with_capacity(levels.len());
        for (level, symbol) in levels.iter().zip(&symbols).rev() {
            let mut properties = Vec::with_capacity(level.others.len().saturating_add(1));
            for (index, other) in &level.others {
                properties.push((*index, self.compile_expr(other)));
            }
            properties.push((level.field, made));
            properties.sort_by_key(|(index, _)| *index);
            let mut keyed = Vec::with_capacity(properties.len());
            for (index, property) in properties {
                let Some(key) = self.naming.fields.get(&(*symbol, 0, index)) else {
                    return self
                        .rejected(span, "rydshift: unresolved field name in struct literal");
                };
                if index == level.field {
                    path.push(self.js.string(key));
                }
                keyed.push((key.clone(), property));
            }
            let kept = self.destructor_kept(&level.destructor, span);
            made = self.js.object_with_computed(None, keyed, kept);
        }
        path.reverse();
        // A slice held as a view of other elements is a struct's field as the elements it views.
        let made = self.js.as_type(made, self.compile_type(outer));
        let wrapped = if let Type::Str = inner.as_ref() {
            self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "wrappingText"),
                [made, self.js.ident(&pointer), self.js.array(path)],
            )
        } else if let Type::Slice(_) = inner.as_ref() {
            let mut layouts = self.site_layouts(elements, span).into_iter();
            let Some(layout) = self.slice_pointer_layout(Some(from), &mut layouts, span) else {
                return self.js.null();
            };
            self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "wrappingSlice"),
                [made, self.js.ident(&pointer), layout],
            )
        } else {
            self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "wrapping"),
                [made, self.js.ident(&pointer)],
            )
        };
        self.js.conditional(
            self.js.binary(
                self.js.ident(&pointer),
                BinaryOperator::StrictEquality,
                self.js.null(),
            ),
            self.js.null(),
            wrapped,
        )
    }

    /// The struct of each of `count` levels `outer` wraps `inner` in, outermost first, the last
    /// field of each holding the next.
    fn wrapping_symbols(&self, outer: &Type, inner: &Type, count: usize) -> Option<Vec<SymbolId>> {
        let mut symbols = Vec::with_capacity(count);
        let mut level = outer.clone();
        while level != *inner {
            let Type::Adt(symbol, arguments, constants) = &level else {
                return None;
            };
            let adt = self.index.adt(*symbol)?;
            let field = adt.fields()?.variants.first()?.fields.last()?;
            symbols.push(*symbol);
            level = adt.field_type(&field.ty, arguments, constants);
        }
        (symbols.len() == count).then_some(symbols)
    }
}
