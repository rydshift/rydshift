//! A compound assignment of the standard library's: through the record of a bound, a vtable or
//! a wrapper's impl, text pushed onto a string, a number computed in place, and the operator of a
//! time or an address written back to its place.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Proof;
use rydshift_ir::expression::Expression;
use rydshift_ir::operator::BinaryOp;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::javascript::ReferenceField;
use super::super::super::runtime::methods::StrMethod;
use super::super::super::runtime::trait_records::{TraitMethod, TraitRecordMember};
use super::super::records::fixed::fixed_namespace;
use super::super::records::operators::cow_add_member;
use crate::expressions::construction::binary::OperatorDispatch;

impl<'a> TsCodegen<'_, 'a> {
    /// `AddAssign::add_assign(&mut target, value)` and its like: the target is read through
    /// its reference, combined, and written back.
    pub(crate) fn compound_assign_call(
        &self,
        op: BinaryOp,
        impls: &[Proof],
        arguments: &[&Expression],
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let (Some(receiver), Some(operand), Some(argument)) =
            (values.next(), values.next(), arguments.first())
        else {
            return self.rejected(span, "rydshift: compound assignment without its operands");
        };
        let target_ty = argument.ty.peel_references();
        // A type parameter assigns through the record of its bound, a trait object through the
        // record of its vtable, and a `Wrapping` or a `Saturating` through the record of its
        // impl, whose operator is its integer's function.
        if matches!(
            target_ty,
            Type::Parameter(_)
                | Type::Projection { .. }
                | Type::TraitObject(_)
                | Type::Std(StdType::Wrapping | StdType::Saturating, _)
        ) {
            let (Some(record), Some(method)) = (
                impls
                    .first()
                    .and_then(|proof| self.trait_record(proof, span)),
                TraitMethod::of_assign(op),
            ) else {
                return self.rejected(span, "rydshift: compound assignment without its record");
            };
            return self
                .js
                .call(self.js.member(record, method.as_str()), [receiver, operand]);
        }
        // A `Cow<str>` lent mutably as the object itself takes what its `+` appends in place.
        if op == BinaryOp::Add
            && let Type::Std(StdType::Cow, parts) = target_ty
            && parts.first() == Some(&Type::Str)
            && !self.reference_is_boxed(target_ty)
        {
            let name = self.spill("target", receiver, &argument.ty);
            let member = cow_add_member(arguments.get(1).map(|right| right.ty.peel_references()));
            let added = self.js.call(
                self.js.member(
                    self.runtime_member(self.string_namespace(), member.as_str()),
                    TraitMethod::Add.as_str(),
                ),
                [self.js.ident(&name), operand],
            );
            return self.js.call(
                self.runtime(RuntimeValue::AssignInPlace),
                [self.js.ident(&name), added],
            );
        }
        let name = self.spill("target", receiver, &argument.ty);
        let current = self
            .js
            .member(self.js.ident(&name), ReferenceField::Value.as_str());
        let value = match (op, target_ty) {
            (BinaryOp::Add, Type::Std(StdType::String, _)) => self.js.call(
                self.runtime_member(self.string_namespace(), StrMethod::PushStr.as_str()),
                [
                    current,
                    self.text_of(
                        operand,
                        arguments.get(1).map_or(&Type::Str, |text| &text.ty),
                    ),
                ],
            ),
            // `Cow<str> += &str` and `+= Cow<str>`, by what its `+` appends.
            (BinaryOp::Add, Type::Std(StdType::Cow, parts))
                if parts.first() == Some(&Type::Str) =>
            {
                let member =
                    cow_add_member(arguments.get(1).map(|right| right.ty.peel_references()));
                self.js.call(
                    self.js.member(
                        self.runtime_member(self.string_namespace(), member.as_str()),
                        TraitMethod::Add.as_str(),
                    ),
                    [current, operand],
                )
            }
            (_, Type::Int(_) | Type::Float(_) | Type::Bool) => self.binary(
                op,
                current,
                operand,
                target_ty,
                OperatorDispatch::default(),
                span,
            ),
            (
                _,
                Type::Std(
                    StdType::Duration
                    | StdType::Instant
                    | StdType::SystemTime
                    | StdType::Ipv4Addr
                    | StdType::Ipv6Addr,
                    _,
                ),
            ) => {
                let (Some(namespace), Some(record), Some(method)) = (
                    fixed_namespace(target_ty, self.program),
                    TraitRecordMember::of_binary(op),
                    TraitMethod::of_binary(op),
                ) else {
                    return self.rejected(span, "rydshift: a comparison is not an assignment");
                };
                self.js.call(
                    self.js.member(
                        self.runtime_member(namespace, record.as_str()),
                        method.as_str(),
                    ),
                    [current, operand],
                )
            }
            _ => {
                return self.rejected(
                    span,
                    "rydshift: this compound assignment on a standard type is not generated",
                );
            }
        };
        let target = self
            .js
            .target_member(self.js.ident(&name), ReferenceField::Value.as_str());
        self.push(self.js.expr_stmt(self.js.assign(target, value)));
        self.js.undefined()
    }
}
