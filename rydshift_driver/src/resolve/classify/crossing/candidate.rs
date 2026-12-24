//! What an item would be as an island: how each of its values crosses, where its export is
//! written, and the structs, enums and handles it is made of.

use std::collections::BTreeSet;

use rustc_hir::def::DefKind;
use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::print::PrintTraitRefExt;
use rustc_middle::ty::{self, GenericArgs, GenericArgsRef, Ty, TypeVisitableExt, TypingEnv};
use rydshift_ir::island::adapters::Adapter;
use rydshift_ir::island::classification::Candidate;
use rydshift_ir::island::classification::crossing::{
    Access, Crossing, Given, GivenPart, HeldFor, Lend, LentValues,
};
use rydshift_ir::island::classification::refusals::{CannotCross, Unproxied};
use rydshift_ir::island::home::{DirectParam, ReadOrder};
use rydshift_ir::symbol::SymbolId;

use super::super::home::{home, instantiated_function};
use super::kept_lent::Declared;
use super::order::read_order;
use super::proxies::adapters::adapts;
use super::proxies::adapters::objects::registered_key;
use super::proxies::printed;
use super::proxies::slots::Slots;
use super::proxies::values::is_values_module;
use super::scalars::{direct_param, scalar};
use super::{Crosser, Walked, is_generic, normalized};

