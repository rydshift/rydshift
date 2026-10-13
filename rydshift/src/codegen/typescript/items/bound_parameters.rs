//! Dictionary parameters for generic bounds.

use super::super::js::Param as JsParam;
use super::super::names::Positional;
use super::super::runtime::iterator::IteratorRecordMethod;
use super::super::runtime::ordering::TraitMethod;
use super::super::runtime::records::RecordParameter;
use super::super::{BoundDictionary, TsCodegen};
use crate::codegen::traits::Codegen;
use crate::ir::call::TraitId;
use crate::ir::generics::TraitRef;
use crate::ir::std_item::{StdTrait, StdType};
use crate::ir::types::{AssociatedTypeId, StdAssociatedType, Type};

impl<'a> TsCodegen<'_, 'a> {
    /// One dictionary parameter per bound, in declaration order. A bound whose self type is a
    /// projection still occupies its index: the proof names that index, and there is no type
    /// parameter to key the other maps with.
    pub(super) fn append_bound_parameters<'bound>(
        &self,
        bounds: impl Iterator<Item = &'bound TraitRef>,
        params: &mut Vec<JsParam<'a>>,
    ) {
        for (index, bound) in bounds.enumerate() {
            let Some(parameter) = self.bound_dictionary(index, bound) else {
                continue;
            };
            self.proof_dictionaries.borrow_mut().insert(
                index,
                BoundDictionary {
                    name: parameter.name.clone(),
                },
            );
            params.push(parameter);
        }
    }

    /// The parameter that takes the dictionary of `bound`, the bound with this index among
    /// its item's. None for a bound that has no dictionary.
    pub(super) fn bound_dictionary(&self, index: usize, bound: &TraitRef) -> Option<JsParam<'a>> {
        match &bound.self_ty {
            Type::Parameter(_) | Type::Projection { .. } => {}
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(_, _)
            | Type::Std(_, _) => return None,
        };
        let name = Positional::Dictionary.name(index);
        let ty = match bound.trait_id {
            TraitId::Std(StdTrait::Copy) => {
                let clone_ty = self.js.ty_function(
                    vec![JsParam {
                        name: RecordParameter::Value.as_str().to_string(),
                        ty: Some(self.compile_type(&bound.self_ty)),
                        optional: false,
                    }],
                    self.compile_type(&bound.self_ty),
                );
                self.js.ty_object(vec![(
                    TraitMethod::Clone.as_str().to_string(),
                    clone_ty,
                    true,
                )])
            }
            TraitId::User(symbol) => self.user_dictionary_type(symbol, bound),
            TraitId::Std(StdTrait::From | StdTrait::FromStr) => self.std_dictionary_type(bound),
            TraitId::Std(StdTrait::Iterator) => {
                let item = Type::Projection {
                    trait_ref: Box::new(bound.clone()),
                    associated: AssociatedTypeId::Std(StdAssociatedType::Item),
                };
                let next_ty = self.js.ty_function(
                    vec![JsParam {
                        name: RecordParameter::Iterator.as_str().to_string(),
                        ty: Some(self.compile_type(&bound.self_ty)),
                        optional: false,
                    }],
                    self.compile_type(&Type::Std(StdType::Option, vec![item])),
                );
                self.js.ty_object(vec![(
                    IteratorRecordMethod::Next.as_str().to_string(),
                    next_ty,
                    true,
                )])
            }
            TraitId::Std(
                StdTrait::Fmt(_)
                | StdTrait::Clone
                | StdTrait::PartialEq
                | StdTrait::PartialOrd
                | StdTrait::Ord
                | StdTrait::Hash
                | StdTrait::Default
                | StdTrait::Binary(_)
                | StdTrait::Assign(_)
                | StdTrait::Unary(_)
                | StdTrait::Index
                | StdTrait::Future,
            ) => self.std_dictionary_type(bound),
            TraitId::Std(
                StdTrait::Eq
                | StdTrait::Hasher
                | StdTrait::StructuralPartialEq
                | StdTrait::TrivialClone
                | StdTrait::Sized
                | StdTrait::MetaSized
                | StdTrait::Deref
                | StdTrait::DerefMut
                | StdTrait::IndexMut
                | StdTrait::IntoIterator
                | StdTrait::Into
                | StdTrait::TryFrom
                | StdTrait::TryInto
                | StdTrait::FromIterator
                | StdTrait::Drop
                | StdTrait::Fn
                | StdTrait::FnMut
                | StdTrait::FnOnce
                | StdTrait::Error
                | StdTrait::Destruct,
            ) => return None,
        };
        Some(JsParam {
            name,
            ty: Some(ty),
            optional: false,
        })
    }
}
