//! A value crossing between its Rust representation and Swift's, as each conversion of an Apple
//! binding says: to the platform as an operand, from it as what the binding gives.

use rydshift_ir::adt::{AdtKind, Fields};
use rydshift_ir::host::swift::{Conversion, RawKind};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::APPLE;
use crate::body::Lowering;
use crate::items::adts::field_name;
use crate::runtime::{Runtime, panics};
use crate::swift::{Argument, Expression, Literal, Statement, Type as SwiftType};

/// `Bridge.function(arguments)` of `RydshiftApple`.
fn bridge(function: &str, arguments: Vec<Argument>) -> Expression {
    Expression::TypeName(SwiftType::named(APPLE, &["Bridge"]))
        .member(function)
        .call_with(arguments)
}

/// The `at:` a check that panics is handed.
fn located(location: &Expression) -> Argument {
    Argument {
        label: Some("at".to_owned()),
        value: location.clone(),
    }
}

fn unlabelled(values: Vec<Expression>) -> Vec<Argument> {
    values.into_iter().map(Argument::unlabelled).collect()
}

/// The type of what an optional, a vector or a slice of `ty` holds.
fn held(ty: &Type) -> Option<&Type> {
    match ty.peel_references() {
        Type::Std(StdType::Option | StdType::Vec, arguments) => arguments.first(),
        Type::Slice(element) => Some(element),
        _ => None,
    }
}

/// The parts of `ty`, a tuple, or of the tuple it borrows.
fn tuple_parts(ty: &Type) -> Option<&[Type]> {
    if let Type::Tuple(parts) = ty.peel_references() {
        Some(parts)
    } else {
        None
    }
}

/// Where Rust hands a value to the platform, which says where one the platform cannot hold
/// fails: in a binding's call, which panics at the call's location, or as what Rust gives back to
/// the platform calling into it, where no Rust frame is left and the process ends.
#[derive(Clone, Copy)]
pub(super) enum Handing<'location> {
    Call(&'location Expression),
    Entry,
}

/// CoreGraphics' `CGFloat`, which its frameworks measure in.
fn measure() -> SwiftType {
    SwiftType::named("CoreFoundation", &["CGFloat"])
}

