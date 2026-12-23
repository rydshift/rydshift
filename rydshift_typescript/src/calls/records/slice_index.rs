//! The records of the standard library's impls of `SliceIndex`: a position or a range of them,
//! over a slice or text. Each member reaches what a call of `get`, `get_mut`, `index` or
//! `index_mut` with that index reaches, as the call written out with it would, so generic code
//! bound by `SliceIndex` indexes as Rust's does.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, StdAssociatedType, Ty, Type, Tys};

use super::super::super::TsCodegen;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::methods::StrMethod;
use super::super::super::runtime::records::RecordParameter;
use super::super::super::runtime::trait_records::TraitMethod;
use super::super::super::runtime::vec::VecMethod;
use crate::types::boxed::boxed_mutable_reference;

impl<'a> TsCodegen<'_, 'a> {
    /// The record of the standard impl of `SliceIndex` `bound` proves: its `get`, `getMut`,
    /// `index` and `indexMut`, each taking the slice or text, the index and where it is called.
    pub(crate) fn slice_index_record(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let index = &bound.trait_ref.self_ty;
        let Some(container) = bound.trait_ref.types().next() else {
            self.error(span, "rydshift: a `SliceIndex` without what it indexes");
            return None;
        };
        let position = *index == Type::Int(IntType::Usize);
        let target = RecordParameter::Left.as_str();
        let at = RecordParameter::Right.as_str();
        let location = self.location_param();
        let held = || self.js.ident(target);
        // A position is read as the program holds it, which `index` reports exactly; `get` and
        // a range read it as the runtime holds it.
        // A pair of bounds is read as the range it names, as `slice::range` checks one.
        let pair = matches!(index, Type::Tuple(parts)
            if parts.len() == 2
                && parts.iter().all(|part| matches!(part, Type::Std(StdType::Bound, _))));
        let crossed = || {
            if pair {
                let range = self.js.call(
                    self.runtime_member(RuntimeValue::Bound, "range"),
                    [
                        self.js.ident(at),
                        self.js.call(
                            self.runtime_member(RuntimeValue::Bound, "PairRangeBounds"),
                            [],
                        ),
                    ],
                );
                return self.narrowed_bounds(range);
            }
            self.runtime_index(self.js.ident(at), index)
        };
        let (output, members): (Type, [(TraitMethod, JsExpression<'a>); 4]) = match container {
            Type::Slice(element) => {
                let output = if position {
                    element.as_ref().clone()
                } else {
                    container.clone()
                };
                let vec =
                    |method: VecMethod| self.runtime_member(RuntimeValue::Vec, method.as_str());
                let get_mut = if !position {
                    VecMethod::GetMutRange
                } else if boxed_mutable_reference(element, self.index) {
                    VecMethod::GetMut
                } else {
                    VecMethod::Get
                };
                let get = if position {
                    VecMethod::Get
                } else {
                    VecMethod::GetRange
                };
                let indexing = |mutable: bool| {
                    self.index_function(
                        container,
                        &Type::Reference {
                            mutable,
                            pointee: Ty::new(output.clone()),
                        },
                    )
                };
                let (Some(shared), Some(lent)) = (indexing(false), indexing(true)) else {
                    self.error(span, "rydshift: a slice's `SliceIndex` of no element");
                    return None;
                };
                let indexed = |function: JsExpression<'a>| {
                    let at_index = if position {
                        self.js.ident(at)
                    } else {
                        crossed()
                    };
                    self.js
                        .call(function, [held(), at_index, self.js.ident(&location.name)])
                };
                let members = [
                    (
                        TraitMethod::SliceIndexGet,
                        self.js.call(vec(get), [held(), crossed()]),
                    ),
                    (
                        TraitMethod::SliceIndexGetMut,
                        self.js.call(vec(get_mut), [held(), crossed()]),
                    ),
                    (TraitMethod::Index, indexed(shared)),
                    (TraitMethod::IndexMut, indexed(lent)),
                ];
                (output, members)
            }
            Type::Str if !position => {
                let text =
                    |method: StrMethod| self.runtime_member(RuntimeValue::Str, method.as_str());
                let members = [
                    (
                        TraitMethod::SliceIndexGet,
                        self.js.call(text(StrMethod::GetRange), [held(), crossed()]),
                    ),
                    (
                        TraitMethod::SliceIndexGetMut,
                        self.js
                            .call(text(StrMethod::GetRangeMut), [held(), crossed()]),
                    ),
                    (
                        TraitMethod::Index,
                        self.js.call(
                            text(StrMethod::SliceRange),
                            [held(), crossed(), self.js.ident(&location.name)],
                        ),
                    ),
                    (
                        TraitMethod::IndexMut,
                        self.js.call(
                            text(StrMethod::SliceRangeMut),
                            [held(), crossed(), self.js.ident(&location.name)],
                        ),
                    ),
                ];
                (Type::Str, members)
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(_, _)
            | Type::Host(_) => {
                self.error(span, "rydshift: a `SliceIndex` of what is no slice or text");
                return None;
            }
        };
        let params = |mutable: bool| {
            vec![
                JsParam {
                    name: target.to_string(),
                    ty: Some(self.compile_type(&Type::Reference {
                        mutable,
                        pointee: Ty::new(container.clone()),
                    })),
                    optional: false,
                },
                JsParam {
                    name: at.to_string(),
                    ty: Some(self.compile_type(index)),
                    optional: false,
                },
                self.location_param(),
            ]
        };
        let record = self.js.object(members.into_iter().map(|(method, body)| {
            let mutable = matches!(
                method,
                TraitMethod::SliceIndexGetMut | TraitMethod::IndexMut
            );
            // A run of a slice is written as the slice it is, which the runtime gives as its window.
            let gives = (!position && matches!(container, Type::Slice(_))).then(|| {
                let run = Type::Reference {
                    mutable: false,
                    pointee: Ty::new(container.clone()),
                };
                self.compile_type(&match method {
                    TraitMethod::SliceIndexGet | TraitMethod::SliceIndexGetMut => {
                        Type::Std(StdType::Option, Tys::new(vec![run]))
                    }
                    _ => run,
                })
            });
            (
                method.as_str().to_string(),
                self.js
                    .constrained_arrow_expr(Vec::new(), params(mutable), gives, body),
            )
        }));
        // What a position reaches is an element, whose glue the record carries.
        Some(if position {
            self.with_associated_glue(record, StdAssociatedType::Output, &output)
        } else {
            record
        })
    }
}

/// The proof of `SliceIndex` among `impls`: a call's own bound, or the bound of the standard impl
/// of `Index` or `IndexMut` it selects.
pub(crate) fn slice_index_proof(impls: &[Proof]) -> Option<&Proof> {
    let indexing = |proof: &&Proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::SliceIndex);
    impls.iter().find(indexing).or_else(|| {
        impls
            .iter()
            .flat_map(|proof| proof.nested.iter())
            .find(indexing)
    })
}

