//! The records of `proc_macro`'s impls: the runtime's empty stream's, its error of expanding one,
//! and those of the types of which no value exists, whose members are never called.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::proc_macro::ProcMacroType;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::trait_records::TraitRecordMember;

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `member` of the standard impl `trait_ref` names, where it is one of
    /// `proc_macro`'s.
    pub(crate) fn proc_macro_record(
        &self,
        member: TraitRecordMember,
        trait_ref: &TraitRef,
    ) -> Option<JsExpression<'a>> {
        // An impl of which a type no value exists is a part, `char`'s comparison with a
        // punctuation among them, is never called.
        let unmade = std::iter::once(&trait_ref.self_ty)
            .chain(trait_ref.types())
            .filter_map(|ty| ProcMacroType::of(ty.peel_references()))
            .find(|held| held.is_unmade());
        let held = unmade.or_else(|| ProcMacroType::of(trait_ref.self_ty.peel_references()))?;
        self.proc_macro_type_record(member, held)
    }

    /// The record of `member` of `held`'s impl, where the runtime has one of its own.
    pub(crate) fn proc_macro_type_record(
        &self,
        member: TraitRecordMember,
        held: ProcMacroType,
    ) -> Option<JsExpression<'a>> {
        // A `Copy` type of `proc_macro` is copied as it is cloned.
        let member = if member == TraitRecordMember::Copy {
            TraitRecordMember::Clone
        } else {
            member
        };
        let namespace = match held {
            ProcMacroType::TokenStream => RuntimeValue::TokenStream,
            ProcMacroType::ExpandError => RuntimeValue::ExpandError,
            ProcMacroType::Span
            | ProcMacroType::Group
            | ProcMacroType::Punct
            | ProcMacroType::Ident
            | ProcMacroType::Literal
            | ProcMacroType::TokenTree
            | ProcMacroType::LexError => RuntimeValue::ProcMacro,
            // Their records are those of the other enums held by name.
            ProcMacroType::Delimiter
            | ProcMacroType::Spacing
            | ProcMacroType::TokenStreamIntoIter => return None,
        };
        Some(self.runtime_member(namespace, member.as_str()))
    }
}
