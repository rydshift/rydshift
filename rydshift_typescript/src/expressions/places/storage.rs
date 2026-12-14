//! Places raw pointers point at while they are assigned: the object in one stays, taking what is
//! assigned, and what moves out of one is of objects of its own (`rydshift_ir::places::Storage`).

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Expression;
use rydshift_ir::places::{Storage, StorageStep};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::javascript::std_field_member;
use super::super::super::runtime::methods::MemMethod;
use super::super::super::{TsCodegen, index_number};

impl<'a> TsCodegen<'_, 'a> {
    /// Whether the object a place holds is what pointers to it, or to a part of it, are made of.
    fn keeps_object(&self, storage: &Storage) -> bool {
        !storage.parts.is_empty() || !self.reference_is_boxed(&storage.ty)
    }

    /// What stays of the place `target`, where an assignment to it changes the object it holds.
    pub(super) fn kept_storage(&self, target: &Expression) -> Option<Storage> {
        self.body
            .get()?
            .storage_at(target)
            .filter(|storage| self.keeps_object(storage))
            .cloned()
    }

    /// The parts of `storage` whose objects stay, as the runtime's `Kept`: each with its key, or
    /// with none for every element of an array.
    fn kept_parts(&self, storage: &Storage, span: SpanId) -> Vec<JsExpression<'a>> {
        let js = &self.js;
        let mut kept = Vec::new();
        for (step, part) in &storage.parts {
            if !self.keeps_object(part) {
                continue;
            }
            let key = match step {
                StorageStep::Element => js.null(),
                StorageStep::Field(index) => match &storage.ty {
                    Type::Adt(symbol, ..) => {
                        let Some(key) = self.naming.fields.get(&(*symbol, 0, *index)) else {
                            self.error(span, "rydshift: assignment field has no output name");
                            continue;
                        };
                        js.string(key)
                    }
                    _ => js.number(index_number(*index)),
                },
                StorageStep::StdField(field) => match std_field_member(*field) {
                    Some(member) => js.string(member),
                    // The struct is the value it holds.
                    None => {
                        kept.extend(self.kept_parts(part, span));
                        continue;
                    }
                },
            };
            kept.push(js.array([key, js.array(self.kept_parts(part, span))]));
        }
        kept
    }

    fn kept_call(
        &self,
        method: MemMethod,
        values: impl IntoIterator<Item = JsExpression<'a>>,
        storage: &Storage,
        span: SpanId,
    ) -> JsExpression<'a> {
        let parts = self.kept_parts(storage, span);
        self.js.call(
            self.runtime_member(RuntimeValue::Mem, method.as_str()),
            values
                .into_iter()
                .chain((!parts.is_empty()).then(|| self.js.array(parts))),
        )
    }

    /// `value`, moved out of a place `storage` is kept of.
    pub(crate) fn relocated(
        &self,
        value: JsExpression<'a>,
        storage: &Storage,
        span: SpanId,
    ) -> JsExpression<'a> {
        if !self.keeps_object(storage) {
            return value;
        }
        self.kept_call(MemMethod::Relocated, [value], storage, span)
    }

    /// What a place whose object stays holds once `value` is assigned to it: the object `held`
    /// there, which takes what `value` holds, or `value` where the place held none yet.
    pub(crate) fn overwritten(
        &self,
        held: JsExpression<'a>,
        value: JsExpression<'a>,
        storage: &Storage,
        span: SpanId,
    ) -> JsExpression<'a> {
        self.kept_call(MemMethod::Overwrite, [held, value], storage, span)
    }
}
