//! The island function an adapter calls: what it is declared as, the body it has where the island
//! runs it, which calls the function adapted as the crate has it, and what the program calls it
//! with in that function's place.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::print::PrintTraitRefExt;
use rustc_middle::ty::{self, TyCtxt};
use rydshift_ir::island::adapters::{self, SourceEdit};
use rydshift_ir::island::classification::homes::Place;
use rydshift_ir::island::classification::refusals::CannotCross;
use rydshift_ir::island::manifest::{Injection, Position};
use rydshift_ir::island::shim::values::{ORIGINAL, ORIGINAL_ASYNC};
use rydshift_ir::symbol::SymbolId;

use super::super::values::Family;
use super::super::values::visible::Visible;
use super::super::{clauses_written, printed};
use super::convert::{CORE, Converting, Crossed, Unwritten};
use super::edits::{Parameter, body_edits, parameters};
use super::signature::Declared;
use super::{Helper, half_name, number, polls};
use crate::resolve::Resolver;

/// A function's adapter, but for where in the function it is written.
pub(super) struct Halves<'tcx> {
    place: Place,
    /// The island function, as the program is analysed with it and as the island has it.
    program: String,
    island: String,
    /// What the function's body is where the program runs it.
    pub(super) body: String,
    found: Found<'tcx>,
}

/// What an adapter stands on in the module of island values.
#[derive(Default)]
struct Found<'tcx> {
    helpers: Vec<(String, Helper)>,
    families: Vec<Family<'tcx>>,
}

impl<'tcx> Found<'tcx> {
    /// Has the crate analysed with it, or says why the module cannot have it.
    fn keep(self, resolver: &Resolver<'tcx>) -> Result<(), CannotCross> {
        let mut values = resolver.island_values.borrow_mut();
        for family in self.families {
            let name = family.root().to_owned();
            let parameter = family.parameter.clone();
            values
                .found(resolver, family, None::<SymbolId>)
                .map_err(|why| CannotCross::Unproxied {
                    parameter: parameter.clone(),
                    why: Box::new(
                        rydshift_ir::island::classification::refusals::Unproxied::Method {
                            trait_name: parameter,
                            name: name.clone(),
                            why: Box::new(why),
                        },
                    ),
                })?;
            values.adapting.families.insert(name);
        }
        values.adapting.helpers.extend(self.helpers);
        values
            .adapting
            .helpers
            .insert(ORIGINAL.to_owned(), original());
        Ok(())
    }
}

/// What takes the body an adapted function has in the crate, which the program never runs and the
/// island has where the function is.
fn original() -> Helper {
    Helper {
        program: format!(
            "pub fn {ORIGINAL}<OUTPUT>(body: impl {CORE}::ops::FnOnce() -> OUTPUT) {{ let _ = (body,); {CORE}::unreachable!() }} pub fn {ORIGINAL_ASYNC}<BODY: {CORE}::future::Future>(body: BODY) {{ let _ = (body,); {CORE}::unreachable!() }}\n"
        ),
        ..Helper::default()
    }
}

/// The island function of `def`, as `pub` as the function is.
fn visibility(tcx: TyCtxt<'_>, def: LocalDefId) -> &'static str {
    if tcx.effective_visibilities(()).is_reachable(def) {
        "pub"
    } else {
        "pub(crate)"
    }
}

/// The path of the module `def` is declared in, from the crate's root.
fn module_path(tcx: TyCtxt<'_>, module: LocalDefId) -> String {
    if module.to_def_id().is_crate_root() {
        "crate".to_owned()
    } else {
        super::super::path_named(tcx, module.to_def_id())
    }
}

/// How the island names the function adapted, from its own module.
fn called<'tcx>(
    tcx: TyCtxt<'tcx>,
    def: LocalDefId,
    declared: &Declared<'tcx>,
    futures: &[String],
) -> String {
    let name = tcx.item_ident(def);
    let parent = tcx.local_parent(def);
    let path = match tcx.def_kind(parent) {
        DefKind::Impl { of_trait } => {
            let implemented = tcx
                .type_of(parent)
                .instantiate(tcx, declared.arguments)
                .skip_normalization();
            if of_trait {
                let trait_ref = tcx
                    .impl_trait_ref(parent)
                    .instantiate(tcx, declared.arguments)
                    .skip_normalization();
                format!(
                    "<{} as {}>::{name}",
                    printed(implemented),
                    printed(trait_ref.print_only_trait_path())
                )
            } else {
                format!("<{}>::{name}", printed(implemented))
            }
        }
        DefKind::Trait => {
            let count = tcx.generics_of(parent).count();
            let arguments = tcx.mk_args(declared.arguments.get(..count).unwrap_or_default());
            let trait_ref = ty::TraitRef::new_from_args(tcx, parent.to_def_id(), arguments);
            format!(
                "<{} as {}>::{name}",
                printed(trait_ref.self_ty()),
                printed(trait_ref.print_only_trait_path())
            )
        }
        _ => format!("self::{name}"),
    };
    format!("{path}{}", declared.turbofish(futures))
}

