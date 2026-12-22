//! Text the crate reads the address of, as a call on a string or on text gives it: the `Ref` of
//! where it lies (`str/placed.ts`), for the text itself, a range of it, and what trimming,
//! stripping and splitting once leave of it.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::std_methods::StdTraitMethodName;
use rydshift_ir::call::{CallItem, TraitMethodId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::slice::generic_index;
use rydshift_ir::std_item::string::StringFunction;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;

/// The runtime's form of `function` that gives the text it is handed where it lies.
fn placed_member(function: StringFunction) -> Option<&'static str> {
    Some(match function {
        StringFunction::Deref => "placedText",
        StringFunction::Index => "placedSliceRange",
        StringFunction::Get => "placedGetRange",
        StringFunction::Trim => "placedTrim",
        StringFunction::TrimStart => "placedTrimStart",
        StringFunction::TrimEnd => "placedTrimEnd",
        StringFunction::TrimMatches => "placedTrimMatches",
        StringFunction::TrimStartMatches => "placedTrimStartMatches",
        StringFunction::TrimEndMatches => "placedTrimEndMatches",
        StringFunction::StripPrefix => "placedStripPrefix",
        StringFunction::StripSuffix => "placedStripSuffix",
        StringFunction::SplitOnce => "placedSplitOnce",
        StringFunction::New
        | StringFunction::Contains
        | StringFunction::IsEmpty
        | StringFunction::StartsWith
        | StringFunction::Len
        | StringFunction::Capacity
        | StringFunction::Reserve
        | StringFunction::ReserveExact
        | StringFunction::TryReserve
        | StringFunction::TryReserveExact
        | StringFunction::ShrinkToFit
        | StringFunction::ShrinkTo
        | StringFunction::Parse
        | StringFunction::ToUppercase
        | StringFunction::Push
        | StringFunction::Chars
        | StringFunction::PushStr
        | StringFunction::Insert
        | StringFunction::CharIndices
        | StringFunction::Bytes
        | StringFunction::GetMut
        | StringFunction::Find
        | StringFunction::Rfind
        | StringFunction::Split
        | StringFunction::SplitWhitespace
        | StringFunction::Lines
        | StringFunction::Replace
        | StringFunction::ToLowercase
        | StringFunction::EndsWith
        | StringFunction::Repeat
        | StringFunction::AsBytes
        | StringFunction::ToAsciiUppercase
        | StringFunction::ToAsciiLowercase
        | StringFunction::MakeAsciiUppercase
        | StringFunction::MakeAsciiLowercase
        | StringFunction::EqIgnoreAsciiCase
        | StringFunction::Truncate
        | StringFunction::Clear
        | StringFunction::InsertStr
        | StringFunction::Retain
        | StringFunction::Remove
        | StringFunction::Pop
        | StringFunction::SplitOff
        | StringFunction::Drain
        | StringFunction::ReplaceRange => return None,
    })
}

/// Whether `output` is text, or text an option holds, alone or as the two halves of a split.
fn gives_text(output: &Type) -> bool {
    let text = |ty: &Type| matches!(ty, Type::Reference { mutable: false, pointee } if **pointee == Type::Str);
    match output {
        Type::Std(StdType::Option, held) => held.first().is_some_and(|held| match held {
            Type::Tuple(halves) => halves.len() == 2 && halves.iter().all(text),
            held => text(held),
        }),
        output => text(output),
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The runtime's placed form of the string function `function`, where it gives text the
    /// crate reads the address of, of a string or of text, at a range that is no type generic
    /// code is handed.
    fn placed_text_member(
        &self,
        function: StringFunction,
        arguments: &[&Expression],
        output: &Type,
    ) -> Option<&'static str> {
        let member = placed_member(function)?;
        let receiver = arguments.first()?;
        let of_text = matches!(
            receiver.ty.peel_references(),
            Type::Str | Type::Std(StdType::String, _)
        );
        let generic = arguments
            .get(1)
            .is_some_and(|index| generic_index(&index.ty));
        (of_text && !generic && gives_text(output) && self.addressed_pointee(&Type::Str))
            .then_some(member)
    }

    /// Whether the call of `item` gives the text it is handed where it lies, as its `Ref`.
    pub(crate) fn places_text(
        &self,
        item: &CallItem,
        arguments: &[Expression],
        output: &Type,
    ) -> bool {
        let function = match item {
            CallItem::Std(StdItem::String(function)) => *function,
            CallItem::TraitMethod {
                method: TraitMethodId::Std(method),
                ..
            } => {
                if method.method == StdTraitMethodName::Deref {
                    StringFunction::Deref
                } else if method.method == StdTraitMethodName::Index {
                    StringFunction::Index
                } else {
                    return false;
                }
            }
            CallItem::Std(_)
            | CallItem::Function(_)
            | CallItem::TraitMethod { .. }
            | CallItem::Host(_) => {
                return false;
            }
        };
        let arguments: Vec<&Expression> = arguments.iter().collect();
        self.placed_text_member(function, &arguments, output)
            .is_some()
    }

    /// Whether the receiver of the standard call of `item` is handed as the `Ref` of the text it
    /// is, which the call gives where it lies.
    pub(crate) fn hands_placed_text(
        &self,
        item: StdItem,
        arguments: &[&Expression],
        output: &Type,
    ) -> bool {
        matches!(item, StdItem::String(function) if self.placed_text_member(function, arguments, output).is_some())
    }

    /// The call of `function`, on `values`, as its placed form where it has one: its receiver
    /// the `Ref` of text, or a string, and the rest as the plain form takes them.
    pub(super) fn placed_text_call(
        &self,
        function: StringFunction,
        arguments: &[&Expression],
        output: &Type,
        values: &mut std::vec::IntoIter<JsExpression<'a>>,
    ) -> Option<JsExpression<'a>> {
        let member = self.placed_text_member(function, arguments, output)?;
        let receiver = values.next()?;
        let rest = arguments.get(1..).unwrap_or_default();
        let handed: Vec<JsExpression<'a>> = values.collect();
        let operands = if matches!(function, StringFunction::Index | StringFunction::Get) {
            self.indexed_operands(handed, rest)
        } else {
            self.texts(handed.into_iter(), rest)
        };
        Some(self.js.call(
            self.runtime_member(RuntimeValue::Str, member),
            std::iter::once(receiver).chain(operands),
        ))
    }
}
