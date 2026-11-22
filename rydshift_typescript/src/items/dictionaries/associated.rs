//! The members a dictionary holds of a trait's associated types, and a standard trait's dictionary.

use oxc_ast::ast::{TSSignature, TSType};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::item::AssociatedTypeDeclaration;
use rydshift_ir::types::{AssociatedTypeId, Type};

use super::super::super::TsCodegen;
use super::super::super::drops::carries_associated_glue;
use super::super::super::js::Param as JsParam;
use super::super::super::naming::associated_bound_member;
use super::super::super::runtime::records::RecordParameter;

impl<'a> TsCodegen<'_, 'a> {
    /// `Name_drop?: (value: T) => void`: the member of a record of `bound` that holds the drop
    /// glue of the associated type `T`.
    pub(crate) fn associated_drop_signature(
        &self,
        bound: &TraitRef,
        associated: &AssociatedTypeId,
    ) -> Option<TSSignature<'a>> {
        let projection = Type::Projection {
            trait_ref: Box::new(bound.clone()),
            associated: associated.clone(),
        };
        let glue = self.js.ty_function(
            vec![JsParam {
                name: RecordParameter::Value.as_str().to_string(),
                ty: Some(self.compile_type(&projection)),
                optional: false,
            }],
            self.js.ty_void(),
        );
        Some(
            self.js
                .optional_property_signature(&self.associated_drop_member_name(associated)?, glue),
        )
    }

    /// The dictionary parameters a record's member of a bound of `declaration`, a type generic
    /// over parameters of its own, takes of the bounds it declares of them, each with its place
    /// among those bounds, the parameter's index `first` past it, and each bound as `at` writes it.
    /// None where it declares none with a dictionary, and the member is the record itself.
    pub(crate) fn associated_own_dictionaries(
        &self,
        declaration: &AssociatedTypeDeclaration,
        first: usize,
        at: &dyn Fn(&TraitRef) -> TraitRef,
    ) -> Vec<(usize, JsParam<'a>)> {
        declaration
            .own_bounds
            .iter()
            .enumerate()
            .filter(|(_, bound)| self.bound_dictionary(0, bound).is_some())
            .filter_map(|(place, bound)| {
                let parameter = self.dictionary_parameter(first.checked_add(place)?, &at(bound))?;
                Some((place, parameter))
            })
            .collect()
    }

    /// The parameters a record's member of a bound of `declaration`, a type generic over
    /// parameters of its own, takes past its dictionaries for what each use of the bound hands of
    /// the layouts and the codecs the impl's proofs of the type's bounds need of those parameters
    /// (`Layouts::requirements`, `Layouts::codecs`), each codec's type as `at` writes it.
    pub(crate) fn associated_required_parameters(
        &self,
        declaration: &AssociatedTypeDeclaration,
        at: &dyn Fn(&Type) -> Type,
    ) -> Vec<JsParam<'a>> {
        let AssociatedTypeId::User(symbol) = declaration.id else {
            return Vec::new();
        };
        let mut params = self.bind_required(&self.required_layouts(symbol));
        params.extend(self.required_codecs(symbol, at));
        params
    }

    /// Whether a record's member of a bound of `declaration` is a function of what a use of the
    /// bound hands: the records of the bounds it declares of its own parameters, and the layouts
    /// and codecs the impl's proofs need of them.
    pub(crate) fn associated_member_handed(&self, declaration: &AssociatedTypeDeclaration) -> bool {
        !self
            .associated_own_dictionaries(declaration, 0, &Clone::clone)
            .is_empty()
            || !self
                .associated_required_parameters(declaration, &Clone::clone)
                .is_empty()
    }

    pub(crate) fn associated_bound_member_name(
        &self,
        associated: &AssociatedTypeId,
        bound_index: usize,
    ) -> Option<String> {
        let name = match associated {
            AssociatedTypeId::User(symbol) => self.krate.symbols.get(*symbol)?.name.as_str(),
            AssociatedTypeId::Std(associated) => associated.as_str(),
        };
        Some(associated_bound_member(name, bound_index))
    }

    /// The type of the record of a standard trait: its methods, and the glue of each
    /// associated type they hand out, where that type has some.
    pub(crate) fn std_dictionary_type(&self, bound: &TraitRef) -> TSType<'a> {
        let record = self.std_record_type(bound);
        if !carries_associated_glue(bound.trait_id) {
            return record;
        }
        let drops: Vec<_> = self
            .dictionary_projections(bound)
            .iter()
            .filter_map(|projection| {
                let Type::Projection { associated, .. } = projection else {
                    return None;
                };
                self.associated_drop_signature(bound, associated)
            })
            .collect();
        if drops.is_empty() {
            record
        } else {
            self.js
                .ty_intersection(vec![record, self.js.ty_literal(drops)])
        }
    }
}