impl<'tcx> Halves<'tcx> {
    /// The adapter of `def`, whose island function is written where `place` says the function's
    /// module is. What it stands on is kept where the crate has to be analysed with it first.
    pub(super) fn of(
        resolver: &Resolver<'tcx>,
        def: LocalDefId,
        place: &dyn Fn(LocalDefId) -> Result<Place, CannotCross>,
    ) -> Result<Halves<'tcx>, Unwritten> {
        let tcx = resolver.tcx;
        if tcx.is_const_fn(def.to_def_id()) {
            return Err(CannotCross::AdaptedConst.into());
        }
        let module = tcx.parent_module_from_def_id(def).to_local_def_id();
        let place = place(module)?;
        let named = parameters(tcx, def)?;
        let mut converting = Converting::new(resolver, def, Declared::of(tcx, def));
        let converted = Self::converted(&mut converting, &named);
        let later = converting.later;
        let found = Found {
            helpers: std::mem::take(&mut converting.helpers),
            families: std::mem::take(&mut converting.families),
        };
        let (taken, given) = match converted {
            Ok(converted) if !later => converted,
            Ok(_) | Err(Unwritten::Later) => {
                let mut found = found;
                if converting.polling.is_none() {
                    found.helpers.push(polls::helper());
                }
                found.keep(resolver)?;
                return Err(Unwritten::Later);
            }
            Err(refused) => return Err(refused),
        };
        let visible = Visible::from_module(tcx, module);
        let (program, island, called_by) =
            Self::written(tcx, def, &mut converting, &taken, &given)?;
        let call = format!("{}::{called_by}", module_path(tcx, module));
        let is_async = tcx.asyncness(def).is_async();
        let value = if converting.declared.is_unsafe {
            format!("unsafe {{ {call} }}")
        } else {
            call
        };
        let body = format!(
            "{{ let value = {value}; {}{} }}",
            given.taken,
            if is_async { ".await" } else { "" }
        );
        Ok(Halves {
            place,
            program: visible.renamed(&program),
            island: visible.renamed(&island),
            body: visible.renamed(&body),
            found,
        })
    }

    /// Each value the function takes, and the one it gives, as the two sides hand it over.
    fn converted(
        converting: &mut Converting<'_, 'tcx>,
        named: &[Parameter],
    ) -> Result<(Vec<Crossed<'tcx>>, Crossed<'tcx>), Unwritten> {
        let inputs = converting.declared.inputs.clone();
        let mut taken = Vec::new();
        for (index, input) in inputs.into_iter().enumerate() {
            let crossed = converting.take(input, &format!("argument{index}"))?;
            let name = named
                .get(index)
                .map_or_else(|| format!("argument{index}"), |one| one.name.clone());
            // The program's half is written of the parameter's own name, once.
            let crossed = Crossed {
                made: if crossed.made == format!("argument{index}") {
                    name
                } else {
                    format!("{{ let argument{index} = {name}; {} }}", crossed.made)
                },
                ..crossed
            };
            taken.push(crossed);
        }
        let output = converting.declared.output;
        let given = converting.give(output, "value")?;
        Ok((taken, given))
    }

    /// The island function as the program is analysed with it, as the island has it, and the call
    /// of it that stands for the function's body.
    fn written(
        tcx: TyCtxt<'tcx>,
        def: LocalDefId,
        converting: &mut Converting<'_, 'tcx>,
        taken: &[Crossed<'tcx>],
        given: &Crossed<'tcx>,
    ) -> Result<(String, String, String), Unwritten> {
        let clauses = converting.declared.clauses.clone();
        let clauses: Vec<ty::Clause<'tcx>> = match &mut converting.polling {
            Some(polling) => clauses
                .into_iter()
                .map(|clause| polling.clause(clause))
                .collect(),
            None => clauses,
        };
        let bounds = clauses_written(tcx, &clauses).map_err(|what| {
            Unwritten::Refused(CannotCross::Unproxied {
                parameter: what.clone(),
                why: Box::new(
                    rydshift_ir::island::classification::refusals::Unproxied::OtherBound {
                        bound: what,
                    },
                ),
            })
        })?;
        let declared = &converting.declared;
        let name = half_name(number(tcx, def));
        let futures: Vec<String> = converting
            .polling
            .iter()
            .flat_map(|polling| polling.futures.iter().map(printed))
            .collect();
        let generics = |bound: &dyn Fn(&super::convert::Added) -> String| -> String {
            let written: Vec<String> = declared
                .lifetimes
                .iter()
                .cloned()
                .chain(declared.types.iter().map(|parameter| {
                    if parameter.sized {
                        parameter.name.clone()
                    } else {
                        format!("{}: ?{CORE}::marker::Sized", parameter.name)
                    }
                }))
                .chain(
                    converting
                        .added
                        .iter()
                        .map(|added| format!("{}: {}", added.name, bound(added))),
                )
                .chain(
                    declared
                        .constants
                        .iter()
                        .map(|(name, ty, _)| format!("const {name}: {ty}")),
                )
                .collect();
            if written.is_empty() {
                String::new()
            } else {
                format!("<{}>", written.join(", "))
            }
        };
        let parameters: Vec<String> = taken
            .iter()
            .enumerate()
            .map(|(index, crossed)| format!("argument{index}: {}", printed(crossed.ty)))
            .collect();
        let bounds = if bounds.is_empty() {
            String::new()
        } else {
            format!(" where {}", bounds.join(", "))
        };
        let header = |generics: String| {
            format!(
                "#[doc(hidden)] {} {}fn {name}{generics}({}) -> {}{bounds}",
                visibility(tcx, def),
                if declared.is_unsafe { "unsafe " } else { "" },
                parameters.join(", "),
                printed(given.ty)
            )
        };
        let unused: String = (0..taken.len())
            .map(|index| format!("argument{index}, "))
            .collect();
        let program = format!(
            "{} {{ let _ = ({unused}); {CORE}::unreachable!() }}\n",
            header(generics(&|added| added.program.clone()))
        );
        let arguments: Vec<String> = taken.iter().map(|crossed| crossed.taken.clone()).collect();
        let call = format!(
            "{}({})",
            called(tcx, def, declared, &futures),
            arguments.join(", ")
        );
        let call = if declared.is_unsafe {
            format!("unsafe {{ {call} }}")
        } else {
            call
        };
        let island = format!(
            "{} {{ let value = {call}; {} }}\n",
            header(generics(&|added| added.island.clone())),
            given.made
        );
        // The function's own names for its parameters, and what each other one is inferred as.
        let named: Vec<String> = declared
            .types
            .iter()
            .map(|parameter| match &parameter.inside {
                Some(inside) if !futures.contains(&parameter.name) => inside.clone(),
                Some(_) | None => "_".to_owned(),
            })
            .chain(converting.added.iter().map(|_| "_".to_owned()))
            .chain(
                declared
                    .constants
                    .iter()
                    .map(|(name, _, _)| format!("{{ {name} }}")),
            )
            .collect();
        let named = if named.is_empty() {
            String::new()
        } else {
            format!("::<{}>", named.join(", "))
        };
        let handed: Vec<String> = taken.iter().map(|crossed| crossed.made.clone()).collect();
        Ok((
            program,
            island,
            format!("{name}{named}({})", handed.join(", ")),
        ))
    }

    /// The edits of the crate's source the adapter is, beside its function and in its body.
    pub(super) fn edits(
        &self,
        resolver: &Resolver<'tcx>,
        def: LocalDefId,
    ) -> Result<Vec<SourceEdit>, CannotCross> {
        let mut edits = body_edits(resolver, def, &self.body)?;
        edits.push(SourceEdit {
            file: self.place.file.clone(),
            place: match &self.place.position {
                Position::Brace(at) => {
                    adapters::Place::Byte(resolver.byte_on_disk(&self.place.file, *at))
                }
                // No function of the module of island values crosses by an adapter.
                Position::End | Position::IslandValuesModule | Position::IslandValues => {
                    adapters::Place::End
                }
            },
            removed: 0,
            // A line before the last of a file stays the one it is on disk.
            text: self.program.replace('\n', " "),
        });
        Ok(edits)
    }

    /// Has the crate analysed with what the adapter stands on, and the island compiled with its
    /// half.
    pub(super) fn keep(self, resolver: &Resolver<'tcx>) -> Result<(), CannotCross> {
        resolver
            .island_values
            .borrow_mut()
            .adapting
            .injections
            .push(Injection {
                file: self.place.file,
                position: self.place.position,
                source: self.island,
            });
        self.found.keep(resolver)
    }
}
