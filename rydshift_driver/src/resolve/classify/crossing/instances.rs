//! The instances the crate makes of a generic function no host proxies can stand in for, as a
//! const parameter or a trait's associated constant has none: each is an island function of its
//! own, named at its arguments (`docs/whitepaper/generic-islands.md`).

use std::collections::BTreeSet;

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{CRATE_DEF_ID, LocalDefId};
use rustc_middle::ty::print::PrintTraitRefExt;
use rustc_middle::ty::{
    self, EarlyBinder, GenericArg, GenericArgs, GenericArgsRef, GenericParamDefKind, Ty, TyCtxt,
    TyKind, TypeVisitableExt, TypingEnv, Unnormalized,
};
use rydshift_ir::island::classification::homes::{Alias, Safety};
use rydshift_ir::island::classification::refusals::CannotCross;
use rydshift_ir::island::classification::{Candidate, Instantiated};
use rydshift_ir::island::renamed::Renamed;

use super::super::home::place::place;
use super::Crosser;
use super::proxies::values::visible::Visible;
use super::proxies::{path_named, printed};

impl<'tcx> Crosser<'_, 'tcx> {
    /// Every instance the crate makes of `def`, a generic function, as an island function of its
    /// own, in the order `Resolver::made_instances` gives them.
    pub(in crate::resolve::classify) fn instances(&mut self, def: LocalDefId) -> Vec<Instantiated> {
        let made = self.resolver.made_instances(def.to_def_id());
        made.into_iter()
            .map(|made| Instantiated {
                arguments: made
                    .arguments
                    .iter()
                    .filter(|argument| argument.as_region().is_none())
                    .map(printed)
                    .collect::<Vec<String>>()
                    .join(", "),
                candidate: self.instance(def, made.arguments),
                makers: made
                    .makers
                    .iter()
                    .filter_map(|maker| self.resolver.symbol_of(*maker))
                    .collect(),
                made_elsewhere: made.makers.is_empty()
                    || made.makers.iter().any(|maker| {
                        !maker.is_local() || self.resolver.symbol_of(*maker).is_none()
                    }),
            })
            .collect()
    }

    /// What `def` is through an export at `arguments`, or why that instance cannot be one. Where
    /// the island cannot name a type of the instance, as a closure's or one a function declares,
    /// it is an instance at its constants alone, each type a host proxy.
    fn instance(
        &mut self,
        def: LocalDefId,
        arguments: GenericArgsRef<'tcx>,
    ) -> Result<Candidate, CannotCross> {
        // An instance at a closure's type, or another the island can never name, is not crossed
        // as a value of that type: a closure the island takes crosses as a function does.
        let named = match arguments.types().find_map(never_named) {
            Some(unnamed) => Err(CannotCross::Unnamed {
                name: printed(unnamed),
            }),
            None => self.named_instance(def, arguments),
        };
        match named {
            Err(CannotCross::Unnamed { .. }) if arguments.types().next().is_some() => {
                let identity = GenericArgs::identity_for_item(self.tcx(), def);
                let at = self
                    .tcx()
                    .mk_args_from_iter(identity.iter().zip(arguments.iter()).map(|(own, made)| {
                        match own.as_const() {
                            Some(_) => made,
                            None => own,
                        }
                    }));
                self.proxied_as_found(def, Some(at))
            }
            named => named,
        }
    }

    /// `instance`, its every argument named as the module its export is written into names it.
    fn named_instance(
        &mut self,
        def: LocalDefId,
        arguments: GenericArgsRef<'tcx>,
    ) -> Result<Candidate, CannotCross> {
        self.exportable(def)?;
        let mut candidate = self.crossed(def, Some(arguments), None)?;
        let module = self.tcx().parent_module_from_def_id(def).to_local_def_id();
        let mut naming = Naming {
            crosser: self,
            visible: Visible::from_module(self.tcx(), module),
            aliases: BTreeSet::new(),
        };
        candidate.home.function = naming.function(def, arguments, candidate.home.safety)?;
        candidate.aliases = naming.aliases;
        Ok(candidate)
    }
}

/// What names the arguments of an instance from the module its export is written into.
struct Naming<'crosser, 'r, 'tcx> {
    crosser: &'crosser Crosser<'r, 'tcx>,
    visible: Visible,
    aliases: BTreeSet<Alias>,
}

