//! A call of a function of the standard library the runtime has a member of its own for.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::calls::handed_glue::hands_drop_glue;
use super::super::calls::string_objects::ObjectStringLibrary;
use super::super::calls::text_patterns::pattern_form;
use super::super::calls::vec::element_of;
use super::super::runtime::RuntimeValue;
use super::super::runtime::library::library_member_held;
use super::super::runtime::trait_records::TraitMethod;

impl<'a> TsCodegen<'_, 'a> {
    /// The library's `function`, of `values`, through the record of each of `impls`.
    pub(super) fn library_call(
        &self,
        function: LibraryFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        output: &Type,
        values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let item = StdItem::Library(function);
        let (namespace, member) = match self.cow_member(function, arguments) {
            Some(member) => (RuntimeValue::Cow, member),
            None => library_member_held(function, self.program.integers),
        };
        let (namespace, made) = match self.object_string_library(function, namespace) {
            ObjectStringLibrary::Unchanged => (namespace, false),
            ObjectStringLibrary::Makes => (RuntimeValue::RustString, true),
        };
        // A string made of a vector's buffer, or a vector of a string's, lies where the buffer did.
        let member = match self.kept_library_member(function) {
            Some(kept) if made => kept,
            Some(_) | None => member,
        };
        // Boxed text held as a cell takes a string's buffer whole, and gives its own up whole.
        let (namespace, member, made) = match self.boxed_text_member(function) {
            Some(boxed) => (RuntimeValue::Str, boxed, true),
            None => (namespace, member, made),
        };
        // A function of text reads a string held as an object as its text; what makes one, or
        // holds what it is handed, as `Arc::new` and `Mutex::new` do, takes it whole.
        let reads_text = !made && namespace == RuntimeValue::Str;
        // What gives the text it cuts where it lies is handed the `Ref` of the text it cuts.
        let placed = self.hands_placed_text(item, arguments, output);
        let mut operands: Vec<_> = values
            .enumerate()
            .map(|(index, value)| match (reads_text, arguments.get(index)) {
                (true, Some(_)) if placed && index == 0 => value,
                (true, Some(argument)) => self.text_of(value, &argument.ty),
                (true, None) | (false, _) => value,
            })
            .collect();
        if let Some(split) = self.placed_end(function, arguments, &mut operands, span) {
            return split;
        }
        // `decode_utf16` decodes the iterator its units' `IntoIterator` makes of them: one of
        // the standard library's is the runtime's, and a program's is stepped by its record.
        if function == LibraryFunction::CharDecodeUtf16 {
            let (Some(proof), Some(units)) = (impls.first(), operands.pop()) else {
                return self.rejected(span, "rydshift: `decode_utf16` without its units");
            };
            let standard = proof.nested.iter().any(|made| {
                made.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator)
                    && matches!(made.trait_ref.self_ty, Type::Std(..))
            });
            let iterator = if standard {
                let Some(record) = self.trait_record(proof, span) else {
                    return js.undefined();
                };
                js.call(js.member(record, TraitMethod::IntoIter.as_str()), [units])
            } else {
                let Some(iterator) = self.iterated_value(units, proof, &[], span) else {
                    return js.undefined();
                };
                iterator
            };
            return js.call(self.runtime_member(namespace, member), [iterator]);
        }
        let of_cow = matches!(
            function,
            LibraryFunction::CowIntoOwned | LibraryFunction::CowToMut
        );
        for proof in impls {
            let record = if of_cow {
                self.cow_part_record(proof, false, span)
            } else {
                self.trait_record(proof, span)
            };
            let Some(record) = record else {
                return js.undefined();
            };
            operands.push(record);
        }
        // A search of text by a pattern is handed which of Rust's patterns it is, which picks its
        // searcher.
        if searches_by_pattern(function) {
            let Some(form) = arguments
                .last()
                .and_then(|pattern| pattern_form(&pattern.ty))
            else {
                self.error(
                    span,
                    "rydshift: a search of text by a pattern of no `Pattern` impl",
                );
                return js.undefined();
            };
            operands.push(js.string(form));
        }
        // `array::map` drops, when its closure panics, what it made and what it had not reached.
        if function == LibraryFunction::ArrayMap {
            operands.extend(self.trailing_optional(vec![
                arguments
                    .first()
                    .and_then(|array| element_of(&array.ty))
                    .and_then(|element| self.drop_function(element)),
                arguments.get(1).and_then(|mapper| {
                    let Type::Function { output, .. } = &mapper.ty else {
                        return None;
                    };
                    self.drop_function(output)
                }),
            ]));
            return js.call(self.runtime_member(namespace, member), operands);
        }
        // `fill_with` drops each element it writes over.
        if function == LibraryFunction::SliceFillWith {
            operands.extend(
                arguments
                    .first()
                    .and_then(|slice| element_of(&slice.ty))
                    .and_then(|element| self.drop_function(element)),
            );
            return js.call(self.runtime_member(namespace, member), operands);
        }
        // An ordered choice drops the value it does not give back, and the keys it
        // makes.
        if hands_drop_glue(item) {
            let value_glue = arguments
                .first()
                .and_then(|value| self.drop_function(&value.ty));
            let key_glue = impls
                .first()
                .and_then(|key| self.drop_function(&key.trait_ref.self_ty));
            if key_glue.is_some() {
                operands.push(value_glue.unwrap_or_else(|| js.undefined()));
                operands.extend(key_glue);
            } else {
                operands.extend(value_glue);
            }
        }
        if placed {
            operands.extend(self.made_text_operands(function, arguments, span));
            return self
                .placed_library_call(function, arguments, output, operands)
                .unwrap_or_else(|| {
                    self.rejected(span, "rydshift: a placed cut of text without its text")
                });
        }
        if function == LibraryFunction::RefMap {
            match self.mapped_guard(operands, arguments, output, span) {
                Ok(mapped) => return mapped,
                Err(unmapped) => operands = unmapped,
            }
        }
        js.call(self.runtime_member(namespace, member), operands)
    }
}

/// Whether `function` searches text by its last argument, a pattern, with a searcher of it.
fn searches_by_pattern(function: LibraryFunction) -> bool {
    matches!(
        function,
        LibraryFunction::StrRsplit
            | LibraryFunction::StrRmatches
            | LibraryFunction::StrRmatchIndices
            | LibraryFunction::StrSplitn
            | LibraryFunction::StrRsplitn
            | LibraryFunction::StrSplitInclusive
            | LibraryFunction::StrSplitTerminator
            | LibraryFunction::StrRsplitTerminator
            | LibraryFunction::StrMatches
            | LibraryFunction::StrMatchIndices
    )
}