impl<'tcx> Crosser<'_, 'tcx> {
    /// What `def` is when it is reached through an export, or why it cannot be.
    pub(in crate::resolve::classify) fn candidate(
        &mut self,
        def: LocalDefId,
    ) -> Result<Candidate, CannotCross> {
        self.exportable(def)?;
        if is_generic(self.tcx(), def) {
            return Err(CannotCross::Generic);
        }
        self.crossed(def, None, None)
    }

    /// What `def`, a generic function, is when the program calls it through an export, each of
    /// its type parameters instantiated at a host proxy, or why it cannot be.
    pub(in crate::resolve::classify) fn proxied(
        &mut self,
        symbol: SymbolId,
        def: LocalDefId,
    ) -> Result<Candidate, CannotCross> {
        let outer = self.finding.replace(symbol);
        let proxied = self.proxied_as_found(def, None);
        self.finding = outer;
        proxied
    }

    /// `proxied`, at `at` where that is an instance at the function's constants alone, while
    /// the families its proxies find are kept as found by it.
    pub(super) fn proxied_as_found(
        &mut self,
        def: LocalDefId,
        at: Option<GenericArgsRef<'tcx>>,
    ) -> Result<Candidate, CannotCross> {
        self.exportable(def)?;
        let mut walked = Walked::default();
        let (slots, proxies) = self.proxy_slots(def, at, &mut walked)?;
        let mut candidate = self.crossed(def, at, Some(&slots))?;
        candidate.records.extend(walked.records);
        candidate.handles.extend(walked.handles);
        if candidate.pointer_sized.is_none() {
            candidate.pointer_sized = walked.pointer_sized;
        }
        candidate.home.function =
            self.instantiated_path(def, &candidate.home.function, &slots, at)?;
        candidate.proxies = proxies;
        Ok(candidate)
    }

    /// Why `def` is no function an export could reach, if it is not.
    pub(super) fn exportable(&self, def: LocalDefId) -> Result<(), CannotCross> {
        let tcx = self.tcx();
        match tcx.def_kind(def) {
            DefKind::Fn => {}
            // A method of an impl is a function of its own, and so is one a trait provides,
            // generic over the type that implements it.
            DefKind::AssocFn
                if matches!(tcx.def_kind(tcx.local_parent(def)), DefKind::Impl { .. })
                    || tcx.defaultness(def).has_value() => {}
            DefKind::AssocFn => return Err(CannotCross::RequiredMethod),
            _ => return Err(CannotCross::NotAFunction),
        }
        if adapts(self.resolver, def) {
            return Err(match self.resolver.written_adapter(def) {
                Some(Adapter::Refused(reason)) => reason,
                Some(Adapter::Written(_)) | None => {
                    home(tcx, def, self.shared)?;
                    CannotCross::Adapts
                }
            });
        }
        if tcx.asyncness(def).is_async() {
            return Err(CannotCross::Async);
        }
        Ok(())
    }

    /// The path the export calls `def` by, `function` as its module names it, with each of the
    /// function's own type parameters named by its proxy, but the type of an `impl Trait` in an
    /// argument's place, and those of the impl of a method. Refused where the impl names an item its module cannot.
    fn instantiated_path(
        &self,
        def: LocalDefId,
        function: &str,
        slots: &Slots<'tcx>,
        at: Option<GenericArgsRef<'tcx>>,
    ) -> Result<String, CannotCross> {
        let tcx = self.tcx();
        // The island writes the function of an island value's method at its proxies itself; the
        // island function of a shared trait object is called at its proxy, which nothing it is
        // handed names.
        let of_value = tcx
            .opt_local_parent(def)
            .is_some_and(|parent| is_values_module(tcx, parent))
            && registered_key(tcx.item_name(def.to_def_id()).as_str()).is_none();
        // The type of an `impl Trait` in an argument's place is inferred from the argument, and
        // each constant of an instance at its constants is its value there.
        let mut names: Vec<String> = Vec::new();
        for parameter in &tcx.generics_of(def).own_params {
            match parameter.kind {
                ty::GenericParamDefKind::Type {
                    synthetic: false, ..
                } => {
                    let ty = Ty::new_param(tcx, parameter.index, parameter.name);
                    if slots.place(tcx, ty).is_some() || slots.fixed_parameter(ty).is_some() {
                        names.push(slots.inferred(tcx, ty));
                    }
                }
                ty::GenericParamDefKind::Const { .. } => {
                    let value = usize::try_from(parameter.index)
                        .ok()
                        .and_then(|index| at?.get(index).copied())
                        .ok_or_else(|| CannotCross::Unproxied {
                            parameter: parameter.name.to_string(),
                            why: Box::new(Unproxied::Const),
                        })?;
                    names.push(format!("{{ {} }}", printed(value)));
                }
                ty::GenericParamDefKind::Type {
                    synthetic: true, ..
                }
                | ty::GenericParamDefKind::Lifetime => {}
            }
        }
        let name = tcx.item_ident(def);
        // A method a trait provides is called as the proxy of the type that implements the
        // trait has it.
        if tcx.def_kind(tcx.local_parent(def)) == DefKind::Trait {
            let declaring = ty::TraitRef::identity(tcx, tcx.local_parent(def).to_def_id());
            return Ok(format!(
                "<{} as {}>::{name}{}",
                slots.inferred(tcx, declaring.self_ty()),
                slots.inferred(tcx, declaring.print_only_trait_path()),
                instantiated_at(&names)
            ));
        }
        // A method of an impl generic over types names the impl at its proxies: its own header
        // names parameters only the impl declares.
        let impl_generic = matches!(tcx.def_kind(tcx.local_parent(def)), DefKind::Impl { .. })
            && tcx
                .generics_of(tcx.local_parent(def))
                .own_params
                .iter()
                .any(|parameter| matches!(parameter.kind, ty::GenericParamDefKind::Type { .. }));
        let function = if impl_generic && !of_value {
            instantiated_function(
                tcx,
                def,
                |ty| slots.inferred(tcx, ty),
                |trait_ref| slots.inferred(tcx, trait_ref.print_only_trait_path()),
            )?
        } else {
            function.to_owned()
        };
        Ok(if of_value {
            function
        } else {
            format!("{function}{}", instantiated_at(&names))
        })
    }

    /// What `def` is through an export: the instance of it at `made` where there is one, or
    /// each value of one of `slots` crossing as the entry the program holds it by.
    pub(super) fn crossed(
        &mut self,
        def: LocalDefId,
        made: Option<GenericArgsRef<'tcx>>,
        slots: Option<&Slots<'tcx>>,
    ) -> Result<Candidate, CannotCross> {
        let tcx = self.tcx();
        let env = match made {
            Some(made) if !made.has_param() => TypingEnv::fully_monomorphized(),
            Some(_) | None => TypingEnv::post_analysis(tcx, def),
        };
        // The function's own lifetimes stay its own, whatever it is instantiated at.
        let identity = GenericArgs::identity_for_item(tcx, def);
        let arguments = match made {
            Some(made) => {
                tcx.mk_args_from_iter(made.iter().zip(identity.iter()).map(|(made, own)| {
                    match own.as_region() {
                        Some(_) => own,
                        None => made,
                    }
                }))
            }
            None => identity,
        };
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(def)
                .instantiate(tcx, arguments)
                .skip_normalization(),
        );
        let inputs: Vec<Ty<'tcx>> = signature
            .inputs()
            .iter()
            .map(|input| normalized(tcx, env, *input))
            .collect();
        let output = normalized(tcx, env, signature.output());
        let idents = tcx.fn_arg_idents(def);
        // A parameter that is taken apart, or not named at all, has no name of its own.
        let names: Vec<String> = (0..signature.inputs().len())
            .map(|index| {
                idents.get(index).copied().flatten().map_or_else(
                    || format!("argument{index}"),
                    |ident| ident.name.to_string(),
                )
            })
            .collect();
        let mut walked = Walked::default();
        let mut lends = Vec::new();
        for (input, name) in inputs.iter().zip(&names) {
            if let Some(proxied) = slots.and_then(|slots| proxied_lend(tcx, *input, slots)) {
                lends.push(proxied);
                continue;
            }
            let lend = self
                .lend(as_entries(tcx, *input, slots), &mut walked)
                .map_err(|refused| CannotCross::Parameter {
                    name: name.clone(),
                    ty: refused.within(*input),
                })?;
            lends.push(lend);
        }
        let proxied_output = slots
            .and_then(|slots| slots.place(tcx, output))
            .map(|slot| Given::Part(GivenPart::Proxy { slot }));
        self.lent_to_change = lends
            .iter()
            .any(|lend| matches!(lend, Lend::Lent { changed: true, .. }));
        let given = match proxied_output {
            Some(given) => Ok(given),
            None => self.given(as_entries(tcx, output, slots), &mut walked),
        };
        self.lent_to_change = false;
        let given = given.map_err(|refused| CannotCross::Output {
            ty: refused.within(output),
        })?;
        let declared = Declared {
            names: &names,
            inputs: &inputs,
            output,
        };
        self.keep_lent(def, arguments, &declared, &mut lends)?;
        // A proxy crosses as its entry, which the export reads among the bytes.
        let direct: Option<Vec<DirectParam>> = inputs
            .iter()
            .map(|input| direct_param(*input, self.crossing))
            .collect();
        let direct_output = if output.is_unit() {
            Some(None)
        } else {
            scalar(output).map(Some)
        };
        // A function with any value that crosses as bytes crosses entirely as bytes, its slices
        // too: the export reads its arguments from one buffer.
        let crossing = match (direct, direct_output) {
            (Some(params), Some(output)) if slots.is_none() => Crossing::Direct { params, output },
            _ => Crossing::Bytes {
                params: lends,
                output: given,
            },
        };
        let (order, lent_values) = match &crossing {
            Crossing::Bytes { params, .. } => (
                read_order(tcx, env, &inputs),
                self.lent_values(params, output, env),
            ),
            Crossing::Direct { .. } => (ReadOrder::default(), LentValues::Copied),
        };
        Ok(Candidate {
            names,
            crossing,
            order,
            lent_values,
            lent_layouts: match lent_values {
                LentValues::Placed => self.lent_layouts(def, &inputs, env),
                LentValues::Copied => Vec::new(),
            },
            home: home(tcx, def, self.shared)?,
            pointer_sized: walked.pointer_sized,
            records: walked.records,
            handles: walked.handles,
            proxies: Default::default(),
            aliases: BTreeSet::new(),
        })
    }
}

