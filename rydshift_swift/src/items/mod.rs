//! The items of a module as Swift declarations.

pub(crate) mod adts;
mod constants;
pub(crate) mod consts;
mod defaults;
mod impls;
mod inherent;
pub(crate) mod inout;
mod isolated;
mod lent;
pub(crate) mod names;
pub(crate) mod objects;
pub(crate) mod projected;
mod scope;
mod shims;
mod standard;
mod traits;

pub(crate) use adts::{DISCRIMINANT, VARIANT, accessor, field_name};
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParamKind, Generics};
use rydshift_ir::item::{Code, Function, RequirementCaller, Trait};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::Type;

use self::inout::member_place;
use self::names::{laid_default, method_name};
use crate::SwiftCodegen;
use crate::body::locations::CALLER;
use crate::body::owned::Layer;
use crate::body::references::mut_ref;
use crate::body::{Dest, Lowering, MachineScope};
use crate::drops::glues::drop_glue_parameter;
use crate::generics::callables::{ErasedAs, ErasedOf, erased};
use crate::generics::type_params;
use crate::runtime::{Runtime, panics};
use crate::swift::{
    Declaration, Expression as SwiftExpression, Function as SwiftFunction, Generic, Param,
    Relation, Requirement, Statement, Type as SwiftType,
};
use crate::types::parameter;

/// Where a declaration of an item goes in its module's file.
pub(crate) enum Placed {
    /// In the module's namespace.
    Member(Declaration),
    /// At the file's top, as an extension of a type must be.
    FileScope(Declaration),
}

