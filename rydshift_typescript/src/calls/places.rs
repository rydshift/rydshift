//! The records of standard impls whose methods give a borrow of a place: `Deref`, `DerefMut`,
//! `Index` and `IndexMut`, and the runtime function a standard `index` or `index_mut` calls.

pub(super) mod index;

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::c_str::CStrType;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Ty, Type, Tys};

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::cells::{CellMember, GuardMember, PeekMutMember};
use super::super::runtime::javascript::RcField;
use super::super::runtime::javascript::ReferenceField;
use super::super::runtime::records::RecordParameter;
use super::super::runtime::trait_records::TraitMethod;
use super::once::once_namespace;
use super::string_objects::STRING_TEXT;
use crate::index_number;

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
        // A pin of a reference is the reference.
        let self_ty = match &bound.trait_ref.self_ty {
            Type::Std(StdType::Pin, pinned)
                if let Some(reference @ Type::Reference { .. }) = pinned.first() =>
            {
                reference
            }
            self_ty => self_ty,
        };
        let mutable = trait_id == StdTrait::DerefMut;
        if let Some(pointer) = bound.pinned_pointer(trait_id) {
            return self.trait_record(pointer, span);
        }
        if mutable && let Type::Std(StdType::RefMut, guarded) = self_ty.peel_references() {
            let self_type = self.compile_type(self_ty);
            let guard = self.js.call(
                self.runtime_member(RuntimeValue::BorrowRefMut, CellMember::DerefMut.as_str()),
                [self.js.ident(parameter)],
            );
            let parameter_type = self.js.ty_union(vec![
                self_type,
                self.runtime_type_with_arguments(
                    super::super::runtime::types::RuntimeType::Ref,
                    vec![self.compile_type(self_ty)],
                ),
            ]);
            return Some(
                self.js.object([(
                    TraitMethod::DerefMut.as_str().to_string(),
                    self.js.arrow_expr(
                        vec![JsParam {
                            name: parameter.to_string(),
                            ty: Some(parameter_type),
                            optional: false,
                        }],
                        // The guard is the place of a value it lends; an object it lends is itself.
                        if guarded
                            .first()
                            .is_some_and(|target| self.reference_is_boxed(target))
                        {
                            guard
                        } else {
                            self.js.member(guard, ReferenceField::Value.as_str())
                        },
                    ),
                )]),
            );
        }
        // A `&mut` of a callable is handed to generic code as the function it borrows, which its
        // dereference gives: a reference object of it, where one is lent, reads it.
        if let Type::Reference {
            mutable: true,
            pointee,
        } = self_ty
            && self.reaches_function(pointee)
        {
            let method = if mutable {
                TraitMethod::DerefMut
            } else {
                TraitMethod::Deref
            };
            let record = self.js.object([(
                method.as_str().to_string(),
                self.js.arrow_expr(
                    vec![JsParam {
                        name: parameter.to_string(),
                        ty: Some(self.js.ty_union(vec![
                            self.compile_type(pointee),
                            self.runtime_type_with_arguments(
                                super::super::runtime::types::RuntimeType::Ref,
                                vec![self.compile_type(pointee)],
                            ),
                        ])),
                        optional: false,
                    }],
                    self.js.call(
                        self.runtime(RuntimeValue::Deref),
                        [self.js.ident(parameter)],
                    ),
                ),
            )]);
            return Some(self.with_associated_glue(record, StdAssociatedType::Target, pointee));
        }
        // Generic code borrows its value mutably as a reference object whatever the value is.
        let either = mutable
            && (matches!(self_ty, Type::Reference { .. }) || !self.reference_is_boxed(self_ty));
        let value = if either {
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
        // A reference's `Deref` is what it refers to: what a reference object reads, and a
        // value Rust shares, or an object of the runtime's a `&mut` lends, itself.
        if !mutable && let Type::Reference { .. } = self_ty {
            // The reference is reached through the `Ref` of where it lies, where a shared reference
            // to one keeps that.
            let shared = Type::Reference {
                mutable: false,
                pointee: Ty::new(self_ty.clone()),
            };
            let reference =
                if !self.addressed_reference(self_ty) && self.addressed_reference(&shared) {
                    self.js
                        .member(self.js.ident(parameter), ReferenceField::Value.as_str())
                } else {
                    self.js.ident(parameter)
                };
            let read = if self.reference_is_boxed(self_ty) {
                self.js.call(self.runtime(RuntimeValue::Deref), [reference])
            } else {
                reference
            };
            // One that keeps its place is the `Ref` of the value it refers to.
            let read = if self.addressed_reference(self_ty) {
                self.js.member(
                    self.js.call(
                        self.runtime_member(RuntimeValue::Ptr, "referredLent"),
                        [self.js.ident(parameter)],
                    ),
                    ReferenceField::Value.as_str(),
                )
            } else {
                read
            };
            let record = self.js.object([(
                TraitMethod::Deref.as_str().to_string(),
                self.js.arrow_expr(
                    vec![JsParam {
                        name: parameter.to_string(),
                        ty: Some(if self.addressed_reference(self_ty) {
                            self.lent_holder(self_ty)
                        } else {
                            self.compile_type(&Type::Reference {
                                mutable: false,
                                pointee: Ty::new(self_ty.clone()),
                            })
                        }),
                        optional: false,
                    }],
                    read,
                ),
            )]);
            let target = match self_ty {
                Type::Reference { pointee, .. } => pointee.as_ref(),
                other => other,
            };
            return Some(self.with_associated_glue(record, StdAssociatedType::Target, target));
        }
        let Some((held, target)) = standard_target(self_ty, self.holds_string_objects()) else {
            self.error(
                span,
                "rydshift: this impl of a standard trait is not generated",
            );
            return None;
        };
        // A `Cow` gives what it borrows, or the borrow of what it owns.
        if !mutable && matches!(self_ty, Type::Std(StdType::Cow, _)) {
            let record = self.js.object([(
                TraitMethod::Deref.as_str().to_string(),
                self.js.arrow_expr(
                    vec![JsParam {
                        name: parameter.to_string(),
                        ty: Some(self.compile_type(self_ty)),
                        optional: false,
                    }],
                    self.cow_deref(bound, value, span),
                ),
            )]);
            return Some(self.with_associated_glue(record, StdAssociatedType::Target, &target));
        }
        // A guard holds its value in a field, which a mutable borrow of a value-like type reads
        // through the guard's own reference object.
        let through_reference = mutable && self.reference_is_boxed(&target);
        let dereferenced = match held {
            // A box that is a cell holds its value.
            Held::Shared if !mutable && self.celled_box_type(self_ty) => {
                self.js.call(self.runtime(RuntimeValue::Deref), [value])
            }
            Held::Shared => value,
            Held::Field(_) if through_reference => value,
            Held::Field(member) => self.js.member(value, member),
            // A field the type holds by position is no reference object's: a mutable borrow of
            // a value-like target is a reference to the field.
            Held::Position(position) if through_reference => self.js.call(
                self.runtime(RuntimeValue::FieldRef),
                [value, self.js.number(index_number(position))],
            ),
            Held::Position(position) => {
                self.js.index(value, self.js.number(index_number(position)))
            }
            Held::Reference if mutable || !self.reference_is_boxed(&target) => value,
            Held::Reference => self.js.call(self.runtime(RuntimeValue::Deref), [value]),
            // A lazy cell lends what it makes: the place of a value-like one, an object itself.
            Held::Forced(namespace) => {
                let member = if !mutable {
                    "force"
                } else if self.reference_is_boxed(&target) {
                    "forceMutRef"
                } else {
                    "forceMut"
                };
                self.js
                    .call(self.runtime_member(namespace, member), [value])
            }
        };
        let method = if mutable {
            TraitMethod::DerefMut
        } else {
            TraitMethod::Deref
        };
        // Generic code hands the value it borrows, even where references to it keep their places.
        let borrowed = if mutable {
            self.compile_type(&Type::Reference {
                mutable,
                pointee: Ty::new(self_ty.clone()),
            })
        } else {
            self.compile_type(self_ty)
        };
        let parameter_type = if either {
            self.js.ty_union(vec![
                borrowed,
                self.runtime_type_with_arguments(
                    super::super::runtime::types::RuntimeType::Ref,
                    vec![self.compile_type(self_ty)],
                ),
            ])
        } else {
            borrowed
        };
        let record = self.js.object([(
            method.as_str().to_string(),
            self.js.arrow_expr(
                vec![JsParam {
                    name: parameter.to_string(),
                    ty: Some(parameter_type),
                    optional: false,
                }],
                dereferenced,
            ),
        )]);
        Some(if mutable {
            record
        } else {
            self.with_associated_glue(record, StdAssociatedType::Target, &target)
        })
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// `record`, of a standard impl, with the glue of `ty`, what the impl fixes `associated` at,
    /// where that has some: generic code drops a value of the associated type through it.
    pub(crate) fn with_associated_glue(
        &self,
        record: JsExpression<'a>,
        associated: StdAssociatedType,
        ty: &Type,
    ) -> JsExpression<'a> {
        let (Some(glue), Some(member)) = (
            self.drop_function(ty),
            self.associated_drop_member_name(&AssociatedTypeId::Std(associated)),
        ) else {
            return record;
        };
        self.js.object_with_spread(record, [(member, glue)])
    }

    /// What a shared borrow `value` of a standard pointer `ty` dereferences to, borrowed.
    pub(super) fn shared_target(
        &self,
        ty: &Type,
        value: JsExpression<'a>,
    ) -> Option<JsExpression<'a>> {
        let (held, target) = standard_target(ty, self.holds_string_objects())?;
        Some(match held {
            Held::Shared if self.celled_box_type(ty) => {
                self.js.call(self.runtime(RuntimeValue::Deref), [value])
            }
            Held::Shared => value,
            Held::Field(member) => self.js.member(value, member),
            Held::Position(position) => {
                self.js.index(value, self.js.number(index_number(position)))
            }
            Held::Reference if !self.reference_is_boxed(&target) => value,
            Held::Reference => self.js.call(self.runtime(RuntimeValue::Deref), [value]),
            Held::Forced(namespace) => self
                .js
                .call(self.runtime_member(namespace, "force"), [value]),
        })
    }
}

