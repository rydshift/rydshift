//! What a member of an impl's record gives, of what the impl's method does.

use oxc_allocator::{CloneIn, GetAllocator};
use oxc_ast::ast::{Expression as JsExpression, TSType};
use rydshift_ir::call::TraitId;
use rydshift_ir::item::{Function, Impl};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use crate::TsCodegen;
use crate::expressions::addressed::signatures::Slot;
use crate::js::Param as JsParam;
use crate::runtime::RuntimeValue;
use crate::runtime::javascript::ReferenceField;
use crate::runtime::trait_records::LentMember;
use crate::runtime::types::RuntimeType;

impl<'a> TsCodegen<'_, 'a> {
    /// What the member calling `function` as `call` gives, with its type: the standard library
    /// reads the value of a part the method lends as its `Ref`.
    pub(super) fn member_result(
        &self,
        function: &Function,
        call: JsExpression<'a>,
    ) -> (JsExpression<'a>, TSType<'a>) {
        let output = &function.output;
        match output {
            Type::Reference {
                mutable: false,
                pointee,
            } if self.addressed_reference(output) => {
                if self.lends_standard_part(function) {
                    let value = self.js.member(call, ReferenceField::Value.as_str());
                    (value, self.compile_type(pointee))
                } else if self.signature_ref(function, Slot::Output, output) {
                    (call, self.compile_type(output))
                } else {
                    (call, self.compile_type(pointee))
                }
            }
            _ => (call, self.compile_type(output)),
        }
    }

    /// The member that says where what `function`, an impl's method of a lending trait, lends lies,
    /// where the method keeps that: what it gives itself, of what generic code keeps of its receiver.
    /// `params` and `arguments` are those of the member that gives the value.
    pub(super) fn placing_member(
        &self,
        (implementation, function): (&Impl, &Function),
        own_parameters: bool,
        params: &[JsParam<'a>],
        arguments: &[JsExpression<'a>],
        span: SpanId,
    ) -> Option<(String, JsExpression<'a>)> {
        let TraitId::Std(lending) = implementation.trait_ref.as_ref()?.trait_id else {
            return None;
        };
        let member = LentMember::of(lending)?;
        let Type::Reference { pointee, .. } = &function.output else {
            return None;
        };
        if !self.addressed_reference(&function.output) || !self.lends_standard_part(function) {
            return None;
        }
        let copied = || {
            params.iter().map(|param| JsParam {
                name: param.name.clone(),
                ty: param.ty.as_ref().map(|ty| ty.clone_in(self.js.allocator())),
                optional: param.optional,
            })
        };
        let holder = copied().next()?;
        let receiver = self.js.ident(&holder.name);
        let taken = Type::Reference {
            mutable: false,
            pointee: Ty::new(implementation.self_ty.clone()),
        };
        // The method keeps where its receiver lies where it takes the `Ref` of that.
        let handed = if self.addressed_reference(&taken)
            && self.signature_ref(function, Slot::Parameter(0), &taken)
        {
            self.js
                .call(self.runtime_member(RuntimeValue::Ptr, "kept"), [receiver])
        } else {
            self.js.call(self.runtime(RuntimeValue::Deref), [receiver])
        };
        let holder = JsParam {
            ty: Some(self.lent_holder(&implementation.self_ty)),
            ..holder
        };
        let call = self.js.call_typed(
            self.symbol(function.symbol, span),
            self.member_type_arguments(implementation, function, own_parameters),
            std::iter::once(handed).chain(
                arguments
                    .iter()
                    .skip(1)
                    .map(|argument| argument.clone_in(self.js.allocator())),
            ),
        );
        let place =
            self.runtime_type_with_arguments(RuntimeType::Ref, vec![self.compile_type(pointee)]);
        Some((
            member.as_str().to_owned(),
            self.js.constrained_arrow_expr(
                Vec::new(),
                std::iter::once(holder).chain(copied().skip(1)).collect(),
                Some(place),
                call,
            ),
        ))
    }
}
