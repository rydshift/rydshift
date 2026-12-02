//! `char`'s methods, each the runtime's `Char`'s of its name.

use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::char::CharFunction;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn char_call(
        &mut self,
        function: CharFunction,
        arguments: &'ir [Expression],
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let values = self.operands(arguments.iter(), out)?;
        let name = match function {
            CharFunction::IsAlphabetic => "isAlphabetic",
            CharFunction::IsNumeric => "isNumeric",
            CharFunction::IsAlphanumeric => "isAlphanumeric",
            CharFunction::IsWhitespace => "isWhitespace",
            CharFunction::IsUppercase => "isUppercase",
            CharFunction::IsLowercase => "isLowercase",
            CharFunction::IsAsciiDigit => "isAsciiDigit",
            CharFunction::IsAsciiAlphabetic => "isAsciiAlphabetic",
            CharFunction::IsAsciiUppercase => "isAsciiUppercase",
            CharFunction::IsAsciiLowercase => "isAsciiLowercase",
            CharFunction::EqIgnoreAsciiCase => "eqIgnoreAsciiCase",
            CharFunction::ToLowercase => "toLowercase",
            CharFunction::ToUppercase => "toUppercase",
            CharFunction::IsAsciiPunctuation => "isAsciiPunctuation",
            CharFunction::ToDigit => "toDigit",
            CharFunction::FromDigit => "fromDigit",
            CharFunction::LenUtf8 => "lenUtf8",
            CharFunction::EncodeUtf8 => "encodeUtf8",
        };
        let called = Runtime::Char.value().member(name).call(values);
        // A radix out of range panics, and so does a buffer too short for the encoding.
        Some(match function {
            CharFunction::ToDigit | CharFunction::FromDigit | CharFunction::EncodeUtf8 => {
                called.tried()
            }
            CharFunction::IsAlphabetic
            | CharFunction::IsNumeric
            | CharFunction::IsAlphanumeric
            | CharFunction::IsWhitespace
            | CharFunction::IsUppercase
            | CharFunction::IsLowercase
            | CharFunction::IsAsciiDigit
            | CharFunction::IsAsciiAlphabetic
            | CharFunction::IsAsciiUppercase
            | CharFunction::IsAsciiLowercase
            | CharFunction::EqIgnoreAsciiCase
            | CharFunction::ToLowercase
            | CharFunction::ToUppercase
            | CharFunction::IsAsciiPunctuation
            | CharFunction::LenUtf8 => called,
        })
    }
}
