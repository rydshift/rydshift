//! A raw pointer cast as another pointer, or as its address.

use rydshift_ir::layout::LayoutSite;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Ty, Type};

use super::pointers::pointee_of;
use super::scope::CodeScope;
use crate::SwiftCodegen;
use crate::swift::{Argument, Expression as SwiftExpression};
use crate::types::Addressing;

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
