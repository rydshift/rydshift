//! A call of a function of the standard library the runtime has a member of its own for.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Proof;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdItem;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::calls::collection_methods::hands_drop_glue;
use super::super::calls::string_objects::ObjectStringLibrary;
use super::super::calls::vec::element_of;
use super::super::runtime::RuntimeValue;
use super::super::runtime::library::library_member_held;

impl<'a> TsCodegen<'_, 'a> {
    /// `function`, the library's `item`, of `values`, through the record of each of `impls`.
    pub(super) fn library_call(
        &self,
        item: StdItem,
        function: LibraryFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let (namespace, member) = match self.cow_member(function, arguments) {
            Some(member) => (RuntimeValue::Cow, member),
            None => library_member_held(function, self.program.integers),
        };
        let (namespace, made) = match self.object_string_library(function, namespace) {
            ObjectStringLibrary::Unchanged => (namespace, false),
            ObjectStringLibrary::Makes => (RuntimeValue::RustString, true),
        };
        // A function of text reads a string held as an object as its text; what makes one, or
        // holds what it is handed, as `Arc::new` and `Mutex::new` do, takes it whole.
        let reads_text = !made && namespace == RuntimeValue::Str;
        let mut operands: Vec<_> = values
            .enumerate()
            .map(|(index, value)| match (reads_text, arguments.get(index)) {
                (true, Some(argument)) => self.text_of(value, &argument.ty),
                (true, None) | (false, _) => value,
            })
            .collect();
        for proof in impls {
            let Some(record) = self.trait_record(proof, span) else {
                return js.undefined();
            };
            operands.push(record);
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
