//! Dictionary parameters for generic bounds.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdTrait;

use super::super::calls::records::members::runtime_dictionary;
use super::super::js::Param as JsParam;
use super::super::names::Positional;
use super::super::runtime::records::RecordParameter;
use super::super::runtime::trait_records::TraitMethod;
use super::super::{BoundDictionary, TsCodegen};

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
                    trait_id: bound.trait_id,
                },
            );
            params.push(parameter);
        }
    }

    /// Whether `bound` takes a runtime dictionary parameter, without constructing its TypeScript
    /// type.
    pub(crate) fn has_bound_dictionary(bound: &TraitRef) -> bool {
        bound.mentions_parameters()
            && match bound.trait_id {
                TraitId::Std(StdTrait::Copy) | TraitId::User(_) => true,
                TraitId::Std(_) => runtime_dictionary(bound.trait_id),
            }
    }

    /// The parameter that takes the dictionary of `bound`, the bound with this index among
    /// its item's. None for a bound that has no dictionary.
    pub(crate) fn bound_dictionary(&self, index: usize, bound: &TraitRef) -> Option<JsParam<'a>> {
        // A bound naming no type parameter is proved where it is written.
        if !bound.mentions_parameters() {
            return None;
        }
        self.dictionary_parameter(index, bound)
    }

    /// The parameter of index `index` that a dictionary of `bound` is handed as, of the types
    /// `bound` names, whether or not they are parameters.
    pub(crate) fn dictionary_parameter(
        &self,
        index: usize,
        bound: &TraitRef,
    ) -> Option<JsParam<'a>> {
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
            TraitId::Std(_) if runtime_dictionary(bound.trait_id) => {
                self.std_dictionary_type(bound)
            }
            TraitId::Std(_) => return None,
        };
        Some(JsParam {
            name,
            ty: Some(ty),
            optional: false,
        })
    }
}