impl<'tcx> Crosser<'_, 'tcx> {
    /// How an export lent `lends` gives back a shared reference in `output` to a sized value
    /// it was lent, `output` typed in `env`: where the program reads addresses, saying where the
    /// value was read, so the program gives back its own reference (`LentValues`).
    fn lent_values(&self, lends: &[Lend], output: Ty<'tcx>, env: TypingEnv<'tcx>) -> LentValues {
        let tcx = self.tcx();
        let refers = |part: Ty<'tcx>| {
            matches!(part.kind(), ty::Ref(_, pointee, mutability)
                if !mutability.is_mut() && pointee.is_sized(tcx, env))
        };
        if self.resolver.makes_addresses()
            && lends.iter().any(|lend| matches!(lend, Lend::Lent { .. }))
            && self.holds_within(output, &mut Vec::new(), &refers)
        {
            LentValues::Placed
        } else {
            LentValues::Copied
        }
    }
}

/// The type arguments of a path that names a function's own parameters as `names`.
fn instantiated_at(names: &[String]) -> String {
    if names.is_empty() {
        String::new()
    } else {
        format!("::<{}>", names.join(", "))
    }
}

/// `ty`, with each value of a slot it holds written as the entry the program holds it by, which
/// is how one crosses inside another.
fn as_entries<'tcx>(tcx: ty::TyCtxt<'tcx>, ty: Ty<'tcx>, slots: Option<&Slots<'tcx>>) -> Ty<'tcx> {
    match slots {
        Some(slots) if slots.holds(tcx, ty) => slots.as_entries(tcx, ty),
        Some(_) | None => ty,
    }
}

/// How the export hands the function `input` where it is a value of one of `slots`, or a
/// reference to one: a proxy of the entry the program holds it by.
fn proxied_lend<'tcx>(tcx: ty::TyCtxt<'tcx>, input: Ty<'tcx>, slots: &Slots<'tcx>) -> Option<Lend> {
    let (held, access) = match input.kind() {
        ty::Ref(_, held, mutability) if mutability.is_mut() => (*held, Access::Mutable),
        ty::Ref(_, held, _) => (*held, Access::Shared),
        _ => (input, Access::Moved),
    };
    slots.place(tcx, held).map(|slot| Lend::Proxy {
        slot,
        access,
        held: HeldFor::Call,
    })
}