impl<'tcx> Naming<'_, '_, 'tcx> {
    /// The expression that names `def` at `arguments`.
    fn function(
        &mut self,
        def: LocalDefId,
        arguments: GenericArgsRef<'tcx>,
        safety: Safety,
    ) -> Result<String, CannotCross> {
        let tcx = self.crosser.tcx();
        let name = tcx.item_ident(def);
        let parent = tcx.local_parent(def);
        let holder = match tcx.def_kind(parent) {
            DefKind::Impl { .. } => {
                let implemented = self.named(instantiated(
                    tcx,
                    tcx.type_of(parent)
                        .instantiate_identity()
                        .skip_normalization(),
                    arguments,
                ))?;
                match tcx.impl_opt_trait_ref(parent) {
                    Some(of_trait) => {
                        let of_trait = instantiated(
                            tcx,
                            of_trait.instantiate_identity().skip_normalization(),
                            arguments,
                        );
                        format!("<{implemented} as {}>", self.named_trait(of_trait)?)
                    }
                    None => format!("<{implemented}>"),
                }
            }
            DefKind::Trait => {
                let declared = instantiated(
                    tcx,
                    ty::TraitRef::identity(tcx, parent.to_def_id()),
                    arguments,
                );
                format!(
                    "<{} as {}>",
                    self.named(declared.self_ty())?,
                    self.named_trait(declared)?
                )
            }
            _ => "super".to_owned(),
        };
        let own = &tcx.generics_of(def).own_params;
        let mut written = Vec::new();
        let mut inferred = BTreeSet::new();
        for parameter in own {
            let argument = usize::try_from(parameter.index)
                .ok()
                .and_then(|index| arguments.get(index).copied());
            let Some(argument) = argument else {
                continue;
            };
            match parameter.kind {
                GenericParamDefKind::Lifetime => {}
                // The place of an `impl Trait` is nothing a path can name an argument for.
                GenericParamDefKind::Type {
                    synthetic: true, ..
                } => {
                    inferred.insert(parameter.index);
                }
                GenericParamDefKind::Type { .. } | GenericParamDefKind::Const { .. } => {
                    written.push(self.argument(argument)?);
                }
            }
        }
        let path = if written.is_empty() {
            format!("{holder}::{name}")
        } else {
            format!("{holder}::{name}::<{}>", written.join(", "))
        };
        if inferred.is_empty() {
            return Ok(path);
        }
        // Each is named by the type of the parameter it is the type of.
        let signature = tcx.fn_sig(def).instantiate_identity().skip_normalization();
        let inputs = signature
            .skip_binder()
            .inputs()
            .iter()
            .map(|input| {
                let names = input.walk().any(|part| {
                    matches!(part.as_type().map(|ty| ty.kind()),
                        Some(TyKind::Param(parameter)) if inferred.contains(&parameter.index))
                });
                if names {
                    self.named(instantiated(tcx, *input, arguments))
                } else {
                    Ok("_".to_owned())
                }
            })
            .collect::<Result<Vec<String>, CannotCross>>()?;
        let safety = match safety {
            Safety::Safe => "",
            Safety::Unsafe => "unsafe ",
        };
        // A coercion, as a cast infers nothing of the types it is to from the function.
        Ok(format!(
            "({{ let instance: {safety}fn({}) -> _ = {path}; instance }})",
            inputs.join(", ")
        ))
    }

    /// A generic argument as a path takes it.
    fn argument(&mut self, argument: GenericArg<'tcx>) -> Result<String, CannotCross> {
        match argument.as_type() {
            Some(ty) => self.named(ty),
            None => Ok(format!(
                "{{ {} }}",
                self.written(printed(argument), argument)?
            )),
        }
    }

    fn named(&mut self, ty: Ty<'tcx>) -> Result<String, CannotCross> {
        self.written(printed(ty), ty.into())
    }

    fn named_trait(&mut self, of_trait: ty::TraitRef<'tcx>) -> Result<String, CannotCross> {
        let tcx = self.crosser.tcx();
        if !self.visible.nameable(tcx, of_trait.def_id) {
            return Err(CannotCross::Unnamed {
                name: printed(of_trait.print_only_trait_path()),
            });
        }
        let mut text = printed(of_trait.print_only_trait_path());
        for argument in of_trait.args.iter().skip(1) {
            text = self.written(text, argument)?;
        }
        Ok(text)
    }

