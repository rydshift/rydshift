//! The island function an adapter calls: what it is declared as, the body it has where the island
//! runs it, which calls the function adapted as the crate has it, and what the program calls it
//! with in that function's place.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{CRATE_DEF_ID, LocalDefId};
use rustc_middle::ty::print::PrintTraitRefExt;
use rustc_middle::ty::{self, Ty, TyCtxt};
use rydshift_ir::island::adapters::{self, SourceEdit};
use rydshift_ir::island::classification::homes::Place;
use rydshift_ir::island::classification::refusals::CannotCross;
use rydshift_ir::island::manifest::{Injection, Position};
use rydshift_ir::island::shim::values::{ORIGINAL, ORIGINAL_ASYNC};
use rydshift_ir::symbol::SymbolId;

use super::super::printed;
use super::super::values::Family;
use super::super::values::named::{narrowest_module, visibility_within};
use super::super::values::visible::Visible;
use super::constant::{selecting, selects_itself};
use super::convert::{CORE, Converting, Crossed, Unwritten};
use super::edits::{Parameter, body_edits, parameters, written_body};
use super::runtime::{runtime_function, runtime_parameter};
use super::signature::Declared;
use super::{Helper, polls};
use crate::resolve::Resolver;

mod written;

/// A function's adapter, but for where in the function it is written.
pub(super) struct Halves<'tcx> {
    place: Place,
    /// The island function, as the program is analysed with it and as the island has it.
    program: String,
    island: String,
    /// What the function's body is where the program runs it.
    pub(super) body: String,
    /// The function the program calls in place of the function's body, where a macro writes that
    /// body, or it is a `const fn` that cannot select between its body and the island's call,
    /// and nothing can be written in its place (`runtime.rs`).
    runtime: Option<String>,
    found: Found<'tcx>,
}

/// What an adapter stands on in the module of island values.
#[derive(Default)]
struct Found<'tcx> {
    helpers: Vec<(String, Helper)>,
    families: Vec<Family<'tcx>>,
    objects: Vec<(String, super::objects::SharedObject)>,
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
        values.adapting.objects.extend(self.objects);
        values
            .adapting
            .helpers
            .insert(ORIGINAL.to_owned(), original());
        Ok(())
    }
}

/// Finds again what the trait object `object` stands on, whose allocations `shares`, the program's
/// function that makes an object of one, crosses: an analysis that crosses the object as itself
/// writes the module of island values anew without the adapter that first found it.
pub(super) fn object_found<'tcx>(
    resolver: &Resolver<'tcx>,
    shares: LocalDefId,
    object: Ty<'tcx>,
) -> Result<(), CannotCross> {
    let mut converting = Converting::new(resolver, shares, Declared::of(resolver.tcx, shares));
    match converting.shared_object(object, object, "value") {
        Ok(_) | Err(Unwritten::Later) => {}
        Err(Unwritten::Refused(reason)) => return Err(reason),
    }
    Found {
        helpers: std::mem::take(&mut converting.helpers),
        families: std::mem::take(&mut converting.families),
        objects: std::mem::take(&mut converting.objects),
    }
    .keep(resolver)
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

/// The island function of `def`, as `pub` as the function is and as what its signature, `types`,
/// names lets it be.
fn visibility<'tcx>(
    tcx: TyCtxt<'tcx>,
    def: LocalDefId,
    types: impl Iterator<Item = Ty<'tcx>>,
) -> String {
    let narrowest = narrowest_module(tcx, types).or_else(|| {
        (!tcx.effective_visibilities(()).is_reachable(def)).then(|| CRATE_DEF_ID.to_def_id())
    });
    visibility_within(tcx, narrowest)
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
        let module = tcx.parent_module_from_def_id(def).to_local_def_id();
        let place = place(module)?;
        let macro_written = written_body(tcx, def)?.from_expansion();
        let is_const = tcx.is_const_fn(def.to_def_id());
        // The program calls a function in place of a body nothing can be written into.
        let called_instead = macro_written || is_const && !selects_itself(tcx, def)?;
        let mut named = parameters(tcx, def)?;
        if called_instead {
            for parameter in &mut named {
                parameter.name = runtime_parameter(&parameter.name);
            }
        }
        let mut converting = Converting::new(resolver, def, Declared::of(tcx, def));
        let converted = Self::converted(&mut converting, &named);
        let later = converting.later;
        let mut found = Found {
            helpers: std::mem::take(&mut converting.helpers),
            families: std::mem::take(&mut converting.families),
            objects: std::mem::take(&mut converting.objects),
        };
        // Each analysis writes the module anew from what it found, so the trait a future crosses
        // by is kept once the crate has it, as adapters written with it name it.
        if converting.polling.is_some() {
            found.helpers.push(polls::helper());
        }
        if is_const && !called_instead {
            found.helpers.push(selecting());
        }
        let (taken, given) = match converted {
            Ok(converted) if !later => converted,
            Ok(_) | Err(Unwritten::Later) => {
                if converting.polling.is_none() {
                    found.helpers.push(polls::helper());
                }
                found.keep(resolver)?;
                return Err(Unwritten::Later);
            }
            Err(refused) => return Err(refused),
        };
        let visible = Visible::from_module(tcx, module);
        let (program, island, called_by, runtime_called) =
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
        let runtime = called_instead
            .then(|| {
                let call = format!("{}::{runtime_called}", module_path(tcx, module));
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
                runtime_function(tcx, def, &converting.declared, &named, &body)
            })
            .transpose()?;
        Ok(Halves {
            place,
            program: visible.renamed(&program),
            island: visible.renamed(&island),
            body: visible.renamed(&body),
            runtime: runtime.map(|runtime| visible.renamed(&runtime)),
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

    /// The edits of the crate's source the adapter is, beside its function and in its body.
    pub(super) fn edits(
        &self,
        resolver: &Resolver<'tcx>,
        def: LocalDefId,
    ) -> Result<Vec<SourceEdit>, CannotCross> {
        let mut edits = match &self.runtime {
            Some(_) => Vec::new(),
            None => body_edits(resolver, def, &self.body)?,
        };
        edits.push(SourceEdit {
            file: self.place.file.clone(),
            place: match &self.place.position {
                Position::Brace(at) | Position::After(at) | Position::Block(at) => {
                    adapters::Place::Byte(resolver.byte_on_disk(&self.place.file, *at))
                }
                // No function of the module of island values crosses by an adapter.
                Position::End | Position::IslandValuesModule | Position::IslandValues => {
                    adapters::Place::End
                }
            },
            removed: 0,
            // A line before the last of a file stays the one it is on disk.
            text: format!(
                "{}{}",
                self.program,
                self.runtime.as_deref().unwrap_or_default()
            )
            .replace('\n', " "),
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
