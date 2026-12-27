//! The items of a module as Swift declarations.

pub(crate) mod adts;
pub(crate) mod constants;
pub(crate) mod consts;
mod defaults;
pub(crate) mod folds;
mod impls;
mod inherent;
pub(crate) mod inout;
mod isolated;
pub(crate) mod names;
pub(crate) mod objects;
pub(crate) mod projected;
pub(crate) mod recast;
pub(crate) mod recasters;
mod recursive;
mod scope;
pub(crate) mod shims;
pub(crate) mod signature;
mod standard;
pub(crate) mod traits;

use crate::body::addressed_references::signatures::{Slot, calls_through};
pub(crate) use adts::{DISCRIMINANT, VARIANT, accessor, field_name};
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::Generics;
use rydshift_ir::island::home::Reached;
use rydshift_ir::item::{Code, Function, Trait};
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::Type;

use self::inout::{member_place, passed_directly};
use self::signature::Signature;
use crate::SwiftCodegen;
use crate::body::Dest;
use crate::body::owned::Layer;
use crate::body::references::mut_ref;
use crate::body::scope::MachineScope;
use crate::generics::callables::{ErasedOf, erased};
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{
    Declaration, Expression as SwiftExpression, Function as SwiftFunction, Param, Statement,
    Type as SwiftType,
};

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
    /// The namespace of an impl of a type of the platform's or of a trait object, which no type of
    /// the crate's holds the impl's parameters of: it declares them, and is handed the impl's
    /// witnesses and its own.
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
    /// The declarations of `item`: none where it could not be generated, which is reported.
    pub(crate) fn item(&self, item: &'ir rydshift_ir::item::Item) -> Vec<Placed> {
        let placed = match item {
            rydshift_ir::item::Item::Function(function) => self
                .function(function, Member::Module)
                .map(|function| vec![Placed::Member(function)]),
            rydshift_ir::item::Item::Adt(adt) => self.adt(adt).map(|adt| vec![Placed::Member(adt)]),
            rydshift_ir::item::Item::Impl(implementation) => self
                .implementation(implementation)
                .map(|placed| self.isolated_impl(implementation, placed)),
            // Rust expands an alias wherever it is named, so every type the crate writes is the
            // one it stands for, and Swift names none.
            rydshift_ir::item::Item::TypeAlias(_) => Some(Vec::new()),
            rydshift_ir::item::Item::Constant(constant)
                if self
                    .context
                    .krate
                    .symbols
                    .get(constant.symbol)
                    .is_some_and(|symbol| symbol.name == "_") =>
            {
                Some(Vec::new())
            }
            rydshift_ir::item::Item::Constant(constant) => {
                self.constant(constant).map(|declared| {
                    std::iter::once(declared)
                        .chain(self.static_place(constant))
                        .map(Placed::Member)
                        .collect()
                })
            }
            rydshift_ir::item::Item::Trait(trait_item) => self.trait_protocol(trait_item),
        };
        placed.unwrap_or_default()
    }

    /// A function, a static member of its module's namespace, of its type, or of its impl's:
    /// what its type parameters bound by a trait a closure meets are is known while it is.
    pub(crate) fn function(
        &self,
        function: &'ir Function,
        member: Member<'ir>,
    ) -> Option<Declaration> {
        let declared = self.member_scoped(function, member, || {
            self.declared_function(function, member)
        });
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

    /// The Swift type `function`, a member of `member`, gives, as its declaration gives it: what a
    /// crate that holds a linked function as its declaration reads in place of the declaration.
    pub(crate) fn member_output(
        &self,
        function: &'ir Function,
        member: Member<'ir>,
    ) -> Option<SwiftType> {
        self.member_scoped(function, member, || {
            self.swift_type(&function.output, self.symbol_span(function.symbol))
        })
    }

    /// What `scoped` makes while what `function`, a member of `member`, is declared in is known:
    /// what of its generics is erased, its bounds, and what it is handed and drops.
    pub(crate) fn member_scoped<Made>(
        &self,
        function: &'ir Function,
        member: Member<'ir>,
        scoped: impl FnOnce() -> Made,
    ) -> Made {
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
        let name = self.symbol_name(function.symbol);
        let try_fold = folds::fitted_fold(&member, name.as_deref(), function, &mut functions);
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
        let made = scoped();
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
        made
    }

    fn declared_function(
        &self,
        function: &'ir Function,
        member: Member<'ir>,
    ) -> Option<Declaration> {
        let span = self.symbol_span(function.symbol);
        let (params, body) = match &function.code {
            Code::Body { body, .. } if let Some(object) = self.holds_object(function) => {
                return self.object_holds_binding(function, member, object, body);
            }
            Code::Body { params, body } => (params, body),
            Code::Island(island) => {
                // A slice of values the island keeps crosses as where they are, which the
                // binding names; translated code holds a slice of handles.
                let outer = self.island_signature.replace(true);
                let outer_places = self
                    .island_places
                    .replace(self.places_island_references(function));
                let binding = match &island.reached {
                    Reached::Whole(export) => self.island_binding(function, island, export, member),
                    Reached::Proxies { body, proxied, .. }
                        if self.makes_object_holder(function) =>
                    {
                        self.object_holder_binding(function, member, island, (body, proxied))
                    }
                    Reached::Proxies {
                        export,
                        body,
                        proxied,
                    } => self.proxied_binding(function, member, island, (export, body, proxied)),
                    Reached::Instances(instances) => {
                        self.instances_binding(function, member, island, instances)
                    }
                };
                self.island_signature.set(outer);
                self.island_places.set(outer_places);
                return self.tracked_binding(function, member, binding?);
            }
            Code::Declared { .. } => {
                self.error_unplaced(
                    "rydshift: a function of a linked crate declared without its body; this is a bug in rydshift",
                );
                return None;
            }
        };
        // What the signature drops of a value held as `Any` is dropped by a witness its proof
        // gives, before the body is lowered.
        self.register_erased_proofs(body);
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
        let param_types: Vec<Type> = params.iter().map(|param| param.ty.clone()).collect();
        self.refuse_unkept_parameters(function, &param_types, place);
        // A fold an impl writes its own of takes its folder as the runtime's requirement does,
        // for the call alone, which Rust's types say it cannot outlive.
        let folding = match member {
            Member::TraitImpl { trait_id, .. } => folds::overridden(trait_id, &rust_name).is_some(),
            Member::Module
            | Member::Inherent(_)
            | Member::Platform(_)
            | Member::TraitDefault(_) => false,
        };
        let (mut signature, mut lowering) =
            self.member_signature(function, member, rust_name, place, body)?;
        let mut swift_params = Vec::new();
        let mut statements = lowering.place_storage();
        // Each parameter, and what its pattern binds, is owned by the body.
        let mut layers = Vec::new();
        lowering.entered = params;
        if matches!(member, Member::TraitImpl { trait_id, .. } if calls_through(trait_id)) {
            lowering.call_with(params.get(1));
        }
        for (position, param) in params.iter().enumerate() {
            // An addressed reference is taken as its `MutRef`, or as the value where code that
            // holds it as one calls the function.
            let slot = Slot::Parameter(position);
            let generic_slice = self.takes_generic_slice(function, slot, &param.ty);
            let fed_values = match member {
                Member::TraitImpl { trait_id, .. } => {
                    self.called_with_values(trait_id, function, &param.ty)
                }
                Member::Module
                | Member::Inherent(_)
                | Member::Platform(_)
                | Member::TraitDefault(_) => None,
            };
            let ty = match &param.ty {
                _ if let Some([_, declared]) = &fed_values => {
                    self.erased_type(declared, Some(param.span))?
                }
                Type::Reference { pointee, .. } if generic_slice => {
                    lowering.hold_addressed(param.local);
                    Runtime::MutRef.ty(vec![self.swift_type(pointee, Some(param.span))?])
                }
                ty if self.held_reference(ty) => {
                    if self.signature_ref(function, slot, ty) {
                        lowering.hold_addressed(param.local);
                    } else {
                        lowering.value_local(param.local);
                    }
                    self.slot_type(function, slot, ty, param.span)?
                }
                Type::Reference { pointee, .. }
                    if self.addressed_parameter(function, &param.ty) =>
                {
                    lowering.hold_addressed(param.local);
                    self.addressed_type(pointee, param.span)?
                }
                _ => self.swift_type(&param.ty, Some(param.span))?,
            };
            // A parameter is a constant in Swift: one Rust changes is copied into a variable.
            let bound = lowering.bound_param(param)?;
            if generic_slice {
                statements.push(lowering.viewed_param(param.local, &bound.name)?);
            }
            if let Some(callables) = &fed_values {
                let named = (param.local, bound.name.as_str());
                statements.push(lowering.called_as_own(named, callables, param.span)?);
            }
            // A `&mut` the call only passes is the caller's place, `inout`: the body reaches a
            // copy of it through a reference, and the copy goes back to the place as it ends.
            let passed = match member {
                Member::Module
                | Member::Inherent(_)
                | Member::TraitImpl { .. }
                | Member::TraitDefault(_) => member_place(self.context, function, position),
                Member::Platform(_) => None,
            };
            // An impl's method takes the place its requirement takes, a type of the trait's, as
            // that type is at the impl.
            let at_impl =
                match (member, passed) {
                    (Member::TraitImpl { implementation, .. }, Some(pointee)) => {
                        self.context.index.implementation(implementation).and_then(
                            |implementation| self.place_at_impl(implementation, function, pointee),
                        )
                    }
                    (
                        Member::Module
                        | Member::Inherent(_)
                        | Member::Platform(_)
                        | Member::TraitDefault(_)
                        | Member::TraitImpl { .. },
                        _,
                    ) => None,
                };
            let place_type = |pointee: &Type| {
                self.swift_inout_type(at_impl.as_ref().unwrap_or(pointee), Some(param.span))
            };
            let (name, ty, inout) = match passed {
                // A body that uses it only as its place names the parameter itself.
                Some(pointee)
                    if param.pattern.is_none() && lowering.declare_inout_place(param.local) =>
                {
                    (bound.name, place_type(pointee)?, true)
                }
                // The object or view is the reference itself, which the body changes in place.
                Some(pointee) if passed_directly(pointee) => {
                    let place_name = lowering.fresh(&format!("{}_place", bound.name));
                    statements.push(Statement::Let {
                        name: bound.name,
                        ty: Some(ty),
                        value: Some(SwiftExpression::Name(place_name.clone())),
                    });
                    (place_name, place_type(pointee)?, true)
                }
                Some(pointee) => {
                    // The copy lies nowhere that stays: a trait's method the crate reads the
                    // addresses of such references in has no place to give one.
                    if self.addressed_pointee(pointee) {
                        lowering.unplaced(pointee, param.span);
                    }
                    let held_type = place_type(pointee)?;
                    let place_name = lowering.fresh(&format!("{}_place", bound.name));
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
                    statements.push(Statement::Let {
                        name: bound.name,
                        ty: Some(ty),
                        value: Some(mut_ref(
                            SwiftExpression::Name(held),
                            held_type.clone(),
                            written,
                        )),
                    });
                    (place_name, held_type, true)
                }
                None => (bound.name, ty, false),
            };
            statements.extend(bound.statements);
            layers.push(Layer::parameter(
                param.local,
                lowering.local(param.local, param.span)?,
                param.span,
            ));
            layers.push(Layer::bindings(bound.bindings));
            swift_params.push(Param {
                escaping: !folding,
                label: None,
                name,
                ty,
                inout,
            });
        }
        self.trailing_params(function, member, &mut signature, &mut swift_params);
        let Signature {
            name, witnesses, ..
        } = signature;
        let output = match &function.output {
            ty if self.held_reference(ty) => {
                lowering.returns_addressed = self.signature_ref(function, Slot::Output, ty);
                self.slot_type(function, Slot::Output, ty, place)?
            }
            Type::Reference { pointee, .. }
                if self.addressed_parameter(function, &function.output) =>
            {
                lowering.returns_addressed = true;
                self.addressed_type(pointee, place)?
            }
            _ => self.swift_type(&function.output, span)?,
        };
        lowering.set_machine_scope(MachineScope {
            generics: witnesses.generics.clone(),
            requirements: witnesses.requirements.clone(),
            inputs: swift_params.clone(),
            conforming: match member {
                Member::TraitDefault(trait_item) => Some(self.default_scope(trait_item)?),
                Member::Module
                | Member::Inherent(_)
                | Member::Platform(_)
                | Member::TraitImpl { .. } => None,
            },
        });
        // What follows the body's value never runs: it returns, or never ends.
        let _ = lowering.owning_layers(layers, place, &mut statements, |lowering, inner| {
            lowering.lower_into(&body.value, &Dest::Return, inner)
        });
        lowering.record_parameters(function.symbol, params);
        let statements = if folding {
            folds::unescaped(&swift_params, statements, &output)
        } else {
            statements
        };
        Some(Declaration::Function(SwiftFunction {
            name,
            is_static: true,
            generics: witnesses.generics,
            params: swift_params,
            throws: (!self.context.nothrow.contains(&function.symbol)).then(panics),
            output,
            requirements: witnesses.requirements,
            body: Some(statements),
        }))
    }
}