impl<'a> TsCodegen<'_, 'a> {
    /// `value`, a reference to a slice, a vector or text of type `container`, as what a
    /// `SliceIndex` record's member takes: a string held as an object read for its text or lent it
    /// through itself, and a mutable reference not held boxed read for what it lends.
    pub(crate) fn slice_index_container(
        &self,
        value: JsExpression<'a>,
        container: &Type,
        mutable: bool,
    ) -> JsExpression<'a> {
        if self.holds_string_objects() && matches!(container, Type::Std(StdType::String, _)) {
            if mutable {
                self.lent_str(value)
            } else {
                self.text_of(value, container)
            }
        } else if mutable && !self.reference_is_boxed(container) {
            self.js.call(self.runtime(RuntimeValue::Deref), [value])
        } else {
            value
        }
    }

    /// A call of `member` of the record `indexing` proves, handed `operands`: the slice or text as
    /// `slice_index_container` gives it, the index as the program holds it, and where an `index`
    /// is called.
    pub(crate) fn slice_index_call(
        &self,
        member: TraitMethod,
        indexing: &Proof,
        operands: Vec<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        match self.trait_record(indexing, span) {
            Some(record) => self.js.call(self.js.member(record, member.as_str()), operands),
            None => self.rejected(span, "rydshift: an index of a type generic code is handed, without its `SliceIndex` record"),
        }
    }
}
