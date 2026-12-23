//! The static requirement each method of a trait is in its protocol.

use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::item::{Trait, TraitMethod};

use super::super::inout::requirement_place;
use crate::SwiftCodegen;
use crate::body::locations::CALLER;
use crate::drops::glues::drop_glue_parameter;
use crate::generics::callables::{ErasedOf, erased};
use crate::generics::drop_glue_value_name;
use crate::items::consts::const_kind;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Declaration, Function as SwiftFunction, Param, Type as SwiftType};
use crate::types::parameter;

impl<'ir> SwiftCodegen<'ir> {
    /// The requirement of the protocol of `trait_item` `method` is: generic at the method's own
    /// type parameters and the witnesses of its bounds, numbered after the trait's as a default
    /// method numbers them, then handed the drop of each of its own type parameters whose values
    /// it may drop and of what its own bounds give, so an impl's method and the default both meet
    /// it.
    pub(crate) fn requirement(
        &self,
        method: &TraitMethod,
        trait_item: &Trait,
    ) -> Option<Declaration> {
        let parent = &trait_item.generics;
        let mut functions = erased(parent, ErasedOf::Parent);
        functions.extend(erased(&method.generics, ErasedOf::Function));
        let previous = self.erased.replace(functions);
        let bounds = parent
            .bounds
            .iter()
            .chain(&method.generics.bounds)
            .cloned()
            .enumerate()
            .collect();
        let outer = self.bounds.replace(bounds);
        let declared = self.declared_requirement(method, trait_item);
        self.erased.replace(previous);
        self.bounds.replace(outer);
        declared
    }

    fn declared_requirement(
        &self,
        method: &TraitMethod,
        trait_item: &Trait,
    ) -> Option<Declaration> {
        let parent = &trait_item.generics;
        let span = self.symbol_span(method.symbol);
        let Some(place) = span else {
            self.error_unplaced("rydshift: a method of a trait with no place in the source");
            return None;
        };
        let mut witnesses = self.type_parameters(&method.generics);
        self.bound_witnesses(&method.generics, parent.bounds.len(), place, &mut witnesses)?;
        let dropped = self.method_dropped(trait_item, &method.generics);
        for param in &dropped {
            witnesses.add_drop_glue(&param.id, self.parameter_name(&param.id));
        }
        // The glue of what its own bounds give, after the glue of its own parameters.
        let projected = self.own_projected_drops(parent.bounds.len(), &method.generics);
        let outer_projected = self.projected.replace(projected);
        let projected_generics = self.projected_drop_generics(&mut witnesses, place);
        let projected_params = self.projected_drop_params();
        self.projected.replace(outer_projected);
        projected_generics?;
        let (const_generics, const_requirements) =
            self.const_generics(method.generics.params.iter(), place)?;
        witnesses.generics.extend(const_generics);
        witnesses.requirements.extend(const_requirements);
        let Some(name) = self.symbol_name(method.symbol) else {
            self.error_unplaced("rydshift: a method the symbol table does not name");
            return None;
        };
        let mut params = Vec::new();
        for (position, ty) in method.params.iter().enumerate() {
            let passed = requirement_place(method, position);
            params.push(Param {
                escaping: true,
                label: None,
                name: format!("param{position}"),
                ty: match passed {
                    Some(pointee) => self.swift_inout_type(pointee, span)?,
                    None => self.requirement_slot_type(trait_item, ty, span)?,
                },
                inout: passed.is_some(),
            });
        }
        params.extend(witnesses.params);
        let (required_generics, required) =
            Self::required_params(&self.required_layouts(method.symbol));
        witnesses.generics.extend(required_generics);
        params.extend(required);
        for param in &method.generics.params {
            if let GenericParamKind::Const(_) = &param.kind {
                params.push(Param {
                    escaping: true,
                    label: None,
                    name: parameter(&param.id),
                    ty: SwiftType::Metatype(Box::new(const_kind(&param.id))),
                    inout: false,
                });
            }
        }
        for param in dropped {
            params.push(Param {
                escaping: true,
                label: None,
                name: drop_glue_value_name(&param.id),
                ty: SwiftType::Metatype(Box::new(drop_glue_parameter(&param.id))),
                inout: false,
            });
        }
        params.extend(projected_params);
        if method.caller.handed() {
            params.push(Param {
                escaping: true,
                label: None,
                name: CALLER.to_owned(),
                ty: Runtime::Location.ty(Vec::new()),
                inout: false,
            });
        }
        Some(Declaration::Function(SwiftFunction {
            name,
            is_static: true,
            generics: witnesses.generics,
            params,
            throws: Some(panics()),
            output: self.requirement_slot_type(trait_item, &method.output, span)?,
            requirements: witnesses.requirements,
            body: None,
        }))
    }
}
