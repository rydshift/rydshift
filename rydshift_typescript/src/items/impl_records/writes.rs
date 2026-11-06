//! The members of a crate's impl of `fmt::Write` that it leaves to Rust's defaults: `write_char`,
//! the character by its `write_str`, and `write_fmt`, the template by its `write_str` and
//! `write_char`.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::types::Type;

use crate::TsCodegen;
use crate::js::Param as JsParam;
use crate::runtime::ordering::TraitMethod;
use crate::runtime::{RuntimeType, RuntimeValue};

/// What the runtime's `Fmt` namespace makes a default of `fmt::Write` with.
#[derive(Clone, Copy)]
enum WriteDefault {
    Char,
    Fmt,
}

impl WriteDefault {
    const fn method(self) -> TraitMethod {
        match self {
            Self::Char => TraitMethod::WriteChar,
            Self::Fmt => TraitMethod::WriteFmt,
        }
    }

    const fn function(self) -> &'static str {
        match self {
            Self::Char => "defaultWriteChar",
            Self::Fmt => "defaultWriteFmt",
        }
    }

    const fn operand(self) -> &'static str {
        match self {
            Self::Char => "character",
            Self::Fmt => "argumentsValue",
        }
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The defaults of `fmt::Write` that `properties`, the members of the record `record_name`
    /// of an impl for `self_ty`, does not give, each calling the runtime's with the record.
    pub(super) fn write_defaults(
        &self,
        self_ty: &Type,
        record_name: &str,
        properties: &mut Vec<(String, JsExpression<'a>)>,
    ) {
        let writer = "writer";
        for default in [WriteDefault::Char, WriteDefault::Fmt] {
            let method = default.method().as_str();
            if properties.iter().any(|(name, _)| name == method) {
                continue;
            }
            let operand_type = match default {
                WriteDefault::Char => self.js.ty_string(),
                WriteDefault::Fmt => self.runtime_type(RuntimeType::Arguments),
            };
            let params = vec![
                JsParam {
                    name: writer.to_string(),
                    ty: Some(self.mutable_target(self_ty)),
                    optional: false,
                },
                JsParam {
                    name: default.operand().to_string(),
                    ty: Some(operand_type),
                    optional: false,
                },
            ];
            let call = self.js.call(
                self.runtime_member(RuntimeValue::Fmt, default.function()),
                [
                    self.js.ident(record_name),
                    self.js.ident(writer),
                    self.js.ident(default.operand()),
                ],
            );
            properties.push((method.to_string(), self.js.arrow_expr(params, call)));
        }
    }
}