    /// `text`, which rustc printed of `argument`, as the module can name it: each item by a path
    /// the module reaches it by, or by the name the crate's root gives one it does not reach.
    fn written(&mut self, text: String, argument: GenericArg<'tcx>) -> Result<String, CannotCross> {
        let tcx = self.crosser.tcx();
        let mut renamed = Vec::new();
        for part in argument.walk().filter_map(|part| part.as_type()) {
            let unnamed = || CannotCross::Unnamed {
                name: printed(part),
            };
            let item = match part.kind() {
                TyKind::Adt(adt, _) => adt.did(),
                TyKind::Foreign(def) => *def,
                TyKind::Dynamic(predicates, ..) => match predicates.principal_def_id() {
                    Some(principal) if !self.visible.nameable(tcx, principal) => {
                        return Err(unnamed());
                    }
                    Some(_) | None => continue,
                },
                TyKind::Closure(..)
                | TyKind::CoroutineClosure(..)
                | TyKind::Coroutine(..)
                | TyKind::CoroutineWitness(..)
                | TyKind::FnDef(..)
                | TyKind::Alias(..)
                | TyKind::Param(_)
                | TyKind::Bound(..)
                | TyKind::Placeholder(_)
                | TyKind::Infer(_)
                | TyKind::Error(_) => return Err(unnamed()),
                TyKind::Bool
                | TyKind::Char
                | TyKind::Int(_)
                | TyKind::Uint(_)
                | TyKind::Float(_)
                | TyKind::Str
                | TyKind::Array(..)
                | TyKind::Pat(..)
                | TyKind::Slice(_)
                | TyKind::RawPtr(..)
                | TyKind::Ref(..)
                | TyKind::FnPtr(..)
                | TyKind::UnsafeBinder(_)
                | TyKind::Never
                | TyKind::Tuple(_) => continue,
            };
            if self.visible.nameable(tcx, item) {
                continue;
            }
            let alias = item
                .as_local()
                .and_then(|local| self.alias(local).transpose())
                .ok_or_else(unnamed)??;
            renamed.push((path_named(tcx, item), format!("crate::{}", alias.name)));
            self.aliases.insert(alias);
        }
        let text = self.visible.renamed(&text);
        Ok(Renamed::new(renamed).applied(&text))
    }

    /// The name the crate's root gives `item`, a type of the crate private to a module, or `None`
    /// for one declared in a function, which no other module names.
    fn alias(&self, item: LocalDefId) -> Result<Option<Alias>, CannotCross> {
        let tcx = self.crosser.tcx();
        let shared = self.crosser.shared;
        let declaring = tcx.local_parent(item);
        let Some(symbol) = self.crosser.resolver.symbol_of(item.to_def_id()) else {
            return Ok(None);
        };
        if tcx.def_kind(declaring) != DefKind::Mod {
            return Ok(None);
        }
        let mut parameters = Vec::new();
        let mut arguments = Vec::new();
        for parameter in &tcx.generics_of(item).own_params {
            let name = parameter.name.to_string();
            parameters.push(match parameter.kind {
                GenericParamDefKind::Lifetime | GenericParamDefKind::Type { .. } => name.clone(),
                GenericParamDefKind::Const { .. } => format!(
                    "const {name}: {}",
                    printed(
                        tcx.type_of(parameter.def_id)
                            .instantiate_identity()
                            .skip_normalization()
                    )
                ),
            });
            arguments.push(name);
        }
        let generic = |names: Vec<String>| {
            if names.is_empty() {
                String::new()
            } else {
                format!("<{}>", names.join(", "))
            }
        };
        let mut through = Vec::new();
        let mut inner = declaring;
        while inner != CRATE_DEF_ID {
            let outer = tcx.local_parent(inner);
            through.push((
                place(tcx, outer, shared)?,
                tcx.item_ident(inner).to_string(),
            ));
            inner = outer;
        }
        Ok(Some(Alias {
            name: format!("__RydshiftNamed{}", symbol.index),
            item: tcx.item_ident(item).to_string(),
            parameters: generic(parameters),
            arguments: generic(arguments),
            declared: place(tcx, declaring, shared)?,
            through,
        }))
    }
}

/// `value`, of an item's own parameters, at `arguments`, with every associated type it names the
/// one those give.
fn instantiated<'tcx, Value>(
    tcx: TyCtxt<'tcx>,
    value: Value,
    arguments: GenericArgsRef<'tcx>,
) -> Value
where
    Value: ty::TypeFoldable<TyCtxt<'tcx>> + Copy,
{
    let made = EarlyBinder::bind(tcx, value)
        .instantiate(tcx, arguments)
        .skip_normalization();
    if made.has_escaping_bound_vars() {
        return made;
    }
    // An instance rustc made normalizes; what did not is refused where it is named.
    tcx.try_normalize_erasing_regions(
        TypingEnv::fully_monomorphized(),
        Unnormalized::new_wip(made),
    )
    .unwrap_or(made)
}

/// The first type in `ty` that no module could name, whatever it reaches: a closure's, a
/// coroutine's or a function item's.
fn never_named(ty: Ty<'_>) -> Option<Ty<'_>> {
    ty.walk().filter_map(|part| part.as_type()).find(|part| {
        matches!(
            part.kind(),
            TyKind::Closure(..)
                | TyKind::CoroutineClosure(..)
                | TyKind::Coroutine(..)
                | TyKind::CoroutineWitness(..)
                | TyKind::FnDef(..)
        )
    })
}
