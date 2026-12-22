//! The vtable types of the trait objects of the standard library's comparison, dereference,
//! indexing and view traits, of `ToString` and of the traits of descriptors: the record of the object's trait over the value it
//! erases, spread and by name, each supertrait's record by name, and the glue that drops the
//! value.

use oxc_ast::ast::TSType;
use rydshift_ir::call::TraitId;
use rydshift_ir::operator::BinaryOp;
use rydshift_ir::std_item::descriptors::DescriptorTrait;
use rydshift_ir::std_item::process::ProcessType;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::{
    AssociatedTypeId, IntType, StdAssociatedType, TraitObject, Ty, Type, Tys,
};

use crate::TsCodegen;
use crate::js::Param as JsParam;
use crate::runtime::records::RecordParameter;
use crate::runtime::trait_records::{TraitMethod, TraitRecordMember};

/// A trait whose object's vtable is typed here.
#[derive(Clone, Copy)]
enum Erased {
    PartialEq,
    PartialOrd,
    Deref,
    DerefMut,
    Index,
    IndexMut,
    View(ViewTrait),
    ToString,
    Assign(BinaryOp),
    /// A trait of descriptors whose method takes `&self`.
    Descriptor(DescriptorTrait),
}

impl Erased {
    fn of(trait_id: TraitId) -> Option<Erased> {
        let TraitId::Std(std_trait) = trait_id else {
            return None;
        };
        if std_trait == StdTrait::PartialEq {
            Some(Erased::PartialEq)
        } else if std_trait == StdTrait::PartialOrd {
            Some(Erased::PartialOrd)
        } else if std_trait == StdTrait::Deref {
            Some(Erased::Deref)
        } else if std_trait == StdTrait::DerefMut {
            Some(Erased::DerefMut)
        } else if std_trait == StdTrait::Index {
            Some(Erased::Index)
        } else if std_trait == StdTrait::IndexMut {
            Some(Erased::IndexMut)
        } else if let StdTrait::View(view) = std_trait {
            Some(Erased::View(view))
        } else if std_trait == StdTrait::ToString {
            Some(Erased::ToString)
        } else if let StdTrait::Assign(op) = std_trait {
            Some(Erased::Assign(op))
        } else if let StdTrait::Descriptor(
            descriptor @ (DescriptorTrait::AsFd
            | DescriptorTrait::AsRawFd
            | DescriptorTrait::IsTerminal),
        ) = std_trait
        {
            Some(Erased::Descriptor(descriptor))
        } else {
            None
        }
    }

    /// The name a vtable holds the trait's record by.
    fn member(self) -> Option<String> {
        Some(match self {
            Erased::Assign(op) => format!("{}Assign", TraitRecordMember::of_binary(op)?.as_str()),
            Erased::PartialEq
            | Erased::PartialOrd
            | Erased::Deref
            | Erased::DerefMut
            | Erased::Index
            | Erased::IndexMut
            | Erased::View(_)
            | Erased::ToString
            | Erased::Descriptor(_) => self.named()?.as_str().to_string(),
        })
    }

    /// The name of the record of a trait that is no operator.
    fn named(self) -> Option<TraitRecordMember> {
        Some(match self {
            Erased::PartialEq => TraitRecordMember::PartialEq,
            Erased::PartialOrd => TraitRecordMember::PartialOrd,
            Erased::Deref => TraitRecordMember::Deref,
            Erased::DerefMut => TraitRecordMember::DerefMut,
            Erased::Index => TraitRecordMember::Index,
            Erased::IndexMut => TraitRecordMember::IndexMut,
            Erased::View(view) => TraitRecordMember::of_view(view),
            Erased::ToString => TraitRecordMember::ToString,
            Erased::Descriptor(descriptor) => TraitRecordMember::Descriptor(descriptor),
            Erased::Assign(_) => return None,
        })
    }

    /// The supertrait whose record the vtable holds by name beside its own.
    fn supertrait(self) -> Option<Erased> {
        match self {
            Erased::PartialOrd => Some(Erased::PartialEq),
            Erased::DerefMut => Some(Erased::Deref),
            Erased::IndexMut => Some(Erased::Index),
            Erased::View(ViewTrait::BorrowMut) => Some(Erased::View(ViewTrait::Borrow)),
            Erased::PartialEq
            | Erased::Deref
            | Erased::Index
            | Erased::View(ViewTrait::AsRef | ViewTrait::AsMut | ViewTrait::Borrow)
            | Erased::ToString
            | Erased::Assign(_)
            | Erased::Descriptor(_) => None,
        }
    }
}