/// How a standard type holds what it dereferences to.
enum Held {
    /// It is that value, which shares its representation.
    Shared,
    /// In the field of this name, which a guard's reference object reads.
    Field(&'static str),
    /// In the field at this position, as a tuple struct holds it.
    Position(usize),
    /// In the reference object that represents a mutable borrow of a value-like target.
    Reference,
    /// Made by the closure of a lazy cell, whose runtime namespace forces it.
    Forced(RuntimeValue),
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
    // A pin is the pointer it pins, which dereferences as that pointer does.
    if *std_type == StdType::Pin {
        return held
            .first()
            .and_then(|pinned| standard_target(pinned, objects));
    }
    if *std_type == StdType::String && objects {
        return Some((Held::Field(STRING_TEXT), Type::Str));
    }
    if *std_type == StdType::String {
        return Some((Held::Shared, Type::Str));
    }
    if *std_type == StdType::Vec {
        return Some((Held::Shared, Type::Slice(Ty::new(first()?))));
    }
    // A `CString` is the bytes of the `CStr` it dereferences to.
    if *std_type == StdType::CStr(CStrType::CString) {
        return Some((
            Held::Shared,
            Type::Std(StdType::CStr(CStrType::CStr), Tys::new(Vec::new())),
        ));
    }
    if matches!(std_type, StdType::Box | StdType::ManuallyDrop) {
        return Some((Held::Shared, first()?));
    }
    if *std_type == StdType::Rc {
        return Some((Held::Field(RcField::Value.as_str()), first()?));
    }
    // What a `Cow` borrows or owns, and what an `AssertUnwindSafe` holds, is at `0`.
    if matches!(std_type, StdType::Cow | StdType::AssertUnwindSafe) {
        return Some((Held::Position(0), first()?));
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
    if matches!(std_type, StdType::LazyCell | StdType::LazyLock) {
        return Some((Held::Forced(once_namespace(*std_type)?), first()?));
    }
    None
}
