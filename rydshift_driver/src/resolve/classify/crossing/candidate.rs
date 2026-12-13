//! What an item would be as an island: how each of its values crosses, where its export is
//! written, and the structs, enums and handles it is made of.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::print::PrintTraitRefExt;
use rustc_middle::ty::{self, Ty};
use rydshift_ir::island::classification::Candidate;
use rydshift_ir::island::classification::crossing::{Access, Crossing, Given, GivenPart, Lend};
use rydshift_ir::island::classification::refusals::CannotCross;
use rydshift_ir::island::home::DirectParam;
use rydshift_ir::symbol::SymbolId;

use super::super::home::{home, instantiated_function};
use super::kept_lent::Declared;
use super::proxies::slots::Slots;
use super::proxies::values::is_values_module;
use super::{Crosser, Walked, direct_param, is_generic, normalized, scalar};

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
        self.crossed(def, None)
    }

    /// What `def`, a generic function, is when the program calls it through an export, each of
    /// its type parameters instantiated at a host proxy, or why it cannot be.
    pub(in crate::resolve::classify) fn proxied(
        &mut self,
        symbol: SymbolId,
        def: LocalDefId,
    ) -> Result<Candidate, CannotCross> {
        let outer = self.finding.replace(symbol);
        let proxied = self.proxied_as_found(def);
        self.finding = outer;
        proxied
    }

    /// `proxied`, while the families its proxies find are kept as found by it.
    fn proxied_as_found(&mut self, def: LocalDefId) -> Result<Candidate, CannotCross> {
        self.exportable(def)?;
        let mut walked = Walked::default();
        let (slots, proxies) = self.proxy_slots(def, &mut walked)?;
        let mut candidate = self.crossed(def, Some(&slots))?;
        candidate.records.extend(walked.records);
        candidate.handles.extend(walked.handles);
        if candidate.pointer_sized.is_none() {
            candidate.pointer_sized = walked.pointer_sized;
        }
        candidate.home.function = self.instantiated_path(def, &candidate.home.function, &slots)?;
        candidate.proxies = proxies;
        Ok(candidate)
    }

    /// Why `def` is no function an export could reach, if it is not.
    fn exportable(&self, def: LocalDefId) -> Result<(), CannotCross> {
        let tcx = self.tcx();
        match tcx.def_kind(def) {
            DefKind::Fn => {}
            // A method of an impl is a function of its own. One a trait provides is every
            // implementing type's, and is none of them until it is called.
            DefKind::AssocFn
                if matches!(tcx.def_kind(tcx.local_parent(def)), DefKind::Impl { .. }) => {}
            DefKind::AssocFn => return Err(CannotCross::ProvidedMethod),
            _ => return Err(CannotCross::NotAFunction),
        }
        if tcx.asyncness(def).is_async() {
            return Err(CannotCross::Async);
        }
        Ok(())
    }

    /// The path the export calls `def` by, `function` as its module names it, with the
    /// function's own type parameters named where none is an `impl Trait` in an argument's
    /// place, which rustc then infers, and those of the impl of a method: each is named by its
    /// proxy. Refused where the impl names an item its module cannot.
    fn instantiated_path(
        &self,
        def: LocalDefId,
        function: &str,
        slots: &Slots<'tcx>,
    ) -> Result<String, CannotCross> {
        let own: Vec<&ty::GenericParamDef> = self
            .tcx()
            .generics_of(def)
            .own_params
            .iter()
            .filter(|parameter| !matches!(parameter.kind, ty::GenericParamDefKind::Lifetime))
            .collect();
        let named = own.iter().all(|parameter| {
            matches!(
                parameter.kind,
                ty::GenericParamDefKind::Type {
                    synthetic: false,
                    ..
                }
            )
        });
        // The island writes the function of an island value's method at its proxies itself.
        let of_value = self
            .tcx()
            .opt_local_parent(def)
            .is_some_and(|parent| is_values_module(self.tcx(), parent));
        let tcx = self.tcx();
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
        if own.is_empty() || !named || of_value {
            return Ok(function);
        }
        let names: Vec<String> = own
            .iter()
            .map(|parameter| Ty::new_param(tcx, parameter.index, parameter.name))
            .filter(|ty| slots.place(tcx, *ty).is_some() || slots.fixed_parameter(*ty).is_some())
            .map(|ty| slots.inferred(tcx, ty))
            .collect();
        Ok(format!("{function}::<{}>", names.join(", ")))
    }

    /// What `def` is through an export, each value of one of `slots` crossing as the entry the
    /// program holds it by.
    fn crossed(
        &mut self,
        def: LocalDefId,
        slots: Option<&Slots<'tcx>>,
    ) -> Result<Candidate, CannotCross> {
        let tcx = self.tcx();
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(def).instantiate_identity().skip_normalization(),
        );
        let inputs: Vec<Ty<'tcx>> = signature
            .inputs()
            .iter()
            .map(|input| normalized(tcx, def, *input))
            .collect();
        let output = normalized(tcx, def, signature.output());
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
        let given = match proxied_output {
            Some(given) => Ok(given),
            None => self.given(as_entries(tcx, output, slots), &mut walked),
        }
        .map_err(|refused| CannotCross::Output {
            ty: refused.within(output),
        })?;
        let declared = Declared {
            names: &names,
            inputs: &inputs,
            output,
        };
        self.keep_lent(def, &declared, &mut lends)?;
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
        Ok(Candidate {
            names,
            crossing,
            home: home(tcx, def, self.shared)?,
            pointer_sized: walked.pointer_sized,
            records: walked.records,
            handles: walked.handles,
            proxies: Default::default(),
        })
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
    slots
        .place(tcx, held)
        .map(|slot| Lend::Proxy { slot, access })
}
