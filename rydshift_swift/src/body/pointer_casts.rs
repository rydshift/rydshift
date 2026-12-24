//! A raw pointer cast as another pointer, or as its address.

use rydshift_ir::adt::{AdtKind, Field, Variant};
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Ty, Type};

use super::pointers::pointee_of;
use super::scope::CodeScope;
use crate::SwiftCodegen;
use crate::body::adts::built;
use crate::items::field_name;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};
use crate::types::{Addressing, mutable_reference_is_object};

/// A struct of one field on the way from a struct that only wraps a value to the value: its type,
/// its variant and its field.
struct Wrapping<'ir> {
    ty: Type,
    declared: &'ir Variant,
    field: &'ir Field,
}

impl SwiftCodegen<'_> {
    /// `value`, a pointer of type `from`, cast `as to`: another pointer, or its address. A pointer
    /// to a slice erased of its type is handed by `layouts` the layout of its elements, which the
    /// driver hands every such cast.
    pub(crate) fn pointer_cast(
        &self,
        value: SwiftExpression,
        (from, to): (&Type, &Type),
        layouts: Option<LayoutSite>,
        scope: CodeScope<'_>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Some(source) = pointee_of(Some(from)) else {
            self.error(span, "rydshift: a pointer cast of no pointer");
            return None;
        };
        let target = match to {
            Type::RawPointer { pointee, .. } => pointee.as_ref(),
            Type::Int(_) => {
                let address = self.pointer_address(value, source, span)?;
                return self.cast_value(address, &Type::Int(IntType::Usize), to, scope, span);
            }
            _ => {
                self.error(
                    span,
                    "rydshift: a raw pointer cast as no pointer or integer",
                );
                return None;
            }
        };
        match (source, target) {
            _ if source == target => Some(value),
            (Type::TraitObject(source), Type::TraitObject(target))
                if source.trait_id == target.trait_id =>
            {
                Some(value)
            }
            // A pointer to a trait object made one to a struct that only wraps it is a view of
            // the object's place as the struct, which lies where the object does.
            (Type::TraitObject(_), Type::Adt(..))
                if let Some(levels) = self.wrappings(target, source) =>
            {
                self.wrapped_pointer(value, (source, target), &levels, span)
            }
            // A pointer to a slice erased keeps where its first element lies.
            (Type::Slice(_), Type::Unit) => Some(
                SwiftExpression::TypeName(self.elements_kind(source, layouts, 0, span)?)
                    .member("erased")
                    .call(vec![value]),
            ),
            // Erased to `*const ()`, a pointer keeps the object it points at, or what it is
            // beside its address.
            (_, Type::Unit) => {
                self.addressed(source, span)?;
                Some(self.kind_member(source, "erased", span)?.call(vec![value]))
            }
            (Type::Unit, _) => match self.pointer_addressing(target) {
                Some(
                    Addressing::Object
                    | Addressing::Kept
                    | Addressing::Valued
                    | Addressing::Dynamic
                    | Addressing::Text,
                ) => Some(
                    self.kind_member(target, "unerased", span)?
                        .call(vec![value]),
                ),
                Some(Addressing::Erased) | None => {
                    let held = self.pointer_target(&Ty::new(target.clone()), Some(span))?;
                    Some(self.kind_member(source, "unerased", span)?.call_with(vec![
                        Argument::unlabelled(value),
                        Argument {
                            label: Some("as".to_owned()),
                            value: SwiftExpression::Metatype(held),
                        },
                    ]))
                }
            },
            _ => {
                self.error(
                    span,
                    "rydshift: a cast between raw pointers to different types was not classified as reaching memory; this is a bug in rydshift",
                );
                None
            }
        }
    }
}

impl<'ir> SwiftCodegen<'ir> {
    /// The structs of one field each that `outer` wraps `inner` in, outermost first, where it is
    /// one that only wraps it.
    fn wrappings(&self, outer: &Type, inner: &Type) -> Option<Vec<Wrapping<'ir>>> {
        let mut levels = Vec::new();
        let mut level = outer.clone();
        while level != *inner {
            let Type::Adt(symbol, arguments, constants) = &level else {
                return None;
            };
            let adt = self.context.index.adt(*symbol)?;
            let fields = adt.fields()?;
            let declared = fields.variants.first()?;
            let [field] = declared.fields.as_slice() else {
                return None;
            };
            if fields.kind != AdtKind::Struct || self.kept_destructor_impl(adt).is_some() {
                return None;
            }
            let next = adt.field_type(&field.ty, arguments, constants);
            levels.push(Wrapping {
                ty: level,
                declared,
                field,
            });
            level = next;
        }
        Some(levels)
    }

    /// `value`, a pointer to `inner`, as one to `outer`, which wraps it in `levels`: the place it
    /// points at read and written as the struct.
    fn wrapped_pointer(
        &self,
        value: SwiftExpression,
        (inner, outer): (&Type, &Type),
        levels: &[Wrapping<'_>],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let inner_type = self.swift_type(inner, Some(span))?;
        let outer_type = self.swift_type(outer, Some(span))?;
        let mut made = SwiftExpression::name("inner");
        for level in levels.iter().rev() {
            made = built(
                AdtKind::Struct,
                level.declared,
                self.swift_type(&level.ty, Some(span))?,
                vec![(0, made)],
                None,
            );
        }
        let made = SwiftExpression::Closure {
            params: vec![("inner".to_owned(), inner_type.clone())],
            throws: None,
            output: outer_type.clone(),
            body: vec![Statement::Return(Some(made))],
        };
        // An object of the runtime's is the place itself, which no write of the struct replaces.
        if mutable_reference_is_object(inner) {
            return Some(
                Runtime::RawPointers
                    .value()
                    .member("wrapped")
                    .call_with(vec![
                        Argument {
                            label: Some("object".to_owned()),
                            value,
                        },
                        Argument {
                            label: Some("in".to_owned()),
                            value: made,
                        },
                    ]),
            );
        }
        let mut field = SwiftExpression::name("outer");
        for level in levels {
            field = field.member(&field_name(level.field, 0));
        }
        let field = SwiftExpression::Closure {
            params: vec![("outer".to_owned(), outer_type)],
            throws: None,
            output: inner_type,
            body: vec![Statement::Return(Some(field))],
        };
        Some(
            Runtime::RawPointers
                .value()
                .member("wrapped")
                .call_with(vec![
                    Argument::unlabelled(value),
                    Argument {
                        label: Some("in".to_owned()),
                        value: made,
                    },
                    Argument {
                        label: Some("field".to_owned()),
                        value: field,
                    },
                ]),
        )
    }
}
