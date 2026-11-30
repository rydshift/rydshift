//! Content a protocol's result builder takes, as Rust holds it: a tuple is the builder's tuple
//! view of what it holds and `()` its empty view, an optional Swift's own of what it holds, a value
//! of the crate's that does not conform itself the box that does, and any other value itself. Content is made by Rust in its order and handed over made, so no builder
//! reorders or skips what Rust evaluates: a builder's argument is a closure that gives it.

use rydshift_ir::host::swift::conformance::BuilderTypes;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::conforming::Conforming;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::swift::{Expression, Literal, Statement, Type as SwiftType};

impl SwiftCodegen<'_> {
    /// The Swift type of content of the Rust type `ty`, as `builder` makes it.
    pub(crate) fn built_type(
        &self,
        ty: &Type,
        builder: &BuilderTypes,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        Some(match ty {
            Type::Unit => self.framework_type(&builder.empty, span)?,
            Type::Tuple(parts) => match parts.as_slice() {
                [] => self.framework_type(&builder.empty, span)?,
                [part] => self.built_type(part, builder, span)?,
                parts => {
                    let mut built = Vec::new();
                    for part in parts {
                        built.push(self.built_type(part, builder, span)?);
                    }
                    self.framework_type_at(&builder.tuple, vec![SwiftType::Tuple(built)], span)?
                }
            },
            Type::Std(StdType::Option, arguments) => match arguments.first() {
                Some(held) => SwiftType::Named {
                    path: vec!["Swift".to_owned(), "Optional".to_owned()],
                    arguments: vec![self.built_type(held, builder, span)?],
                },
                None => self.swift_type(ty, span)?,
            },
            Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Std(..)
            | Type::Host(_) => self.swift_type(ty, span)?,
            Type::Adt(..) => match self.conformer(&builder.protocol, ty, span)? {
                Conforming::Itself => self.swift_type(ty, span)?,
                Conforming::Box(_, boxed) => boxed,
            },
        })
    }
}

impl SwiftCodegen<'_> {
    /// Whether content of `ty` is other than itself to `builder`.
    pub(crate) fn reshaped(
        &self,
        ty: &Type,
        builder: &BuilderTypes,
        span: Option<SpanId>,
    ) -> Option<bool> {
        Some(match ty {
            Type::Unit | Type::Tuple(_) => true,
            Type::Std(StdType::Option, arguments) => match arguments.first() {
                Some(held) => self.reshaped(held, builder, span)?,
                None => false,
            },
            Type::Adt(..) => match self.conformer(&builder.protocol, ty, span)? {
                Conforming::Itself => false,
                Conforming::Box(_, _) => true,
            },
            Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Std(..)
            | Type::Host(_) => false,
        })
    }
}

impl Lowering<'_, '_> {
    /// `value`, content of the Rust type `ty`, as `builder` makes it.
    pub(crate) fn built_value(
        &mut self,
        value: Expression,
        ty: &Type,
        builder: &BuilderTypes,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Expression> {
        if !self.module.reshaped(ty, builder, Some(span))? {
            return Some(value);
        }
        let held = if self.settled(&value) {
            value
        } else {
            self.spill(value, out)
        };
        Some(match ty {
            Type::Tuple(parts) if parts.len() >= 2 => {
                let mut built = Vec::new();
                for (index, part) in parts.iter().enumerate() {
                    let field = held.clone().member(&index.to_string());
                    built.push(self.built_value(field, part, builder, span, out)?);
                }
                Expression::TypeName(self.module.framework_type(&builder.tuple, Some(span))?)
                    .call(vec![Expression::Tuple(built)])
            }
            Type::Tuple(parts) if parts.len() == 1 => {
                self.built_value(held.member("_0"), parts.first()?, builder, span, out)?
            }
            Type::Unit | Type::Tuple(_) => {
                Expression::TypeName(self.module.framework_type(&builder.empty, Some(span))?)
                    .call(Vec::new())
            }
            Type::Std(StdType::Option, arguments) => {
                let inner = arguments.first()?;
                // What an optional holds is made as the builder makes it, where it holds one.
                let name = self.fresh("built");
                let payload = self.fresh("payload");
                let mut then = Vec::new();
                let made =
                    self.built_value(Expression::name(&payload), inner, builder, span, &mut then)?;
                then.push(Statement::Assign {
                    target: Expression::name(&name),
                    value: made,
                });
                out.push(Statement::Var {
                    name: name.clone(),
                    ty: Some(self.module.built_type(ty, builder, Some(span))?),
                    value: None,
                });
                out.push(Statement::Assign {
                    target: Expression::name(&name),
                    value: Expression::Literal(Literal::Nil),
                });
                out.push(Statement::IfCase {
                    case: "some".to_owned(),
                    bindings: vec![Some(payload)],
                    value: held,
                    then,
                });
                Expression::name(&name)
            }
            Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Std(..)
            | Type::Host(_) => held,
            Type::Adt(..) => match self.module.conformer(&builder.protocol, ty, Some(span))? {
                Conforming::Itself => held,
                Conforming::Box(implementation, boxed) => {
                    self.boxed_conformer(implementation, boxed, held, ty, span)?
                }
            },
        })
    }
}
