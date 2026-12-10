//! Copies of values that hold a closure a clone makes again. Swift copies a value as Rust does,
//! but a Swift closure shares what it captured, so each such closure in a copy is made again
//! from copies of what it holds, and what holds it is built again around the copies.

use rydshift_ir::adt::{AdtKind, Opaque, Representation};
use rydshift_ir::call::{ConstArgument, Proof};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::body::adts::built;
use crate::body::expressions::tuple_field;
use crate::island::wire::HANDLE;
use crate::items::adts::held_for_call;
use crate::items::{VARIANT, accessor, field_name};
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Argument, Expression as SwiftExpression, Literal, Statement};
use crate::types::holds_remade;

impl<'ir> Lowering<'ir, '_> {
    /// A copy of `operand`, whose parts of the types `bound` names are `Copy` through a bound in
    /// scope.
    pub(in crate::body) fn copied(
        &mut self,
        operand: &'ir Expression,
        bound: &'ir [Proof],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let value = self.value(operand, out)?;
        self.copy_of(value, &operand.ty, bound, span, out)
    }

    /// A copy of `value`, of `ty`: the value, which Swift copies, but for each closure in it that
    /// a clone makes again, which is made again from copies of what it holds, and each part of a
    /// type `bound` names, which the witness of its bound copies.
    pub(in crate::body) fn copy_of(
        &mut self,
        value: SwiftExpression,
        ty: &Type,
        bound: &[Proof],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if let Some(proof) = bound.iter().find(|proof| proof.trait_ref.self_ty == *ty) {
            let witness = self.module.witness_type(proof, span)?;
            return Some(
                SwiftExpression::TypeName(witness)
                    .member("copy")
                    .call(vec![value]),
            );
        }
        if !holds_remade(ty)
            && !self.holds_kept(ty)
            && !bound
                .iter()
                .any(|proof| holds(ty, &proof.trait_ref.self_ty))
        {
            return Some(value);
        }
        match ty {
            Type::Function { .. } => Some(value.member("copied").call(Vec::new())),
            Type::Tuple(parts) => {
                let tuple = self.settle_copied(value, out);
                let single = parts.len() == 1;
                let mut copies = Vec::new();
                for (index, part) in parts.iter().enumerate() {
                    let field = tuple_field(tuple.clone(), index, single);
                    copies.push(self.copy_of(field, part, bound, span, out)?);
                }
                Some(if single {
                    Runtime::Tuple1.value().call(copies)
                } else {
                    SwiftExpression::Tuple(copies)
                })
            }
            Type::Array { element, .. } => {
                let each = self.copying(element, bound, span)?;
                Some(value.member("map").call(vec![each]).tried())
            }
            Type::Std(StdType::Option, parts) if let Some(held) = parts.first() => {
                let each = self.copying(held, bound, span)?;
                Some(value.member("map").call(vec![each]).tried())
            }
            Type::Std(StdType::Result, parts) if let [ok, err] = parts.as_slice() => {
                let oks = self.copying(ok, bound, span)?;
                let errs = self.copying(err, bound, span)?;
                Some(
                    value
                        .member("map")
                        .call(vec![oks])
                        .tried()
                        .member("mapErr")
                        .call(vec![errs])
                        .tried(),
                )
            }
            // A `ManuallyDrop` is the value it holds.
            Type::Std(StdType::ManuallyDrop, parts) if let Some(held) = parts.first() => {
                self.copy_of(value, held, bound, span, out)
            }
            // A `Reverse` holds its value at `_0`, and a bound and a poll map what they hold.
            Type::Std(StdType::Reverse, parts) if let Some(held) = parts.first() => {
                let copied = self.copy_of(value.member("_0"), held, bound, span, out)?;
                Some(SwiftExpression::TypeName(self.ty(ty, span)?).call(vec![copied]))
            }
            Type::Std(StdType::Bound | StdType::Poll, parts) if let Some(held) = parts.first() => {
                let each = self.copying(held, bound, span)?;
                Some(value.member("map").call(vec![each]).tried())
            }
            // A copy of a shared borrow borrows the same value.
            Type::Reference { mutable: false, .. } => Some(value),
            Type::Adt(symbol, arguments, constants) => {
                self.copied_adt(value, (*symbol, arguments, constants), ty, bound, span, out)
            }
            // What holds a closure a copy makes again only through a bound is copied as Swift
            // copies it where the closure is not such a closure.
            Type::Std(..) if !holds_remade(ty) => Some(value),
            // Of the standard library's other types, only these are `Copy` while they hold what
            // they are generic at; a `&mut` and a slice are never copied.
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Slice(_)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::TraitObject(_)
            | Type::Host(_) => {
                self.module.error(
                    span,
                    "rydshift: a copy of a value of a type that is not `Copy` while it holds a closure a copy makes again",
                );
                None
            }
        }
    }

    /// Whether a value of `ty`, which is `Copy`, holds a value of a type that stays in an island,
    /// which each copy copies there.
    fn holds_kept(&self, ty: &Type) -> bool {
        match ty {
            Type::Adt(symbol, arguments, constants) => {
                self.module.context.index.adt(*symbol).is_some_and(|adt| {
                    match &adt.representation {
                        Representation::Opaque(_) => true,
                        Representation::Fields(fields) => fields
                            .variants
                            .iter()
                            .flat_map(|variant| &variant.fields)
                            .any(|field| {
                                self.holds_kept(&adt.field_type(&field.ty, arguments, constants))
                            }),
                    }
                })
            }
            Type::Tuple(parts) | Type::Std(_, parts) => {
                parts.iter().any(|part| self.holds_kept(part))
            }
            Type::Array { element, .. } => self.holds_kept(element),
            // A copy of a borrow borrows the same value.
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => false,
        }
    }

    /// `value` as a constant the copies of its parts read.
    fn settle_copied(
        &mut self,
        value: SwiftExpression,
        out: &mut Vec<Statement>,
    ) -> SwiftExpression {
        if self.settled(&value) {
            value
        } else {
            self.spill(value, out)
        }
    }

    /// The closure that copies a value of `ty`, which a map hands each.
    fn copying(&mut self, ty: &Type, bound: &[Proof], span: SpanId) -> Option<SwiftExpression> {
        let name = self.fresh("copying");
        let mut body = Vec::new();
        let copy = self.copy_of(SwiftExpression::name(&name), ty, bound, span, &mut body)?;
        body.push(Statement::Return(Some(copy)));
        let swift_type = self.ty(ty, span)?;
        Some(SwiftExpression::Closure {
            params: vec![(name, swift_type.clone())],
            throws: Some(panics()),
            output: swift_type,
            body,
        })
    }

    /// A copy of `value`, of `ty`, a struct or an enum `symbol` of the crate's at `arguments` and
    /// `constants`: the variant it is, built again of copies of its fields.
    fn copied_adt(
        &mut self,
        value: SwiftExpression,
        (symbol, arguments, constants): (SymbolId, &[Type], &[ConstArgument]),
        ty: &Type,
        bound: &[Proof],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let context = self.module.context;
        let Some(adt) = context.index.adt(symbol) else {
            self.module.error(
                span,
                "rydshift: a copy of a type the crate does not declare",
            );
            return None;
        };
        let fields = match &adt.representation {
            Representation::Fields(fields) => fields,
            // A value that stays in the island is copied there, into a place of its own.
            Representation::Opaque(
                opaque @ Opaque {
                    copy: Some(copy), ..
                },
            ) => {
                let handle = self
                    .module
                    .island_copy(copy, held_for_call(opaque, value))?;
                return Some(
                    SwiftExpression::TypeName(self.ty(ty, span)?).call_with(vec![Argument {
                        label: Some(HANDLE.to_owned()),
                        value: handle,
                    }]),
                );
            }
            Representation::Opaque(Opaque { copy: None, .. }) => {
                self.module
                    .error(span, "rydshift: a copied value an island keeps has no copy");
                return None;
            }
        };
        let swift_type = self.ty(ty, span)?;
        let source = self.settle_copied(value, out);
        if fields.kind == AdtKind::Struct {
            let Some(variant) = fields.variants.first() else {
                self.module
                    .error(span, "rydshift: a struct with no variant");
                return None;
            };
            let mut copies = Vec::new();
            for (index, field) in variant.fields.iter().enumerate() {
                let read = source.clone().member(&field_name(field, index));
                let field_type = adt.field_type(&field.ty, arguments, constants);
                copies.push((index, self.copy_of(read, &field_type, bound, span, out)?));
            }
            return Some(built(AdtKind::Struct, variant, swift_type, copies, None));
        }
        // An enum's copy is made in the arm of the variant it is, the last arm every other.
        let copy = self.fresh("copy");
        let mut arms = Vec::new();
        for variant in &fields.variants {
            let mut body = Vec::new();
            let mut copies = Vec::new();
            for (index, field) in variant.fields.iter().enumerate() {
                let read = source.clone().member(&accessor(variant, index));
                let field_type = adt.field_type(&field.ty, arguments, constants);
                copies.push((
                    index,
                    self.copy_of(read, &field_type, bound, span, &mut body)?,
                ));
            }
            body.push(Statement::Assign {
                target: SwiftExpression::name(&copy),
                value: built(AdtKind::Enum, variant, swift_type.clone(), copies, None),
            });
            arms.push(body);
        }
        let Some(last) = arms.pop() else {
            self.module
                .error(span, "rydshift: a copy of an enum with no variant");
            return None;
        };
        out.push(Statement::Let {
            name: copy.clone(),
            ty: Some(swift_type),
            value: None,
        });
        if arms.is_empty() {
            out.extend(last);
        } else {
            out.push(Statement::Switch {
                value: source.member(VARIANT),
                cases: (0_u128..)
                    .zip(arms)
                    .map(|(position, body)| {
                        (
                            Literal::Integer {
                                magnitude: position,
                                negative: false,
                            },
                            body,
                        )
                    })
                    .collect(),
                default: last,
            });
        }
        Some(SwiftExpression::name(&copy))
    }
}

/// Whether a value of `ty` holds one of `part`, by value: what a reference refers to is shared by
/// its copy.
fn holds(ty: &Type, part: &Type) -> bool {
    if ty == part {
        return true;
    }
    match ty {
        Type::Tuple(parts) | Type::Adt(_, parts, _) | Type::Std(_, parts) => {
            parts.iter().any(|held| holds(held, part))
        }
        Type::Array { element, .. } => holds(element, part),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Host(_) => false,
    }
}
