//! `String` and `str`.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::string::StringFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn string_call(
        &mut self,
        function: StringFunction,
        _call: &'ir Call,
        arguments: &'ir [Expression],
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let mut values = self.operands(arguments.iter(), out)?.into_iter();
        let mut receiver = || {
            let receiver = values.next();
            if receiver.is_none() {
                self.module
                    .error(span, "rydshift: a method of text without the text");
            }
            receiver
        };
        // A method of `str` is called with a `&str`, which a `String` derefs to before.
        Some(match function {
            StringFunction::New => Runtime::RustString.value().call(Vec::new()),
            StringFunction::Deref => receiver()?.member("str"),
            StringFunction::Len => receiver()?.member("len"),
            StringFunction::IsEmpty => receiver()?.member("isEmpty"),
            StringFunction::Push => {
                let text = receiver()?;
                text.member("push").call(values.collect())
            }
            StringFunction::PushStr => {
                let text = receiver()?;
                text.member("pushStr").call(values.collect())
            }
            StringFunction::Clear => receiver()?.member("clear").call(Vec::new()),
            StringFunction::Contains => {
                let text = receiver()?;
                text.member("contains").call(values.collect())
            }
            StringFunction::StartsWith => {
                let text = receiver()?;
                text.member("startsWith").call(values.collect())
            }
            StringFunction::EndsWith => {
                let text = receiver()?;
                text.member("endsWith").call(values.collect())
            }
            StringFunction::Trim => receiver()?.member("trim").call(Vec::new()),
            StringFunction::TrimStart => receiver()?.member("trimStart").call(Vec::new()),
            StringFunction::TrimEnd => receiver()?.member("trimEnd").call(Vec::new()),
            StringFunction::Chars => Runtime::Chars.value().call(vec![receiver()?]),
            StringFunction::Parse => {
                let text = receiver()?;
                let Type::Std(StdType::Result, parts) = output.peel_references() else {
                    self.module
                        .error(span, "rydshift: text parsed as other than a `Result`");
                    return None;
                };
                return self.parsed(text, parts.first(), span);
            }
            StringFunction::ToUppercase => receiver()?.member("toUppercase").call(Vec::new()),
            StringFunction::ToLowercase => receiver()?.member("toLowercase").call(Vec::new()),
            StringFunction::ToAsciiUppercase => {
                receiver()?.member("toAsciiUppercase").call(Vec::new())
            }
            StringFunction::ToAsciiLowercase => {
                receiver()?.member("toAsciiLowercase").call(Vec::new())
            }
            StringFunction::AsBytes
            | StringFunction::StripPrefix
            | StringFunction::Insert
            | StringFunction::CharIndices
            | StringFunction::Bytes
            | StringFunction::Get
            | StringFunction::Find
            | StringFunction::Rfind
            | StringFunction::Split
            | StringFunction::SplitWhitespace
            | StringFunction::Lines
            | StringFunction::TrimMatches
            | StringFunction::StripSuffix
            | StringFunction::Replace
            | StringFunction::Repeat
            | StringFunction::SplitOnce
            | StringFunction::EqIgnoreAsciiCase
            | StringFunction::Index
            | StringFunction::Truncate
            | StringFunction::InsertStr
            | StringFunction::Retain
            | StringFunction::Remove
            | StringFunction::Pop
            | StringFunction::SplitOff
            | StringFunction::Drain
            | StringFunction::TrimStartMatches
            | StringFunction::TrimEndMatches => {
                return self.module.unsupported(
                    Some(span),
                    &format!("the standard library's `String::{function:?}`"),
                );
            }
        })
    }
}
