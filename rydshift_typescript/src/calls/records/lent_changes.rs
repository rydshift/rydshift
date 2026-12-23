//! What the record of a standard impl that lends to change says of where what it lends lies.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::lent::row_element;
use crate::TsCodegen;
use crate::js::Param as JsParam;
use crate::runtime::records::RecordParameter;
use crate::runtime::trait_records::TraitMethod;

impl<'a> TsCodegen<'_, 'a> {
    /// `record`, of the standard library's impl of `lending`, one that lends to change, that `bound`
    /// selects: its method gives what it lends where that lies, where the crate reads that.
    pub(super) fn with_placed_change(
        &self,
        record: JsExpression<'a>,
        bound: &Proof,
        lending: StdTrait,
        span: SpanId,
    ) -> JsExpression<'a> {
        let held = &bound.trait_ref.self_ty;
        let standard = matches!(bound.source, ProofSource::Standard | ProofSource::Builtin);
        if !standard || !self.reads_generic_lends() {
            return record;
        }
        let (method, parameter) = match lending {
            StdTrait::IndexMut => (TraitMethod::IndexMut, RecordParameter::Left),
            StdTrait::DerefMut => (TraitMethod::DerefMut, RecordParameter::Value),
            StdTrait::View(view) if view.mutable() => {
                (TraitMethod::of_view(view), RecordParameter::Value)
            }
            _ => return record,
        };
        let holder = self.js.ident(parameter.as_str());
        let mut params = vec![JsParam {
            name: parameter.as_str().to_owned(),
            ty: Some(self.lent_holder(held)),
            optional: false,
        }];
        let lent = if lending == StdTrait::IndexMut {
            let by_position = bound.trait_ref.types().next() == Some(&Type::Int(IntType::Usize));
            let element = match held {
                Type::Std(StdType::VecDeque, parts) => parts.first(),
                _ => row_element(held),
            };
            if !by_position || !element.is_some_and(|element| self.reference_is_boxed(element)) {
                return record;
            }
            params.push(JsParam {
                name: RecordParameter::Right.as_str().to_owned(),
                ty: Some(self.compile_type(&Type::Int(IntType::Usize))),
                optional: false,
            });
            params.push(self.location_param());
            self.lent_index(bound, holder, span)
        } else {
            match held {
                Type::Std(StdType::Box | StdType::Pin, _) if self.celled_box_type(held) => {
                    Some(self.placing_call("boxLent", [holder]))
                }
                Type::Std(
                    StdType::RefMut | StdType::MutexGuard | StdType::RwLockWriteGuard,
                    parts,
                ) if parts
                    .first()
                    .is_some_and(|part| self.reference_is_boxed(part)) =>
                {
                    Some(self.placing_call("guardLent", [self.read_guard(holder)]))
                }
                _ => None,
            }
        };
        match lent {
            Some(lent) => self.lending(record, method.as_str(), self.js.arrow_expr(params, lent)),
            None => record,
        }
    }
}
