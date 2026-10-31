//! Values of structs and enums, of the crate's and of the standard library's: building them,
//! reading their fields, and the patterns that take them apart.

use rydshift_ir::adt::{AdtKind, Variant};
use rydshift_ir::constructor::{StdConstructor, TaggedVariant};
use rydshift_ir::expression::Expression;
use rydshift_ir::pattern::Pattern;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::Lowering;
use super::patterns::Matched;
use crate::items::{VARIANT, accessor, field_name};
use crate::runtime::{Runtime, panic_type};
use crate::swift::{Argument, Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::substituted;

/// The value of `declared`, a variant of a type of `kind` written `swift_type`, made of `fields`,
/// each its index among the variant's and its value, in their declared order.
fn built(
    kind: AdtKind,
    declared: &Variant,
    swift_type: SwiftType,
    fields: Vec<(usize, SwiftExpression)>,
) -> SwiftExpression {
    let arguments: Vec<Argument> = fields
        .into_iter()
        .map(|(index, value)| Argument {
            label: declared
                .fields
                .get(index)
                .and_then(|field| field.name.clone()),
            value,
        })
        .collect();
    let callee = match kind {
        AdtKind::Struct => SwiftExpression::TypeName(swift_type),
        AdtKind::Enum if arguments.is_empty() => {
            return SwiftExpression::TypeName(swift_type).member(&declared.name);
        }
        AdtKind::Enum => SwiftExpression::TypeName(swift_type).member(&declared.name),
    };
    SwiftExpression::Call {
        callee: Box::new(callee),
        arguments,
    }
}

/// A variant of a struct or an enum of the crate's: the type, and which of its variants.
#[derive(Clone, Copy)]
pub(crate) struct VariantOf {
    pub(crate) symbol: SymbolId,
    pub(crate) variant: usize,
}

impl<'ir> Lowering<'ir, '_> {
    /// The Swift member of the field `field` of `variant` of the type `symbol`: a struct's
    /// property, or the accessor of an enum's variant.
    pub(crate) fn field_member(
        &self,
        symbol: SymbolId,
        variant: usize,
        field: usize,
        span: SpanId,
    ) -> Option<String> {
        let found = self.module.context.index.adt(symbol).and_then(|adt| {
            let fields = adt.fields()?;
            let declared = fields.variants.get(variant)?;
            let member = match fields.kind {
                AdtKind::Struct => field_name(declared.fields.get(field)?, field),
                AdtKind::Enum => accessor(declared, field),
            };
            Some(member)
        });
        if found.is_none() {
            self.module.error(
                span,
                "rydshift: a field of a type the crate does not declare",
            );
        }
        found
    }

    /// A value of the variant `variant` of the type `symbol`, of the type `ty`, its fields
    /// evaluated in Rust's order; with `base`, the rest of it taken from that value.
    pub(crate) fn construct(
        &mut self,
        VariantOf { symbol, variant }: VariantOf,
        fields: &'ir [(usize, Expression)],
        base: Option<&'ir Expression>,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let (kind, declared) = self.declared_variant(VariantOf { symbol, variant }, span)?;
        let swift_type = self.ty(ty, span)?;
        let mut values = self.operands(fields.iter().map(|(_, value)| value), out)?;
        // Swift builds a value from its fields in their declared order, and Rust evaluates them
        // in the order they are written: each is held first, where those differ.
        let in_order = fields.windows(2).all(|pair| match pair {
            [first, second] => first.0 < second.0,
            _ => true,
        });
        if !in_order || base.is_some() {
            for value in &mut values {
                if !self.settled(value) {
                    *value = self.spill(value.clone(), out);
                }
            }
        }
        if let Some(base) = base {
            let base = self.value(base, out)?;
            let name = self.fresh("updated");
            out.push(Statement::Var {
                name: name.clone(),
                ty: Some(swift_type),
                value: Some(base),
            });
            for ((index, _), value) in fields.iter().zip(values) {
                let field = declared.fields.get(*index)?;
                out.push(Statement::Assign {
                    target: SwiftExpression::name(&name).member(&field_name(field, *index)),
                    value,
                });
            }
            return Some(SwiftExpression::Name(name));
        }
        let mut ordered: Vec<(usize, SwiftExpression)> =
            fields.iter().map(|(index, _)| *index).zip(values).collect();
        ordered.sort_by_key(|(index, _)| *index);
        Some(built(kind, declared, swift_type, ordered))
    }

    /// The constructor of the variant `variant` of the type `symbol` as a value of `ty`, a
    /// function of its fields in their declared order: a closure that builds the variant.
    pub(crate) fn constructor_value(
        &mut self,
        variant: VariantOf,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Type::Function { params, output, .. } = ty else {
            self.module.error(
                span,
                "rydshift: a constructor as a value of no function's type",
            );
            return None;
        };
        let (kind, declared) = self.declared_variant(variant, span)?;
        let mut taken = Vec::new();
        let mut fields = Vec::new();
        for (index, param) in params.iter().enumerate() {
            let name = self.fresh(&format!("field{index}"));
            taken.push((name.clone(), self.ty(param, span)?));
            fields.push((index, SwiftExpression::Name(name)));
        }
        let output = self.ty(output, span)?;
        Some(SwiftExpression::Closure {
            params: taken,
            throws: Some(panic_type()),
            body: vec![Statement::Return(Some(built(
                kind,
                declared,
                output.clone(),
                fields,
            )))],
            output,
        })
    }

    /// The kind of the type `symbol` and its variant `variant`, as the crate declares them.
    fn declared_variant(
        &self,
        VariantOf { symbol, variant }: VariantOf,
        span: SpanId,
    ) -> Option<(AdtKind, &'ir Variant)> {
        let declared = self
            .module
            .context
            .index
            .adt(symbol)
            .and_then(|adt| adt.fields())
            .and_then(|adt_fields| Some((adt_fields.kind, adt_fields.variants.get(variant)?)));
        if declared.is_none() {
            self.module.error(
                span,
                "rydshift: a value of a type the crate does not declare",
            );
        }
        declared
    }

    /// A value of a type of the standard library built by `constructor`.
    pub(crate) fn construct_std(
        &mut self,
        constructor: &StdConstructor,
        fields: &'ir [Expression],
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let values = self.operands(fields.iter(), out)?;
        let case = |name: &str, values: Vec<SwiftExpression>, lowering: &mut Self| {
            let swift_type = lowering.ty(ty, span)?;
            let case = SwiftExpression::TypeName(swift_type).member(name);
            Some(if values.is_empty() {
                case
            } else {
                case.call(values)
            })
        };
        match constructor {
            StdConstructor::OptionSome => case("some", values, self),
            StdConstructor::OptionNone => case("none", values, self),
            StdConstructor::ResultOk => case("ok", values, self),
            StdConstructor::ResultErr => case("err", values, self),
            StdConstructor::Tagged(TaggedVariant::PollReady) => case("ready", values, self),
            StdConstructor::Tagged(TaggedVariant::PollPending) => case("pending", values, self),
            StdConstructor::FmtError => Some(Runtime::FmtError.value().call(Vec::new())),
            StdConstructor::OrderingLess
            | StdConstructor::OrderingEqual
            | StdConstructor::OrderingGreater => Some(
                Runtime::Ordering
                    .value()
                    .member(ordering_case(constructor)?),
            ),
            // A failed comparison's kind is the comparison, as its message writes it.
            StdConstructor::AssertEq => Some(comparison("==")),
            StdConstructor::AssertNe => Some(comparison("!=")),
            StdConstructor::AssertMatch => Some(comparison("matches")),
            StdConstructor::Reverse => {
                Some(SwiftExpression::TypeName(self.ty(ty, span)?).call(values))
            }
            StdConstructor::Alignment(_)
            | StdConstructor::RangeFull
            | StdConstructor::PhantomData
            | StdConstructor::Tagged(_)
            | StdConstructor::EntryOccupied(_)
            | StdConstructor::EntryVacant(_) => self
                .module
                .unsupported(Some(span), "this value of the standard library"),
        }
    }

    /// What a pattern of a struct or an enum of the crate's asks of `place`, a value of `ty`.
    pub(crate) fn adt_pattern(
        &mut self,
        VariantOf { symbol, variant }: VariantOf,
        fields: &'ir [(usize, Pattern)],
        ty: &Type,
        place: SwiftExpression,
        span: SpanId,
        matched: &mut Matched,
    ) -> Option<()> {
        let Some(adt) = self.module.context.index.adt(symbol) else {
            self.module.error(
                span,
                "rydshift: a pattern of a type the crate does not declare",
            );
            return None;
        };
        let Some((kind, declared)) = adt
            .fields()
            .and_then(|adt_fields| Some((adt_fields.kind, adt_fields.variants.get(variant)?)))
        else {
            return self.module.unsupported(
                Some(span),
                "a pattern of a type whose values stay in an island",
            );
        };
        let arguments: &[Type] = if let Type::Adt(_, arguments) = ty.peel_references() {
            arguments
        } else {
            &[]
        };
        if kind == AdtKind::Enum {
            matched.condition(SwiftExpression::Binary {
                operator: "==",
                lhs: Box::new(place.clone().member(VARIANT)),
                rhs: Box::new(SwiftExpression::index(variant)),
            });
        }
        for (index, pattern) in fields {
            let Some(field) = declared.fields.get(*index) else {
                self.module.error(
                    span,
                    "rydshift: a pattern of a field its type does not declare",
                );
                return None;
            };
            let member = match kind {
                AdtKind::Struct => field_name(field, *index),
                AdtKind::Enum => accessor(declared, *index),
            };
            let field_type = substituted(&field.ty, &adt.generics.params, arguments);
            self.pattern(
                pattern,
                place.clone().member(&member),
                &field_type,
                span,
                matched,
            )?;
        }
        Some(())
    }

    /// What a pattern of `Option` or `Result` asks of `place`, a value of `ty`.
    pub(crate) fn std_pattern(
        &mut self,
        constructor: &StdConstructor,
        fields: &'ir [(usize, Pattern)],
        ty: &Type,
        place: SwiftExpression,
        span: SpanId,
        matched: &mut Matched,
    ) -> Option<()> {
        let arguments = if let Type::Std(_, arguments) = ty.peel_references() {
            arguments.clone()
        } else {
            Vec::new()
        };
        let nil = || SwiftExpression::Literal(crate::swift::Literal::Nil);
        let (condition, payload, payload_type) = match constructor {
            StdConstructor::OptionSome => (
                SwiftExpression::Binary {
                    operator: "!=",
                    lhs: Box::new(place.clone()),
                    rhs: Box::new(nil()),
                },
                Some(SwiftExpression::Forced(Box::new(place))),
                arguments.first().cloned(),
            ),
            StdConstructor::OptionNone => (
                SwiftExpression::Binary {
                    operator: "==",
                    lhs: Box::new(place),
                    rhs: Box::new(nil()),
                },
                None,
                None,
            ),
            StdConstructor::ResultOk => (
                place.clone().member("isOk"),
                Some(place.member("okValue")),
                arguments.first().cloned(),
            ),
            StdConstructor::ResultErr => (
                SwiftExpression::Prefix {
                    operator: "!",
                    operand: Box::new(place.clone().member("isOk")),
                },
                Some(place.member("errValue")),
                arguments.get(1).cloned(),
            ),
            StdConstructor::Tagged(TaggedVariant::PollReady) => (
                place.clone().member("isReady"),
                Some(place.member("readyValue")),
                arguments.first().cloned(),
            ),
            StdConstructor::Tagged(TaggedVariant::PollPending) => {
                (place.member("isPending"), None, None)
            }
            StdConstructor::OrderingLess
            | StdConstructor::OrderingEqual
            | StdConstructor::OrderingGreater => (
                SwiftExpression::Binary {
                    operator: "==",
                    lhs: Box::new(place),
                    rhs: Box::new(
                        Runtime::Ordering
                            .value()
                            .member(ordering_case(constructor)?),
                    ),
                },
                None,
                None,
            ),
            // A struct of no fields: its one value is every value of its type.
            StdConstructor::FmtError | StdConstructor::PhantomData | StdConstructor::RangeFull => {
                return Some(());
            }
            StdConstructor::Alignment(_)
            | StdConstructor::AssertEq
            | StdConstructor::AssertNe
            | StdConstructor::AssertMatch
            | StdConstructor::Reverse
            | StdConstructor::Tagged(_)
            | StdConstructor::EntryOccupied(_)
            | StdConstructor::EntryVacant(_) => {
                return self
                    .module
                    .unsupported(Some(span), "a pattern of this type of the standard library");
            }
        };
        matched.condition(condition);
        for (_, pattern) in fields {
            let (Some(payload), Some(payload_type)) = (payload.clone(), payload_type.clone())
            else {
                self.module.error(
                    span,
                    "rydshift: a pattern of a payload its variant does not hold",
                );
                return None;
            };
            self.pattern(pattern, payload, &payload_type, span, matched)?;
        }
        Some(())
    }
}

