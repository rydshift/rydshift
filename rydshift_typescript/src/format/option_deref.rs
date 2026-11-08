//! `Option::as_deref`: what the option holds, dereferenced.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::calls::string_objects::STRING_TEXT;
use super::super::js::Param as JsParam;
use super::super::runtime::cells::GuardMember;
use super::super::runtime::option_result::OptionResultMethod;
use super::super::runtime::ordering::TraitMethod;
use super::super::runtime::{RuntimeType, RuntimeValue};

impl<'a> TsCodegen<'_, 'a> {
    /// `as_deref` of `values`, an option holding `held`, through the `Deref` of `impls` where
    /// it has one.
    pub(super) fn option_as_deref(
        &self,
        impls: &[Proof],
        held: &[Type],
        values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        // A type of the crate is dereferenced through its own `Deref`, and a `Cow` through the
        // `ToOwned` of what it borrows; any other is the value it dereferences to.
        match impls.first() {
            Some(proof)
                if matches!(
                    proof.trait_ref.self_ty.peel_references(),
                    Type::Std(StdType::Cow, _)
                ) =>
            {
                let held = self.temp("held");
                let dereferenced = self.cow_deref(proof, self.js.ident(&held), span);
                self.js.call(
                    self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
                    values.chain([self.js.arrow_expr(
                        vec![JsParam {
                            name: held,
                            ty: Some(self.compile_type(&proof.trait_ref.self_ty)),
                            optional: false,
                        }],
                        dereferenced,
                    )]),
                )
            }
            Some(proof) => {
                // Through the impl's record, which holds what its bounds hand it.
                let Some(record) = self.trait_record(proof, span) else {
                    return self
                        .rejected(span, "rydshift: the selected `Deref` impl is unavailable");
                };
                let held = self.temp("held");
                let dereferenced = self.js.call(
                    self.js.member(record, TraitMethod::Deref.as_str()),
                    [self.js.ident(&held)],
                );
                self.js.call(
                    self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
                    values.chain([self.js.arrow_expr(
                        vec![JsParam {
                            name: held,
                            ty: Some(self.compile_type(&proof.trait_ref.self_ty)),
                            optional: false,
                        }],
                        dereferenced,
                    )]),
                )
            }
            // A `String` held as an object dereferences to its text.
            None if held.first().is_some_and(|part| self.string_object(part)) => {
                let string = self.temp("held");
                self.js.call(
                    self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
                    values.chain([self.js.arrow_expr(
                        vec![JsParam {
                            name: string.clone(),
                            ty: Some(self.runtime_type(RuntimeType::RustString)),
                            optional: false,
                        }],
                        self.js.member(self.js.ident(&string), STRING_TEXT),
                    )]),
                )
            }
            None
                if matches!(
                    held.first().map(Type::peel_references),
                    Some(Type::Std(
                        StdType::Ref
                            | StdType::RefMut
                            | StdType::MutexGuard
                            | StdType::RwLockReadGuard
                            | StdType::RwLockWriteGuard
                            | StdType::PeekMut,
                        _
                    ))
                ) =>
            {
                let guard = self.temp("guard");
                let guard_type = held
                    .first()
                    .map_or_else(|| self.js.ty_never(), |part| self.compile_type(part));
                self.js.call(
                    self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
                    values.chain([self.js.arrow_expr(
                        vec![JsParam {
                            name: guard.clone(),
                            ty: Some(guard_type),
                            optional: false,
                        }],
                        self.js
                            .member(self.js.ident(&guard), GuardMember::Value.as_str()),
                    )]),
                )
            }
            None => self.js.call(
                self.runtime_member(RuntimeValue::Option, OptionResultMethod::AsDeref.as_str()),
                values,
            ),
        }
    }
}
