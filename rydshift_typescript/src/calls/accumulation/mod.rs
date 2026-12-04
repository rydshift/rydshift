//! `Sum`, `Product`, `Extend` and `FromIterator`: a type made of an iterator's or an iterable's
//! items, or one that takes them in. Each method is generic over what it takes, so a record's is handed that, its
//! record and its glue, as a method of the crate's is.

mod extension;
mod paths;
pub(super) mod records;
pub(super) mod streams;
mod types;

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Proof;
use rydshift_ir::call::std_methods::StdTraitMethodName;
use rydshift_ir::expression::Expression;
use rydshift_ir::symbol::SpanId;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::records::RecordParameter;
use super::super::runtime::trait_records::TraitMethod;

/// The type parameters of a record's method: what it takes, and what that makes an iterator of.
const TAKEN: &str = "Taken";
const MADE: &str = "Made";

/// The parameter of a record's method that takes the record of what it is generic over.
const TAKEN_RECORD: &str = "takenRecord";
/// The parameter that takes the glue of what it is generic over.
const TAKEN_GLUE: &str = "dropTaken";

impl<'a> TsCodegen<'_, 'a> {
    /// A call of the method of `Sum`, `Product`, `Extend` or `FromIterator` through the record
    /// of the impl: its operands, then the record of the iterator or the iterable it takes and
    /// that one's glue.
    pub(super) fn accumulation_call(
        &self,
        method: StdTraitMethodName,
        proofs: &[Proof],
        arguments: &[&Expression],
        span: SpanId,
    ) -> JsExpression<'a> {
        let (Some(proof), Some(taken)) = (proofs.first(), proofs.get(1)) else {
            return self.rejected(span, "rydshift: an accumulation without its proofs");
        };
        let (Some(record), Some(taken_record)) = (
            self.trait_record(proof, span),
            self.trait_record(taken, span),
        ) else {
            return self.js.undefined();
        };
        let mut values = self.operands(arguments);
        values.push(taken_record);
        values.extend(self.drop_function(&taken.trait_ref.self_ty));
        let member = match method {
            StdTraitMethodName::Sum => TraitMethod::Sum,
            StdTraitMethodName::Product => TraitMethod::Product,
            StdTraitMethodName::Extend => TraitMethod::Extend,
            StdTraitMethodName::FromIterator => TraitMethod::FromIter,
            StdTraitMethodName::From
            | StdTraitMethodName::Into
            | StdTraitMethodName::Deref
            | StdTraitMethodName::DerefMut
            | StdTraitMethodName::IndexMut
            | StdTraitMethodName::TryFrom
            | StdTraitMethodName::TryInto
            | StdTraitMethodName::IntoIterator
            | StdTraitMethodName::Index
            | StdTraitMethodName::Hash
            | StdTraitMethodName::FromStr
            | StdTraitMethodName::Format(_)
            | StdTraitMethodName::View(_)
            | StdTraitMethodName::ToString
            | StdTraitMethodName::ToOwned
            | StdTraitMethodName::TypeId
            | StdTraitMethodName::Source
            | StdTraitMethodName::Hasher(_)
            | StdTraitMethodName::RangeBounds(_)
            | StdTraitMethodName::ExtendOne
            | StdTraitMethodName::ExtendReserve
            | StdTraitMethodName::Report
            | StdTraitMethodName::BuildHasher => {
                return self.rejected(span, "rydshift: an accumulation of another trait");
            }
            StdTraitMethodName::Write(_)
            | StdTraitMethodName::IoWrite(_)
            | StdTraitMethodName::IoRead(_)
            | StdTraitMethodName::BufRead(_)
            | StdTraitMethodName::Seek(_) => {
                return self.rejected(span, "rydshift: an accumulation of another trait");
            }
        };
        self.js
            .call(self.js.member(record, member.as_str()), values)
    }

    /// `dropTaken?: (value: Taken) => void`.
    pub(super) fn taken_glue(&self) -> JsParam<'a> {
        JsParam {
            name: TAKEN_GLUE.to_string(),
            ty: Some(self.js.ty_function(
                vec![JsParam {
                    name: RecordParameter::Value.as_str().to_string(),
                    ty: Some(self.js.ty_ref(TAKEN, Vec::new())),
                    optional: false,
                }],
                self.js.ty_void(),
            )),
            optional: true,
        }
    }
}
