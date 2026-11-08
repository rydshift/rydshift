//! The records of standard impls whose methods give a borrow of a place: `Deref`, `DerefMut`,
//! `Index` and `IndexMut`, and the runtime function a standard `index` or `index_mut` calls.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::super::TsCodegen;
use super::super::calls::collections::collection_namespace;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::cells::{GuardMember, PeekMutMember};
use super::super::runtime::collection::CollectionMethod;
use super::super::runtime::javascript::RcField;
use super::super::runtime::ordering::TraitMethod;
use super::super::runtime::records::RecordParameter;
use super::super::runtime::vec::VecMethod;
use super::super::types::boxed_mutable_reference;
use super::string_objects::STRING_TEXT;

impl<'a> TsCodegen<'_, 'a> {
    /// The record of a standard impl of `Deref` or `DerefMut`, `trait_id`: its method
    /// dereferences as a call of it does.
    pub(crate) fn deref_record(
        &self,
        bound: &Proof,
        trait_id: StdTrait,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let parameter = RecordParameter::Value.as_str();
        let self_ty = &bound.trait_ref.self_ty;
        let mutable = trait_id == StdTrait::DerefMut;
        // Generic code borrows its value mutably as a reference object whatever the value is.
        let value = if mutable
            && (matches!(self_ty, Type::Reference { .. }) || !self.reference_is_boxed(self_ty))
        {
            self.js.call(
                self.runtime(RuntimeValue::Deref),
                [self.js.ident(parameter)],
            )
        } else {
            self.js.ident(parameter)
        };
        // A heap's guard sets the rest of the heap aside as it lends the greatest mutably.
        let value =
            if mutable && matches!(self_ty.peel_references(), Type::Std(StdType::PeekMut, _)) {
                self.js.call(
                    self.runtime_member(RuntimeValue::PeekMut, PeekMutMember::Place.as_str()),
                    [value],
                )
            } else {
                value
            };
        let Some((held, target)) = standard_target(self_ty, self.holds_string_objects()) else {
            self.error(
                span,
                "rydshift: this impl of a standard trait is not generated",
            );
            return None;
        };
        // A guard holds its value in a field, which a mutable borrow of a value-like type reads
        // through the guard's own reference object.
        let through_reference = mutable
            && self.reference_is_boxed(&Type::Reference {
                mutable: true,
                pointee: Box::new(target.clone()),
            });
        let dereferenced = match held {
            Held::Shared => value,
            Held::Field(_) if through_reference => value,
            Held::Field(member) => self.js.member(value, member),
            Held::Reference if mutable || !self.reference_is_boxed(&target) => value,
            Held::Reference => self.js.call(self.runtime(RuntimeValue::Deref), [value]),
        };
        let method = if mutable {
            TraitMethod::DerefMut
        } else {
            TraitMethod::Deref
        };
        Some(self.js.object([(
            method.as_str().to_string(),
            self.js.arrow_expr(
                vec![JsParam {
                    name: parameter.to_string(),
                    ty: Some(self.compile_type(&Type::Reference {
                        mutable,
                        pointee: Box::new(self_ty.clone()),
                    })),
                    optional: false,
                }],
                dereferenced,
            ),
        )]))
    }

    /// The record of a standard impl of `Index` or `IndexMut` of a sequence: its method indexes
    /// as a call of it does.
    pub(crate) fn index_record(
        &self,
        bound: &Proof,
        mutable: bool,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let self_ty = &bound.trait_ref.self_ty;
        let index = bound.trait_ref.arguments.first();
        if !mutable && matches!(self_ty, Type::Std(StdType::HashMap | StdType::BTreeMap, _)) {
            return self.map_index_record(bound, index?, span);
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
                    Type::Slice(Box::new(element))
                }
            }),
        });
        let (Some(index), Some(function)) = (
            index,
            output.and_then(|output| {
                self.index_function(
                    self_ty,
                    &Type::Reference {
                        mutable,
                        pointee: Box::new(output),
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
        // Generic code borrows its value mutably as a reference object whatever the value is.
        let value = if !mutable || self.reference_is_boxed(self_ty) {
            self.js.ident(target)
        } else {
            self.js
                .call(self.runtime(RuntimeValue::Deref), [self.js.ident(target)])
        };
        let (method, indexed) = if mutable {
            (
                TraitMethod::IndexMut,
                Type::Reference {
                    mutable: true,
                    pointee: Box::new(self_ty.clone()),
                },
            )
        } else {
            (TraitMethod::Index, self_ty.clone())
        };
        Some(self.js.object([(
            method.as_str().to_string(),
            self.js.arrow_expr(
                vec![
                    JsParam {
                        name: target.to_string(),
                        ty: Some(self.compile_type(&indexed)),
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
                        self.runtime_index(self.js.ident(position), index),
                        self.js.ident(&location.name),
                    ],
                ),
            ),
        )]))
    }

    /// The record of a map's standard borrowed-key `Index` impl.
    fn map_index_record(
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
        let mut arguments = vec![self.js.ident(target), self.js.ident(position)];
        arguments.extend(records);
        arguments.push(self.js.ident(&location.name));
        Some(self.js.object([(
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
        )]))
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
            Type::Str | Type::Std(StdType::String, _)
                if matches!(pointee.peel_references(), Type::Str) =>
            {
                Some(
                    self.runtime_member(
                        RuntimeValue::Str,
                        if *mutable {
                            super::super::runtime::StrMethod::SliceRangeMut
                        } else {
                            super::super::runtime::StrMethod::SliceRange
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
            | Type::Tuple(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(_, _)
            | Type::Std(_, _)
            | Type::Parameter(_)
            | Type::Projection { .. } => None,
        }
    }
}

fn nested_standard<'a>(proof: &'a Proof, wanted: StdTrait, self_ty: &Type) -> Option<&'a Proof> {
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
        | Type::Tuple(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Adt(_, _)
        | Type::Std(_, _)
        | Type::Parameter(_)
        | Type::Projection { .. } => None,
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// What a shared borrow `value` of a standard pointer `ty` dereferences to, borrowed.
    pub(super) fn shared_target(
        &self,
        ty: &Type,
        value: JsExpression<'a>,
    ) -> Option<JsExpression<'a>> {
        let (held, target) = standard_target(ty, self.holds_string_objects())?;
        Some(match held {
            Held::Shared => value,
            Held::Field(member) => self.js.member(value, member),
            Held::Reference if !self.reference_is_boxed(&target) => value,
            Held::Reference => self.js.call(self.runtime(RuntimeValue::Deref), [value]),
        })
    }
}

/// How a standard type holds what it dereferences to.
enum Held {
    /// It is that value, which shares its representation.
    Shared,
    /// In the field of this name.
    Field(&'static str),
    /// In the reference object that represents a mutable borrow of a value-like target.
    Reference,
}

/// What a standard type that implements `Deref` dereferences to, and how it holds it.
/// A string held as an object (`objects`) holds its text in a field.
fn standard_target(ty: &Type, objects: bool) -> Option<(Held, Type)> {
    if let Type::Reference {
        mutable: true,
        pointee,
    } = ty
    {
        return Some((Held::Reference, pointee.as_ref().clone()));
    }
    let Type::Std(std_type, held) = ty else {
        return None;
    };
    let first = || held.first().cloned();
    if *std_type == StdType::String && objects {
        return Some((Held::Field(STRING_TEXT), Type::Str));
    }
    if *std_type == StdType::String {
        return Some((Held::Shared, Type::Str));
    }
    if *std_type == StdType::Vec {
        return Some((Held::Shared, Type::Slice(Box::new(first()?))));
    }
    if matches!(std_type, StdType::Box | StdType::ManuallyDrop) {
        return Some((Held::Shared, first()?));
    }
    if *std_type == StdType::Rc {
        return Some((Held::Field(RcField::Value.as_str()), first()?));
    }
    // What a `Cow` borrows or owns, and what an `AssertUnwindSafe` holds, is at `0`.
    if matches!(std_type, StdType::Cow | StdType::AssertUnwindSafe) {
        return Some((Held::Field("0"), first()?));
    }
    if matches!(
        std_type,
        StdType::Ref
            | StdType::RefMut
            | StdType::MutexGuard
            | StdType::RwLockReadGuard
            | StdType::RwLockWriteGuard
            | StdType::PeekMut
    ) {
        return Some((Held::Field(GuardMember::Value.as_str()), first()?));
    }
    None
}