/// What a function is a member of, which decides who hands it the witnesses of its bounds.
#[derive(Clone, Copy)]
pub(crate) enum Member<'ir> {
    /// Its module's namespace: it is handed each.
    Module,
    /// The type of an impl of no trait: it is handed the impl's and its own.
    Inherent(&'ir Generics),
    /// The namespace of an impl of a type of the platform's, which no type of the crate's holds the
    /// impl's parameters of: it declares them, and is handed the impl's witnesses and its own.
    Platform(&'ir Generics),
    /// The witness of a trait impl, which holds the impl's: it is handed only its own, and
    /// is named as the trait's protocol names it.
    TraitImpl {
        implementation: SymbolId,
        parent: &'ir Generics,
        trait_id: TraitId,
    },
    /// The extension of a trait's protocol, whose `Self` witnesses the trait.
    TraitDefault(&'ir Trait),
}

impl<'ir> SwiftCodegen<'ir> {
    /// A function, a static member of its module's namespace, of its type, or of its impl's:
    /// what its type parameters bound by a trait a closure meets are is known while it is.
    pub(crate) fn function(
        &self,
        function: &'ir Function,
        member: Member<'ir>,
    ) -> Option<Declaration> {
        let parent = match member {
            Member::Module => None,
            Member::Inherent(parent)
            | Member::Platform(parent)
            | Member::TraitImpl { parent, .. } => Some(parent),
            Member::TraitDefault(trait_item) => Some(&trait_item.generics),
        };
        let mut functions = parent
            .map(|generics| erased(generics, ErasedOf::Parent))
            .unwrap_or_default();
        functions.extend(erased(&function.generics, ErasedOf::Function));
        // The runtime's iterator witness owns ordinary two-argument fold and try-fold folders.
        let iterator_method = matches!(
            member,
            Member::TraitImpl {
                trait_id: TraitId::Std(StdTrait::Iterator),
                ..
            }
        );
        let method_name = self.symbol_name(function.symbol);
        if matches!(method_name.as_deref(), Some("fold" | "try_fold")) && iterator_method {
            for erased in &mut functions {
                erased.located = false;
                if method_name.as_deref() == Some("try_fold") {
                    erased.held = ErasedAs::Function;
                }
            }
        }
        let try_fold = if iterator_method && method_name.as_deref() == Some("try_fold") {
            match (&function.output, &function.code) {
                (Type::Parameter(result), Code::Body { params, .. }) => params
                    .get(1)
                    .map(|initial| (result.clone(), initial.ty.clone())),
                (
                    Type::Unit
                    | Type::Never
                    | Type::Bool
                    | Type::Char
                    | Type::Str
                    | Type::Int(_)
                    | Type::Float(_)
                    | Type::Projection { .. }
                    | Type::Reference { .. }
                    | Type::Tuple(_)
                    | Type::Array { .. }
                    | Type::Slice(_)
                    | Type::Function { .. }
                    | Type::TraitObject(_)
                    | Type::Host(_)
                    | Type::Adt(_, _)
                    | Type::Std(_, _),
                    _,
                )
                | (_, Code::Island(_)) => None,
            }
        } else {
            None
        };
        let previous_try_fold = self.try_fold.replace(try_fold);
        let previous = self.erased.replace(functions);
        // Each bound's witness is named by its index, the parent's bounds first.
        let bounds = parent
            .into_iter()
            .flat_map(|generics| &generics.bounds)
            .chain(&function.generics.bounds)
            .cloned()
            .enumerate()
            .collect();
        let outer = self.bounds.replace(bounds);
        let outer_pinned = self.pinned.replace(
            parent
                .into_iter()
                .flat_map(|generics| &generics.projections)
                .chain(&function.generics.projections)
                .cloned()
                .collect(),
        );
        let dropping = self
            .dropping
            .replace(self.member_dropped(function, member, parent));
        let outer_projected = self
            .projected
            .replace(self.member_projected(function, member, parent));
        let outer_layouts = self
            .layouts
            .replace(self.member_layout_scope(function, member));
        let outer_required = self
            .required
            .replace(self.member_required(function, member));
        let outer_glues = self.held_glues.replace(self.member_glues(function, member));
        let outer_consts = self.consts.replace(self.member_consts(member));
        let main_actor = self.context.main_actor.runs_on_main(function.symbol);
        let outer_main_actor = self.on_main_actor.replace(main_actor);
        let declared = self.declared_function(function, member);
        self.on_main_actor.set(outer_main_actor);
        self.erased.replace(previous);
        self.try_fold.replace(previous_try_fold);
        self.bounds.replace(outer);
        self.pinned.replace(outer_pinned);
        self.dropping.replace(dropping);
        self.projected.replace(outer_projected);
        self.layouts.replace(outer_layouts);
        self.required.replace(outer_required);
        self.held_glues.replace(outer_glues);
        self.consts.replace(outer_consts);
        // A member of a witness runs where the witness conforms, which says so for all of them.
        match member {
            Member::TraitImpl { .. } => declared,
            Member::Module
            | Member::Inherent(_)
            | Member::Platform(_)
            | Member::TraitDefault(_) => {
                declared.map(|declared| self.isolated(function.symbol, declared))
            }
        }
    }

    fn declared_function(
        &self,
        function: &'ir Function,
        member: Member<'ir>,
    ) -> Option<Declaration> {
        let span = self.symbol_span(function.symbol);
        let (params, body) = match &function.code {
            Code::Body { params, body } => (params, body),
            Code::Island(island) => return self.island_binding(function, island, member),
        };
        let Some(rust_name) = self
            .context
            .index
            .item_name(self.context.krate, function.symbol)
        else {
            self.error_unplaced("rydshift: a function the symbol table does not name");
            return None;
        };
        let Some(place) = span.or_else(|| params.first().map(|param| param.span)) else {
            self.error_unplaced("rydshift: a function with no place in the source");
            return None;
        };
        let mut witnesses = self.type_parameters(&function.generics);
        let parent = match member {
            Member::Module => None,
            Member::Inherent(parent) => {
                // The impl's type parameters its type does not hold in their places.
                let mut declared: Vec<Generic> = {
                    let unplaced = self.unplaced.borrow();
                    type_params(parent)
                        .filter(|param| unplaced.contains(&param.id))
                        .map(|param| Generic {
                            name: parameter(&param.id),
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
            witnesses.add_drop_glue(param);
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
            Member::TraitDefault(_) if !layouts.is_empty() || trait_consts => {
                laid_default(&rust_name)
            }
            Member::Module
            | Member::Inherent(_)
            | Member::Platform(_)
            | Member::TraitDefault(_) => rust_name,
        };
        let mut swift_params = Vec::new();
        let mut statements = Vec::new();
        // Each parameter, and what its pattern binds, is owned by the body.
        let mut layers = Vec::new();
        for (position, param) in params.iter().enumerate() {
            let ty = self.swift_type(&param.ty, Some(param.span))?;
            // A parameter is a constant in Swift: one Rust changes is copied into a variable.
            let bound = lowering.bound_param(param)?;
            // A `&mut` the call only passes is the caller's place, `inout`: the body reaches a
            // copy of it through a reference, and the copy goes back to the place as it ends.
            let passed = match member {
                Member::Module
                | Member::Inherent(_)
                | Member::TraitImpl { .. }
                | Member::TraitDefault(_) => member_place(self.context, function, position),
                Member::Platform(_) => None,
            };
            if let Some(pointee) = passed {
                let held_type = self.swift_inout_type(pointee, Some(param.span))?;
                if param.pattern.is_none() && lowering.declare_inout_place(param.local) {
                    statements.extend(bound.statements);
                    layers.push(Layer::parameter(
                        param.local,
                        lowering.local(param.local, param.span)?,
                        param.span,
                    ));
                    layers.push(Layer::bindings(bound.bindings));
                    swift_params.push(Param {
                        escaping: true,
                        label: None,
                        name: bound.name,
                        ty: held_type,
                        inout: true,
                    });
                    continue;
                }
                let place_name = lowering.fresh(&format!("{}_place", bound.name));
                // A `&mut` of a runtime object or of a slice is written as the object or the
                // window itself, which reaches the place.
                let reference = if ty == held_type {
                    SwiftExpression::Name(place_name.clone())
                } else {
                    let held = lowering.fresh(&format!("{}_held", bound.name));
                    let written = lowering.fresh("written");
                    statements.push(Statement::Var {
                        name: held.clone(),
                        ty: Some(held_type.clone()),
                        value: Some(SwiftExpression::Name(place_name.clone())),
                    });
                    statements.push(Statement::Defer(vec![Statement::Assign {
                        target: SwiftExpression::Name(place_name.clone()),
                        value: SwiftExpression::Name(held.clone()),
                    }]));
                    mut_ref(SwiftExpression::Name(held), held_type.clone(), written)
                };
                statements.push(Statement::Let {
                    name: bound.name.clone(),
                    ty: Some(ty),
                    value: Some(reference),
                });
                statements.extend(bound.statements);
                layers.push(Layer::parameter(
                    param.local,
                    lowering.local(param.local, param.span)?,
                    param.span,
                ));
                layers.push(Layer::bindings(bound.bindings));
                swift_params.push(Param {
                    escaping: true,
                    label: None,
                    name: place_name,
                    ty: held_type,
                    inout: true,
                });
                continue;
            }
            statements.extend(bound.statements);
            layers.push(Layer::parameter(
                param.local,
                lowering.local(param.local, param.span)?,
                param.span,
            ));
            layers.push(Layer::bindings(bound.bindings));
            swift_params.push(Param {
                escaping: self.try_fold.borrow().is_none(),
                label: None,
                name: bound.name,
                ty,
                inout: false,
            });
        }
        swift_params.extend(witnesses.params);
        // What each call of the trait's method hands the member that meets it, after the
        // witnesses as the requirement takes it.
        let (required_generics, required) = Self::required_params(&self.required.borrow());
        witnesses.generics.extend(required_generics);
        swift_params.extend(required);
        swift_params.extend(consts);
        swift_params.extend(layouts);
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
            swift_params.push(Param {
                escaping: true,
                label,
                name: CALLER.to_owned(),
                ty: Runtime::Location.ty(Vec::new()),
                inout: false,
            });
        }
        let output = self.swift_type(&function.output, span)?;
        lowering.set_machine_scope(MachineScope {
            generics: witnesses.generics.clone(),
            requirements: witnesses.requirements.clone(),
            inputs: swift_params.clone(),
        });
        // What follows the body's value never runs: it returns, or never ends.
        let _ = lowering.owning_layers(layers, place, &mut statements, |lowering, inner| {
            lowering.lower_into(&body.value, &Dest::Return, inner)
        });
        Some(Declaration::Function(SwiftFunction {
            name,
            is_static: true,
            generics: witnesses.generics,
            params: swift_params,
            throws: Some(panics()),
            output,
            requirements: witnesses.requirements,
            body: Some(statements),
        }))
    }
}
