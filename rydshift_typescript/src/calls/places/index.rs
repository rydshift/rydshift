//! The records of `Index` and `IndexMut`: a collection's, a map's, and the function a bound's is.

use super::super::super::TsCodegen;
use super::super::super::calls::collections::collection_namespace;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::collection::CollectionMethod;
use super::super::super::runtime::methods::StrMethod;
use super::super::super::runtime::records::RecordParameter;
use super::super::super::runtime::trait_records::TraitMethod;
use super::super::super::runtime::vec::VecMethod;
use super::super::super::types::boxed::boxed_mutable_reference;
use super::super::records::slice_index::slice_index_proof;
use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::c_str::CStrType;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::slice::generic_index;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, StdAssociatedType, Ty, Type};

impl<'a> TsCodegen<'_, 'a> {
    /// The record of a standard impl of `Index` or `IndexMut` of a sequence: its method indexes
    /// as a call of it does.
    pub(crate) fn index_record(
        &self,
        bound: &Proof,
        mutable: bool,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let self_ty = &bound.trait_ref.self_ty;
        let index = bound.trait_ref.types().next();
        if !mutable && matches!(self_ty, Type::Std(StdType::HashMap | StdType::BTreeMap, _)) {
            return self.map_index_record(bound, index?, span);
        }
        if let Some(index) = index.filter(|index| generic_index(index)) {
            return self.generic_index_record(bound, index, mutable, span);
        }
        // A `CString`'s index by `..` and a `CStr`'s from a position are the runtime's records.
        let c_str =
            |kind: CStrType| matches!(self_ty, Type::Std(StdType::CStr(held), _) if *held == kind);
        let by = |range: StdType| matches!(index, Some(Type::Std(held, _)) if *held == range);
        if !mutable && c_str(CStrType::CString) && by(StdType::RangeFull) {
            return Some(self.runtime_member(RuntimeValue::CStr, "Index"));
        }
        if !mutable && c_str(CStrType::CStr) && by(StdType::RangeFrom) {
            return Some(self.runtime_member(RuntimeValue::CStr, "IndexFrom"));
        }
        // An element by a position, or a range of them as a slice.
        let output = index.and_then(|index| match self_ty {
            Type::Str | Type::Std(StdType::String, _) if *index != Type::Int(IntType::Usize) => {
                Some(Type::Str)
            }
            _ => indexed_element(self_ty).map(|element| {
                if *index == Type::Int(IntType::Usize) {
                    element
                } else {
                    Type::Slice(Ty::new(element))
                }
            }),
        });
        let (Some(index), Some(function)) = (
            index,
            output.as_ref().and_then(|output| {
                // A range is a view where the record says where it lies, as what it places is.
                let viewed =
                    matches!(output, Type::Slice(_)) && self.places_lends(bound, StdTrait::Index);
                self.index_function(
                    self_ty,
                    &Type::Reference {
                        mutable: mutable || viewed,
                        pointee: Ty::new(output.clone()),
                    },
                )
            }),
        ) else {
            self.error(
                span,
                "rydshift: this impl of a standard trait is not generated",
            );
            return None;
        };
        let target = RecordParameter::Left.as_str();
        let position = RecordParameter::Right.as_str();
        let location = self.location_param();
        // Generic code borrows its value mutably as a reference object whatever the value is: a
        // string held as an object is lent as text by the runtime's own `slice_range_mut`.
        let lent_string = mutable
            && self.holds_string_objects()
            && matches!(self_ty, Type::Std(StdType::String, _))
            && *index != Type::Int(IntType::Usize);
        let value = if lent_string || !mutable || self.reference_is_boxed(self_ty) {
            self.js.ident(target)
        } else {
            self.js
                .call(self.runtime(RuntimeValue::Deref), [self.js.ident(target)])
        };
        let (method, indexed) = if mutable {
            let indexed = Type::Reference {
                mutable: true,
                pointee: Ty::new(self_ty.clone()),
            };
            (TraitMethod::IndexMut, self.compile_type(&indexed))
        } else {
            (TraitMethod::Index, self.generic_argument_type(self_ty))
        };
        let record = self.js.object([(
            method.as_str().to_string(),
            self.js.arrow_expr(
                vec![
                    JsParam {
                        name: target.to_string(),
                        ty: Some(indexed),
                        optional: false,
                    },
                    JsParam {
                        name: position.to_string(),
                        ty: Some(self.compile_type(index)),
                        optional: false,
                    },
                    self.location_param(),
                ],
                self.js.call(
                    function,
                    [
                        value,
                        // A position is read as the program holds it, which reports one past
                        // any length exactly; a range is read as the runtime's.
                        if *index == Type::Int(IntType::Usize) {
                            self.js.ident(position)
                        } else {
                            self.runtime_index(self.js.ident(position), index)
                        },
                        self.js.ident(&location.name),
                    ],
                ),
            ),
        )]);
        // What an element is indexed by position as; a range gives a slice, which no value holds.
        Some(match output {
            Some(element) if !mutable && *index == Type::Int(IntType::Usize) => {
                self.with_associated_glue(record, StdAssociatedType::Output, &element)
            }
            Some(_) | None => record,
        })
    }

    /// The record of a map's standard borrowed-key `Index` impl.
    pub(super) fn map_index_record(
        &self,
        proof: &Proof,
        index: &Type,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let Type::Reference {
            mutable: false,
            pointee: query,
        } = index
        else {
            self.error(
                span,
                "rydshift: a map's `Index` impl without a borrowed key",
            );
            return None;
        };
        let required = |witnessed, ty: &Type, what| {
            let Some(nested) = nested_standard(proof, witnessed, ty) else {
                self.error(span, what);
                return None;
            };
            self.trait_record(nested, span)
        };
        let (kind, records) = match &proof.trait_ref.self_ty {
            Type::Std(StdType::HashMap, arguments) => {
                let [key, _, state] = arguments.as_slice() else {
                    self.error(
                        span,
                        "rydshift: a hash map's `Index` impl without its types",
                    );
                    return None;
                };
                (
                    CollectionKind::HashMap,
                    vec![
                        required(
                            StdTrait::View(ViewTrait::Borrow),
                            key,
                            "rydshift: a hash map's `Index` impl without its key's `Borrow` proof",
                        )?,
                        required(
                            StdTrait::Hash,
                            query,
                            "rydshift: a hash map's `Index` impl without its query's `Hash` proof",
                        )?,
                        required(
                            StdTrait::PartialEq,
                            query,
                            "rydshift: a hash map's `Index` impl without its query's equality proof",
                        )?,
                        required(
                            StdTrait::BuildHasher,
                            state,
                            "rydshift: a hash map's `Index` impl without its state's `BuildHasher` proof",
                        )?,
                    ],
                )
            }
            Type::Std(StdType::BTreeMap, arguments) => {
                let [key, _] = arguments.as_slice() else {
                    self.error(
                        span,
                        "rydshift: a tree map's `Index` impl without its types",
                    );
                    return None;
                };
                (
                    CollectionKind::BTreeMap,
                    vec![
                        required(
                            StdTrait::View(ViewTrait::Borrow),
                            key,
                            "rydshift: a tree map's `Index` impl without its key's `Borrow` proof",
                        )?,
                        required(
                            StdTrait::Ord,
                            query,
                            "rydshift: a tree map's `Index` impl without its query's `Ord` proof",
                        )?,
                    ],
                )
            }
            _ => return None,
        };
        let target = RecordParameter::Left.as_str();
        let position = RecordParameter::Right.as_str();
        let location = self.location_param();
        let mut arguments = vec![
            self.js.ident(target),
            self.looked_up(self.js.ident(position), index),
        ];
        arguments.extend(records);
        arguments.push(self.js.ident(&location.name));
        let record = self.js.object([(
            TraitMethod::Index.as_str().to_string(),
            self.js.arrow_expr(
                vec![
                    JsParam {
                        name: target.to_string(),
                        ty: Some(self.compile_type(&proof.trait_ref.self_ty)),
                        optional: false,
                    },
                    JsParam {
                        name: position.to_string(),
                        ty: Some(self.compile_type(index)),
                        optional: false,
                    },
                    location,
                ],
                self.js.call(
                    self.runtime_member(
                        collection_namespace(kind),
                        CollectionMethod::IndexBorrowed.as_str(),
                    ),
                    arguments,
                ),
            ),
        )]);
        let value = match &proof.trait_ref.self_ty {
            Type::Std(_, arguments) => arguments.get(1),
            _ => None,
        };
        Some(match value {
            Some(value) => self.with_associated_glue(record, StdAssociatedType::Output, value),
            None => record,
        })
    }

    /// The runtime function a standard `index` or `index_mut` of `receiver` that gives `output`
    /// calls: a mutable borrow of an element is given in a reference object where it is changed
    /// through one, and as itself where it is an object or the borrow is shared; a range of
    /// elements as a view.
    pub(crate) fn index_function(
        &self,
        receiver: &Type,
        output: &Type,
    ) -> Option<JsExpression<'a>> {
        let Type::Reference { mutable, pointee } = output else {
            return None;
        };
        let range = matches!(pointee.peel_references(), Type::Slice(_));
        let boxed = *mutable && boxed_mutable_reference(pointee, self.index);
        match receiver.peel_references() {
            Type::Std(StdType::String, _)
                if *mutable
                    && self.holds_string_objects()
                    && matches!(pointee.peel_references(), Type::Str) =>
            {
                Some(
                    self.runtime_member(
                        RuntimeValue::RustString,
                        if self.places_pieces() {
                            StrMethod::PlacedSliceRangeMut
                        } else {
                            StrMethod::SliceRangeMut
                        }
                        .as_str(),
                    ),
                )
            }
            Type::Str | Type::Std(StdType::String, _)
                if matches!(pointee.peel_references(), Type::Str) =>
            {
                Some(
                    self.runtime_member(
                        RuntimeValue::Str,
                        if *mutable {
                            StrMethod::SliceRangeMut
                        } else {
                            StrMethod::SliceRange
                        }
                        .as_str(),
                    ),
                )
            }
            Type::Std(StdType::VecDeque, _) if !range => Some(
                self.runtime_member(
                    collection_namespace(CollectionKind::VecDeque),
                    if boxed {
                        CollectionMethod::IndexMut
                    } else {
                        CollectionMethod::Index
                    }
                    .as_str(),
                ),
            ),
            Type::Std(StdType::Vec, _) | Type::Array { .. } | Type::Slice(_) => {
                let method = match (range, *mutable) {
                    (true, true) => VecMethod::IndexMutRange,
                    // A range of a shared slice whose address the crate reads is a view, at
                    // the address of its elements; any other is a copy.
                    (true, false) if self.addressed.own().holds(pointee.peel_references()) => {
                        VecMethod::IndexMutRange
                    }
                    (true, false) => VecMethod::IndexRange,
                    (false, _) if boxed && self.unchecked() => VecMethod::IndexMutUnchecked,
                    (false, _) if boxed => VecMethod::IndexMut,
                    (false, _) if self.unchecked() => VecMethod::IndexUnchecked,
                    (false, _) => VecMethod::Index,
                };
                Some(self.runtime_member(RuntimeValue::Vec, method.as_str()))
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Std(_, _)
            | Type::Parameter(_)
            | Type::Projection { .. } => None,
        }
    }
}