/// What a method of the record gives: a shared borrow of a type, a mutable one, or a value.
enum Given<'ty> {
    Shared(&'ty Type),
    Lent(&'ty Type),
    Value(Type),
}

impl<'a> TsCodegen<'_, 'a> {
    /// The vtable type of `object`, a trait object of one of these traits; `None` for any other,
    /// and where the object names no type its record gives.
    pub(super) fn std_object_vtable_type(&self, object: &TraitObject) -> Option<TSType<'a>> {
        let erased = Erased::of(object.trait_id)?;
        let mut keyed = vec![(erased.member()?, self.erased_record(erased, object)?, true)];
        if let Some(supertrait) = erased.supertrait() {
            keyed.push((
                supertrait.member()?,
                self.erased_record(supertrait, object)?,
                true,
            ));
        }
        Some(self.js.ty_intersection(vec![
            self.erased_record(erased, object)?,
            self.js.ty_object(keyed),
            self.dyn_runtime_members(),
        ]))
    }

    /// The record type of `erased` over the value `object` erases.
    fn erased_record(&self, erased: Erased, object: &TraitObject) -> Option<TSType<'a>> {
        let argument = object.types().next();
        let bound = |name: StdAssociatedType| object.fixed_named(&AssociatedTypeId::Std(name));
        Some(match erased {
            // Whether the value's type is `Eq` too, which the record of an impl of it says.
            Erased::PartialEq => self.js.ty_intersection(vec![
                self.erased_method(TraitMethod::Eq, Some(argument?), Given::Value(Type::Bool)),
                self.js.ty_literal(vec![
                    self.js
                        .optional_property_signature("isEq", self.js.ty_boolean()),
                ]),
            ]),
            Erased::PartialOrd => self.erased_method(
                TraitMethod::PartialCmp,
                Some(argument?),
                Given::Value(Type::Std(
                    StdType::Option,
                    Tys::new(vec![Type::Std(StdType::Ordering, Tys::new(Vec::new()))]),
                )),
            ),
            Erased::Deref => self.erased_method(
                TraitMethod::Deref,
                None,
                Given::Shared(bound(StdAssociatedType::Target)?),
            ),
            Erased::DerefMut => self.erased_method(
                TraitMethod::DerefMut,
                None,
                Given::Lent(bound(StdAssociatedType::Target)?),
            ),
            Erased::Index => self.erased_method(
                TraitMethod::Index,
                Some(argument?),
                Given::Shared(bound(StdAssociatedType::Output)?),
            ),
            Erased::IndexMut => self.erased_method(
                TraitMethod::IndexMut,
                Some(argument?),
                Given::Lent(bound(StdAssociatedType::Output)?),
            ),
            Erased::View(view) => {
                let viewed = argument?;
                let given = if view.mutable() {
                    Given::Lent(viewed)
                } else {
                    Given::Shared(viewed)
                };
                self.erased_method(TraitMethod::of_view(view), None, given)
            }
            Erased::ToString => self.erased_method(
                TraitMethod::ToString,
                None,
                Given::Value(Type::Std(StdType::String, Tys::new(Vec::new()))),
            ),
            Erased::Descriptor(descriptor) => self.erased_method(
                TraitMethod::Descriptor(descriptor),
                None,
                Given::Value(match descriptor {
                    DescriptorTrait::AsFd => Type::Std(
                        StdType::Process(ProcessType::BorrowedFd),
                        Tys::new(Vec::new()),
                    ),
                    DescriptorTrait::AsRawFd
                    | DescriptorTrait::FromRawFd
                    | DescriptorTrait::IntoRawFd => Type::Int(IntType::I32),
                    DescriptorTrait::IsTerminal => Type::Bool,
                }),
            ),
            // The place it changes, which a value-like type's is a reference object of.
            Erased::Assign(op) => self.erased_method(
                TraitMethod::of_assign(op)?,
                Some(argument?),
                Given::Value(Type::Unit),
            ),
        })
    }

    /// `{ method(left: unknown, right?, at?): given }`: a method of a record over the value an
    /// object erases, which takes `right` and where it is called where it takes a right side.
    fn erased_method(
        &self,
        method: TraitMethod,
        right: Option<&Type>,
        given: Given<'_>,
    ) -> TSType<'a> {
        let mut params = vec![JsParam {
            name: RecordParameter::Left.as_str().to_string(),
            ty: Some(self.js.ty_unknown()),
            optional: false,
        }];
        if let Some(right) = right {
            params.push(JsParam {
                name: RecordParameter::Right.as_str().to_string(),
                ty: Some(self.compile_type(right)),
                optional: false,
            });
            params.push(self.location_param());
        }
        let output = match given {
            Given::Shared(ty) => self.compile_type(&Type::Reference {
                mutable: false,
                pointee: Ty::new(ty.clone()),
            }),
            Given::Lent(ty) => self.of_either(|| self.mutable_target(ty)),
            Given::Value(ty) => self.compile_type(&ty),
        };
        // A method, so a record of the concrete type, whose methods take that type, fits it.
        self.js.ty_literal(vec![self.js.method_signature(
            method.as_str(),
            Vec::new(),
            params,
            output,
        )])
    }
}