impl<'ir> Lowering<'ir, '_> {
    /// `value`, of the Rust type `ty`, as Swift's.
    pub(super) fn platform_value(
        &mut self,
        conversion: &Conversion,
        value: Expression,
        ty: &Type,
        handing: Handing<'_>,
        span: SpanId,
    ) -> Option<Expression> {
        Some(match conversion {
            Conversion::Same | Conversion::Unit => value,
            Conversion::Char => bridge("platformChar", unlabelled(vec![value])),
            Conversion::Count => match handing {
                Handing::Call(location) => bridge(
                    "platformCount",
                    vec![Argument::unlabelled(value), located(location)],
                )
                .tried(),
                Handing::Entry => bridge(
                    "platformCount",
                    vec![Argument {
                        label: Some("entering".to_owned()),
                        value,
                    }],
                ),
            },
            Conversion::Text => bridge("platformText", unlabelled(vec![value])),
            Conversion::Measure => Expression::TypeName(measure()).call(vec![value]),
            Conversion::Data => bridge("platformData", unlabelled(vec![value])),
            Conversion::Optional(inner) => {
                let held = held(ty)?;
                if matches!(**inner, Conversion::Same) {
                    return Some(value);
                }
                let closure = self.converting(inner, held, Direction::ToPlatform(handing), span)?;
                value.member("map").call(vec![closure]).tried()
            }
            Conversion::Sequence(inner) => {
                let element = held(ty)?;
                let closure =
                    self.converting(inner, element, Direction::ToPlatform(handing), span)?;
                bridge("platformArray", unlabelled(vec![value, closure])).tried()
            }
            Conversion::Raw {
                adt,
                platform,
                kind,
            } => {
                let field = self.raw_field(*adt, span)?;
                let made = Expression::TypeName(self.module.framework_type(platform, Some(span))?)
                    .call_with(vec![Argument {
                        label: Some("rawValue".to_owned()),
                        value: value.member(&field),
                    }]);
                let of = Argument {
                    label: Some("of".to_owned()),
                    value: Expression::Literal(Literal::String(platform.written())),
                };
                match (kind, handing) {
                    (RawKind::Options, _) => made,
                    (RawKind::Enumeration, Handing::Call(location)) => bridge(
                        "raw",
                        vec![Argument::unlabelled(made), of, located(location)],
                    )
                    .tried(),
                    (RawKind::Enumeration, Handing::Entry) => bridge(
                        "raw",
                        vec![
                            Argument {
                                label: Some("entering".to_owned()),
                                value: made,
                            },
                            of,
                        ],
                    ),
                }
            }
            Conversion::Cases {
                platform, cases, ..
            } => {
                let platform_type = self.module.framework_type(platform, Some(span))?;
                Expression::Subscript {
                    base: Box::new(Expression::Array(
                        cases
                            .iter()
                            .map(|case| Expression::TypeName(platform_type.clone()).member(case))
                            .collect(),
                    )),
                    index: Box::new(value.member(crate::items::adts::VARIANT)),
                }
            }
            Conversion::Record {
                adt,
                platform,
                members,
            } => {
                let fields = self.record_fields(*adt, span)?;
                let mut arguments = Vec::new();
                for member in members {
                    let field = fields.variants.first()?.fields.get(member.field)?;
                    let read = value.clone().member(&field_name(field, member.field));
                    arguments.push(Argument {
                        label: Some(member.name.clone()),
                        value: self.platform_value(
                            &member.conversion,
                            read,
                            &field.ty,
                            handing,
                            span,
                        )?,
                    });
                }
                Expression::TypeName(self.module.framework_type(platform, Some(span))?)
                    .call_with(arguments)
            }
            Conversion::Tuple(parts) => {
                let mut handed = Vec::new();
                for (index, (part, part_type)) in parts.iter().zip(tuple_parts(ty)?).enumerate() {
                    let read = value.clone().member(&index.to_string());
                    handed.push(self.platform_value(part, read, part_type, handing, span)?);
                }
                Expression::Tuple(handed)
            }
            Conversion::Throws(_) => {
                self.module
                    .error(span, "rydshift: what a binding throws is handed to nothing");
                return None;
            }
            Conversion::Callback { .. } | Conversion::Built(_) => {
                self.module.error(
                    span,
                    "rydshift: a closure is handed to the platform only as a binding's argument",
                );
                return None;
            }
            Conversion::Future => return self.future_elsewhere(span),
        })
    }

    /// `value`, which Swift gave, as the Rust type `ty`.
    pub(super) fn rust_value(
        &mut self,
        conversion: &Conversion,
        value: Expression,
        ty: &Type,
        span: SpanId,
    ) -> Option<Expression> {
        Some(match conversion {
            Conversion::Same | Conversion::Unit => value,
            Conversion::Char => bridge("rustChar", unlabelled(vec![value])),
            Conversion::Count => bridge("rustCount", unlabelled(vec![value])),
            Conversion::Text => bridge("rustText", unlabelled(vec![value])),
            Conversion::Measure => {
                Expression::TypeName(SwiftType::named("Swift", &["Double"])).call(vec![value])
            }
            Conversion::Data => bridge("rustData", unlabelled(vec![value])),
            Conversion::Optional(inner) => {
                if matches!(**inner, Conversion::Same) {
                    return Some(value);
                }
                let closure = self.converting(inner, held(ty)?, Direction::FromPlatform, span)?;
                value.member("map").call(vec![closure]).tried()
            }
            Conversion::Sequence(inner) => {
                let closure = self.converting(inner, held(ty)?, Direction::FromPlatform, span)?;
                // What a framework's array was made with is not Rust's to say: the vector's
                // capacity is unknown.
                let growth =
                    Expression::TypeName(Runtime::VecGrowth.ty(Vec::new())).member("unknown");
                bridge("rustVec", unlabelled(vec![value, growth, closure])).tried()
            }
            Conversion::Raw { adt, .. } => {
                let fields = self.record_fields(*adt, span)?;
                let field = fields.variants.first()?.fields.first()?;
                Expression::TypeName(self.ty(ty, span)?).call_with(vec![Argument {
                    label: field.name.clone(),
                    value: value.member("rawValue"),
                }])
            }
            Conversion::Cases {
                adt,
                platform,
                cases,
            } => {
                let platform_type = self.module.framework_type(platform, Some(span))?;
                let rust_type = self.ty(ty, span)?;
                let fields = self.record_fields(*adt, span)?;
                bridge(
                    "cased",
                    vec![
                        Argument::unlabelled(value),
                        Argument::unlabelled(Expression::Array(
                            cases
                                .iter()
                                .map(|case| {
                                    Expression::TypeName(platform_type.clone()).member(case)
                                })
                                .collect(),
                        )),
                        Argument::unlabelled(Expression::Array(
                            fields
                                .variants
                                .iter()
                                .map(|variant| {
                                    Expression::TypeName(rust_type.clone()).member(&variant.name)
                                })
                                .collect(),
                        )),
                        Argument {
                            label: Some("of".to_owned()),
                            value: Expression::Literal(Literal::String(platform.written())),
                        },
                    ],
                )
            }
            Conversion::Record { adt, members, .. } => {
                let fields = self.record_fields(*adt, span)?;
                let mut arguments = Vec::new();
                for member in members {
                    let field = fields.variants.first()?.fields.get(member.field)?;
                    let read = value.clone().member(&member.name);
                    arguments.push(Argument {
                        label: field.name.clone(),
                        value: self.rust_value(&member.conversion, read, &field.ty, span)?,
                    });
                }
                Expression::TypeName(self.ty(ty, span)?).call_with(arguments)
            }
            Conversion::Tuple(parts) => {
                let mut given = Vec::new();
                for (index, (part, part_type)) in parts.iter().zip(tuple_parts(ty)?).enumerate() {
                    let read = value.clone().member(&index.to_string());
                    given.push(self.rust_value(part, read, part_type, span)?);
                }
                Expression::Tuple(given)
            }
            Conversion::Throws(_) => {
                self.module.error(
                    span,
                    "rydshift: what a binding throws is given only by the binding itself",
                );
                return None;
            }
            Conversion::Callback { .. } | Conversion::Built(_) => {
                self.module
                    .error(span, "rydshift: the platform gives a binding no closure");
                return None;
            }
            Conversion::Future => return self.future_elsewhere(span),
        })
    }

    fn future_elsewhere<T>(&self, span: SpanId) -> Option<T> {
        self.module.error(
            span,
            "rydshift: a Rust future crosses to the platform only as a binding's argument",
        );
        None
    }

    /// The Swift type of what `conversion` makes of a value of the Rust type `ty` for Swift.
    pub(super) fn platform_type(
        &self,
        conversion: &Conversion,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftType> {
        Some(match conversion {
            Conversion::Same => self.ty(ty.peel_references(), span)?,
            Conversion::Char => SwiftType::named("Swift", &["Character"]),
            Conversion::Unit => SwiftType::unit(),
            Conversion::Count => SwiftType::named("Swift", &["Int"]),
            Conversion::Text => SwiftType::named("Swift", &["String"]),
            Conversion::Measure => measure(),
            Conversion::Data => SwiftType::named("Foundation", &["Data"]),
            Conversion::Optional(inner) => SwiftType::Named {
                path: vec!["Swift".to_owned(), "Optional".to_owned()],
                arguments: vec![self.platform_type(inner, held(ty)?, span)?],
            },
            Conversion::Sequence(inner) => SwiftType::Named {
                path: vec!["Swift".to_owned(), "Array".to_owned()],
                arguments: vec![self.platform_type(inner, held(ty)?, span)?],
            },
            Conversion::Raw { platform, .. }
            | Conversion::Cases { platform, .. }
            | Conversion::Record { platform, .. } => {
                self.module.framework_type(platform, Some(span))?
            }
            Conversion::Throws(inner) => {
                let value = match ty {
                    Type::Std(StdType::Result, arguments) => arguments.first()?,
                    _ => return None,
                };
                self.platform_type(inner, value, span)?
            }
            Conversion::Future => return self.future_elsewhere(span),
            Conversion::Tuple(parts) => SwiftType::Tuple(
                parts
                    .iter()
                    .zip(tuple_parts(ty)?)
                    .map(|(part, part_type)| self.platform_type(part, part_type, span))
                    .collect::<Option<_>>()?,
            ),
            Conversion::Built(builder) => SwiftType::Function {
                params: Vec::new(),
                throws: None,
                output: Box::new(self.module.built_type(ty, builder, Some(span))?),
            },
            Conversion::Callback {
                arguments, output, ..
            } => {
                let (params, given) = callback_signature(ty)?;
                let mut platform = Vec::new();
                for (conversion, param) in arguments.iter().zip(params) {
                    platform.push(self.platform_type(conversion, param, span)?);
                }
                SwiftType::Function {
                    params: platform,
                    throws: None,
                    output: Box::new(self.platform_type(output, given, span)?),
                }
            }
        })
    }

    /// `{ (value: T) throws(Panic) -> U in return converted }`, which converts what an
    /// optional, a vector or a slice of `ty` holds, each way.
    fn converting(
        &mut self,
        conversion: &Conversion,
        ty: &Type,
        direction: Direction<'_>,
        span: SpanId,
    ) -> Option<Expression> {
        let rust = self.ty(ty.peel_references(), span)?;
        let platform = self.platform_type(conversion, ty, span)?;
        let name = self.fresh("held");
        let held = Expression::Name(name.clone());
        let (from, to, converted) = match direction {
            Direction::ToPlatform(handing) => (
                rust,
                platform,
                self.platform_value(conversion, held, ty, handing, span)?,
            ),
            Direction::FromPlatform => {
                (platform, rust, self.rust_value(conversion, held, ty, span)?)
            }
        };
        Some(Expression::Closure {
            params: vec![(name, from)],
            throws: Some(panics()),
            output: to,
            body: vec![Statement::Return(Some(converted))],
        })
    }

    /// The name of the one field of the struct `adt` that holds a raw value.
    fn raw_field(&self, adt: SymbolId, span: SpanId) -> Option<String> {
        let fields = self.record_fields(adt, span)?;
        let field = fields.variants.first()?.fields.first()?;
        Some(field_name(field, 0))
    }

    /// The fields of the struct or the variants of the enum `adt`.
    fn record_fields(&self, adt: SymbolId, span: SpanId) -> Option<&'ir Fields> {
        let fields = self
            .module
            .context
            .index
            .adt(adt)
            .and_then(|adt| adt.fields())
            .filter(|fields| matches!(fields.kind, AdtKind::Struct | AdtKind::Enum));
        if fields.is_none() {
            self.module.error(
                span,
                "rydshift: an Apple binding's value is of a type the crate does not declare",
            );
        }
        fields
    }
}

/// What the closure a box of `ty` holds takes and gives: `Box<dyn FnMut(A) -> R>`.
pub(super) fn callback_signature(ty: &Type) -> Option<(&[Type], &Type)> {
    let Type::Std(StdType::Box, held) = ty.peel_references() else {
        return None;
    };
    let Some(Type::Function { params, output, .. }) = held.first() else {
        return None;
    };
    Some((params, output))
}

/// Which way a value crosses.
#[derive(Clone, Copy)]
enum Direction<'location> {
    ToPlatform(Handing<'location>),
    FromPlatform,
}
