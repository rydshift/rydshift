//! `Option::as_deref` through erased values or its selected record.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::calls::string_objects::STRING_TEXT;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::option_result::OptionResultMethod;
use super::super::super::runtime::ordering::TraitMethod;
use super::super::super::runtime::{RuntimeType, RuntimeValue};

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn option_as_deref(
        &self,
        proof: Option<&Proof>,
        held: &[Type],
        span: SpanId,
        values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        match proof {
            Some(proof) if matches!(proof.source, ProofSource::Standard | ProofSource::Builtin) => {
                if matches!(
                    proof.trait_ref.self_ty.peel_references(),
                    Type::Std(StdType::Cow, _)
                ) {
                    let cow = self.temp("held");
                    let dereferenced = self.js.call(
                        self.runtime_member(RuntimeValue::Cow, "deref"),
                        [self.js.ident(&cow)],
                    );
                    self.js.call(
                        self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
                        values.chain([self.js.arrow_expr(
                            vec![JsParam {
                                name: cow,
                                ty: Some(self.compile_type(&proof.trait_ref.self_ty)),
                                optional: false,
                            }],
                            dereferenced,
                        )]),
                    )
                } else {
                    self.erased_option_deref(values)
                }
            }
            Some(proof) => {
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
            None => self.erased_option_deref(values),
        }
    }

    fn erased_option_deref(
        &self,
        values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.js.call(
            self.runtime_member(RuntimeValue::Option, OptionResultMethod::AsDeref.as_str()),
            values,
        )
    }
}