/// `text`, the comparison of a failed `assert_eq!`, `assert_ne!` or `assert_matches!`.
fn comparison(text: &str) -> SwiftExpression {
    SwiftExpression::Typed {
        literal: crate::swift::Literal::String(text.to_owned()),
        ty: crate::swift::Type::named("Swift", &["StaticString"]),
    }
}

/// The case of the runtime's `Ordering` that `constructor`, one of `Ordering`'s, is.
fn ordering_case(constructor: &StdConstructor) -> Option<&'static str> {
    match constructor {
        StdConstructor::OrderingLess => Some("Less"),
        StdConstructor::OrderingEqual => Some("Equal"),
        StdConstructor::OrderingGreater => Some("Greater"),
        StdConstructor::OptionSome
        | StdConstructor::OptionNone
        | StdConstructor::ResultOk
        | StdConstructor::ResultErr
        | StdConstructor::Alignment(_)
        | StdConstructor::AssertEq
        | StdConstructor::AssertNe
        | StdConstructor::AssertMatch
        | StdConstructor::Reverse
        | StdConstructor::RangeFull
        | StdConstructor::PhantomData
        | StdConstructor::FmtError
        | StdConstructor::Tagged(_)
        | StdConstructor::EntryOccupied(_)
        | StdConstructor::EntryVacant(_) => None,
    }
}
