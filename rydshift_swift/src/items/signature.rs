//! What a function is generic at beside its own parameters, as every function of a member is
//! declared, with a body or reached through an island: its name, the witnesses of its bounds, the
//! constants and layouts it is handed, and the parameters after its own.

use rydshift_ir::body::Body;
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::item::Function;
use rydshift_ir::symbol::SpanId;

use super::Member;
use super::defaults::erases_output;
use super::names::{laid_default, method_name};
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::body::locations::CALLER;
use crate::drops::glues::drop_glue_parameter;
use crate::generics::{Witnesses, type_params};
use crate::runtime::Runtime;
use crate::swift::{Generic, Param, Relation, Requirement, Type as SwiftType};

/// A function's name and what it is generic at beside its own parameters.
pub(crate) struct Signature {
    pub(crate) name: String,
    pub(crate) witnesses: Witnesses,
    consts: Vec<Param>,
    layouts: Vec<Param>,
}

impl<'ir> SwiftCodegen<'ir> {
    /// The signature of `function`, a member of `member` that Rust names `rust_name`, and the
    /// lowering of `body`, the body it runs, which declares the layouts and constants it reads.
    pub(crate) fn member_signature<'module>(
        &'module self,
        function: &'ir Function,
        member: Member<'ir>,
        rust_name: String,
        place: SpanId,
        body: &'ir Body,
    ) -> Option<(Signature, Lowering<'ir, 'module>)> {
        let mut witnesses = self.type_parameters(&function.generics);
        let parent = match member {
            Member::Module => None,
            Member::Inherent(parent) => {
                // The impl's type parameters its type does not hold in their places, but those it
                // takes as functions.
                let mut declared: Vec<Generic> = {
                    let unplaced = self.unplaced.borrow();
                    type_params(parent)
                        .filter(|param| unplaced.contains(&param.id) && !self.is_erased(&param.id))
                        .map(|param| Generic {
                            name: self.parameter_name(&param.id),
                            conforms: None,
                        })
                        .collect()
                };
                declared.append(&mut witnesses.generics);
                witnesses.generics = declared;
                self.bound_witnesses(parent, 0, place, &mut witnesses)?;
                // A projection of its type's a bound proves is the parameter the type holds it as.
                for (projection, parameter) in self.held_projections.borrow().iter() {
                    if let Some(proven) = self.proven_projection_type(projection) {
                        witnesses.requirements.push(Requirement {
                            left: proven,
                            relation: Relation::Same,
                            right: parameter.clone(),
                        });
                    }
                }
                Some(parent)
            }
            Member::Platform(parent) => {
                let own = std::mem::take(&mut witnesses.generics);
                witnesses.generics = self.type_parameters(parent).generics;
                witnesses.generics.extend(own);
                self.bound_witnesses(parent, 0, place, &mut witnesses)?;
                Some(parent)
            }
            Member::TraitImpl { parent, .. } => Some(parent),
            Member::TraitDefault(trait_item) => Some(&trait_item.generics),
        };
        let offset = parent.map_or(0, |parent| parent.bounds.len());
        self.bound_witnesses(&function.generics, offset, place, &mut witnesses)?;
        for (param, _) in self.dropping.borrow().iter() {
            witnesses.add_drop_glue(param, self.parameter_name(param));
        }
        self.projected_drop_generics(&mut witnesses, place)?;
        let mut lowering = Lowering::new(self, body, function.symbol);
        if function.caller.tracks() {
            lowering.reserve_caller();
        }
        let (layout_generics, layouts) = lowering.layout_params();
        witnesses.generics.extend(layout_generics);
        // A function of a module or of a type's own impl is handed the value of each const
        // parameter, its impl's first, and a default of a trait generic over constants the
        // trait's; a method of a trait is handed its own, which each call through the trait
        // hands, after the trait's.
        let trait_consts = match member {
            Member::TraitDefault(trait_item) => trait_item
                .generics
                .params
                .iter()
                .any(|param| matches!(param.kind, GenericParamKind::Const(_))),
            Member::Module
            | Member::Inherent(_)
            | Member::Platform(_)
            | Member::TraitImpl { .. } => false,
        };
        let (const_generics, const_requirements, consts) = match member {
            Member::Module | Member::TraitImpl { .. } => {
                lowering.const_params(function.generics.params.iter(), place)?
            }
            Member::Inherent(parent) | Member::Platform(parent) => lowering
                .const_params(parent.params.iter().chain(&function.generics.params), place)?,
            Member::TraitDefault(trait_item) => lowering.const_params(
                trait_item
                    .generics
                    .params
                    .iter()
                    .chain(&function.generics.params),
                place,
            )?,
        };
        witnesses.generics.extend(const_generics);
        witnesses.requirements.extend(const_requirements);
        // A default handed layouts or the trait's constants is reached through the member each
        // impl that takes it writes.
        let name = match member {
            Member::TraitImpl { trait_id, .. } => method_name(&rust_name, trait_id),
            Member::TraitDefault(trait_item)
                if !layouts.is_empty()
                    || trait_consts
                    || trait_item.methods.iter().any(|method| {
                        method
                            .default
                            .as_ref()
                            .is_some_and(|default| default.symbol == function.symbol)
                            && erases_output(trait_item, method)
                    }) =>
            {
                laid_default(&rust_name)
            }
            Member::Module
            | Member::Inherent(_)
            | Member::Platform(_)
            | Member::TraitDefault(_) => rust_name,
        };
        Some((
            Signature {
                name,
                witnesses,
                consts,
                layouts,
            },
            lowering,
        ))
    }

    /// The parameters of `function`, a member of `member`, after its own, which it pushes onto
    /// `swift_params`: its witnesses, what a call of the trait's method hands it, its constants,
    /// its layouts, its drop glue and where it was called from.
    pub(crate) fn trailing_params(
        &self,
        function: &Function,
        member: Member<'ir>,
        signature: &mut Signature,
        swift_params: &mut Vec<Param>,
    ) {
        let witnesses = &mut signature.witnesses;
        swift_params.extend(std::mem::take(&mut witnesses.params));
        // What each call of the trait's method hands the member that meets it, after the
        // witnesses as the requirement takes it.
        let (required_generics, required) = Self::required_params(&self.required.borrow());
        witnesses.generics.extend(required_generics);
        swift_params.extend(required);
        swift_params.append(&mut signature.consts);
        swift_params.append(&mut signature.layouts);
        for (param, name) in self.dropping.borrow().iter() {
            swift_params.push(Param {
                escaping: true,
                label: None,
                name: name.clone(),
                ty: SwiftType::Metatype(Box::new(drop_glue_parameter(param))),
                inout: false,
            });
        }
        swift_params.extend(self.projected_drop_params());
        if function.caller.tracks() {
            swift_params.push(caller_param(member));
        }
    }
}

/// The parameter a `#[track_caller]` function of `member` takes where it is called by: labeled as
/// the runtime's protocols label it in an impl of a standard trait.
pub(crate) fn caller_param(member: Member<'_>) -> Param {
    let label = match member {
        Member::TraitImpl {
            trait_id: TraitId::Std(_),
            ..
        } => Some("at".to_owned()),
        Member::Module
        | Member::Inherent(_)
        | Member::Platform(_)
        | Member::TraitImpl {
            trait_id: TraitId::User(_),
            ..
        }
        | Member::TraitDefault(_) => None,
    };
    Param {
        escaping: true,
        label,
        name: CALLER.to_owned(),
        ty: Runtime::Location.ty(Vec::new()),
        inout: false,
    }
}