pub(crate) fn nested_standard<'a>(
    proof: &'a Proof,
    wanted: StdTrait,
    self_ty: &Type,
) -> Option<&'a Proof> {
    proof.nested.iter().find_map(|nested| {
        if nested.trait_ref.trait_id == TraitId::Std(wanted) && nested.trait_ref.self_ty == *self_ty
        {
            Some(nested)
        } else {
            nested_standard(nested, wanted, self_ty)
        }
    })
}

/// What a standard sequence that implements `Index` and `IndexMut` holds, which it indexes.
fn indexed_element(ty: &Type) -> Option<Type> {
    match ty {
        Type::Std(StdType::Vec | StdType::VecDeque, held) => held.first().cloned(),
        Type::Array { element, .. } | Type::Slice(element) => Some(element.as_ref().clone()),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Adt(..)
        | Type::Std(_, _)
        | Type::Parameter(_)
        | Type::Projection { .. } => None,
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `Index` or `IndexMut` of a slice, a vector or text by `index`, a type
    /// generic code is handed: what the `SliceIndex` its impl is bound by reaches.
    fn generic_index_record(
        &self,
        bound: &Proof,
        index: &Type,
        mutable: bool,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let self_ty = &bound.trait_ref.self_ty;
        let target = RecordParameter::Left.as_str();
        let position = RecordParameter::Right.as_str();
        let location = self.location_param();
        let container = self.slice_index_container(self.js.ident(target), self_ty, mutable);
        let (method, indexed) = if mutable {
            let indexed = Type::Reference {
                mutable: true,
                pointee: Ty::new(self_ty.clone()),
            };
            (TraitMethod::IndexMut, self.compile_type(&indexed))
        } else {
            (TraitMethod::Index, self.generic_argument_type(self_ty))
        };
        let Some(indexing) = slice_index_proof(std::slice::from_ref(bound)) else {
            self.error(
                span,
                "rydshift: an index generic code is handed, without its `SliceIndex`",
            );
            return None;
        };
        let reached = self.slice_index_call(
            method,
            indexing,
            vec![
                container,
                self.js.ident(position),
                self.js.ident(&location.name),
            ],
            span,
        );
        Some(self.js.object([(
            method.as_str().to_string(),
            self.js.arrow_expr(
                vec![
                    JsParam {
                        name: target.to_string(),
                        ty: Some(indexed),
                        optional: false,
                    },
                    JsParam {
                        name: position.to_string(),
                        ty: Some(self.compile_type(index)),
                        optional: false,
                    },
                    location,
                ],
                reached,
            ),
        )]))
    }
}
