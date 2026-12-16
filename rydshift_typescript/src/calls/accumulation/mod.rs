//! `Sum`, `Product`, `Extend` and `FromIterator`: a type made of an iterator's or an iterable's
//! items, or one that takes them in. Each method is generic over what it takes, so a record's is handed that, its
//! record and its glue, as a method of the crate's is.

mod extension;
mod paths;
pub(super) mod records;
pub(super) mod streams;
mod types;

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::std_methods::StdTraitMethodName;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::{CallerLocation, SpanId};
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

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
        handed: Option<CallerLocation>,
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
        let glue = self.drop_function(&taken.trait_ref.self_ty);
        // The method takes where it is called before the glue, which follows it.
        match self.handed_caller(handed, span) {
            Some(location) => values.push(location),
            None if glue.is_some() => values.push(self.js.undefined()),
            None => {}
        }
        values.extend(glue);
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
            | StdTraitMethodName::CloneInto
            | StdTraitMethodName::TypeId
            | StdTraitMethodName::Source
            | StdTraitMethodName::Description
            | StdTraitMethodName::Cause
            | StdTraitMethodName::Hasher(_)
            | StdTraitMethodName::RangeBounds(_)
            | StdTraitMethodName::ExtendOne
            | StdTraitMethodName::ExtendReserve
            | StdTraitMethodName::Report
            | StdTraitMethodName::Wake(_)
            | StdTraitMethodName::Descriptor(_)
            | StdTraitMethodName::BuildHasher
            | StdTraitMethodName::HashOne => {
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
        // What it takes is named where its iterator is known: inferred from the record, it would
        // be the union an object's `next` takes, the object or a reference to it, which its glue
        // does not.
        let taken_ty = self.compile_type(&taken.trait_ref.self_ty);
        let named = if member == TraitMethod::Sum || member == TraitMethod::Product {
            Some(vec![taken_ty])
        } else {
            self.made_iterator(taken)
                .map(|made| vec![taken_ty, self.compile_type(&made)])
        };
        let callee = self.js.member(record, member.as_str());
        match named {
            Some(types) => self.js.call_typed(callee, types, values),
            None => self.js.call(callee, values),
        }
    }

    /// The iterator `taken`, a proof of `IntoIterator`, makes, where it is known: the `IntoIter`
    /// an impl of the crate's names, and the iterator itself where the standard library's impl
    /// for every iterator is the one a type parameter or a projection meets the bound by.
    fn made_iterator(&self, taken: &Proof) -> Option<Type> {
        match &taken.trait_ref.self_ty {
            Type::Adt(symbol, arguments, _) if arguments.is_empty() => self
                .index
                .implementation(TraitId::Std(StdTrait::IntoIterator), *symbol)?
                .associated_types
                .iter()
                .find(|associated| {
                    associated.id == AssociatedTypeId::Std(StdAssociatedType::IntoIter)
                })
                .map(|associated| associated.ty.clone()),
            iterator @ (Type::Parameter(_) | Type::Projection { .. })
                if matches!(taken.source, ProofSource::Standard) =>
            {
                Some(iterator.clone())
            }
            Type::Adt(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Std(_, _) => None,
        }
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
