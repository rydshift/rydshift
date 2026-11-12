//! The members of a crate's impl of `fmt::Write` or `io::Write` that it leaves to Rust's
//! defaults: `fmt::Write`'s `write_char`, the character by its `write_str`, and `write_fmt`, the
//! template by its `write_str` and `write_char`; `io::Write`'s `write_all`, the bytes by its
//! `write`, and `write_fmt`, each piece by its `write_all`.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::{IntType, Type};

use crate::TsCodegen;
use crate::js::Param as JsParam;
use crate::runtime::trait_records::TraitMethod;
use crate::runtime::{RuntimeType, RuntimeValue};

/// What the runtime makes a default of `fmt::Write` or `io::Write` with.
#[derive(Clone, Copy)]
enum WriteDefault {
    Char,
    Fmt,
    IoAll,
    IoFmt,
}

impl WriteDefault {
    /// The defaults of `io::Write` where `trait_id` is it, and of `fmt::Write` otherwise.
    fn of(trait_id: StdTrait) -> &'static [Self] {
        if trait_id == StdTrait::IoWrite {
            &[Self::IoAll, Self::IoFmt]
        } else {
            &[Self::Char, Self::Fmt]
        }
    }

    const fn method(self) -> TraitMethod {
        match self {
            Self::Char => TraitMethod::WriteChar,
            Self::Fmt | Self::IoFmt => TraitMethod::WriteFmt,
            Self::IoAll => TraitMethod::WriteAll,
        }
    }

    const fn namespace(self) -> RuntimeValue {
        match self {
            Self::Char | Self::Fmt => RuntimeValue::Fmt,
            Self::IoAll | Self::IoFmt => RuntimeValue::Io,
        }
    }

    const fn function(self) -> &'static str {
        match self {
            Self::Char => "defaultWriteChar",
            Self::Fmt | Self::IoFmt => "defaultWriteFmt",
            Self::IoAll => "defaultWriteAll",
        }
    }

    const fn operand(self) -> &'static str {
        match self {
            Self::Char => "character",
            Self::Fmt | Self::IoFmt => "argumentsValue",
            Self::IoAll => "bytes",
        }
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The defaults of `trait_id`, `fmt::Write` or `io::Write`, that `properties`, the members of
    /// the record `record_name` of an impl for `self_ty`, does not give, each calling the
    /// runtime's with the record.
    pub(super) fn write_defaults(
        &self,
        trait_id: StdTrait,
        self_ty: &Type,
        record_name: &str,
        properties: &mut Vec<(String, JsExpression<'a>)>,
    ) {
        let writer = "writer";
        for default in WriteDefault::of(trait_id) {
            let method = default.method().as_str();
            if properties.iter().any(|(name, _)| name == method) {
                continue;
            }
            let operand_type = match default {
                WriteDefault::Char => self.js.ty_string(),
                WriteDefault::Fmt | WriteDefault::IoFmt => {
                    self.runtime_type(RuntimeType::Arguments)
                }
                WriteDefault::IoAll => self.compile_type(&Type::Reference {
                    mutable: false,
                    pointee: Box::new(Type::Slice(Box::new(Type::Int(IntType::U8)))),
                }),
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
                self.runtime_member(default.namespace(), default.function()),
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
