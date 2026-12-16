//! The island's half of the island values (`docs/whitepaper/generic-islands.md`): each island
//! value's type, holding the entry as the program's does; the table of each, which holds a
//! function of the island's type for each island function of its methods; and each island
//! function, which calls the function the table of the value or the type it is called for holds.

use std::collections::BTreeMap;

use rustc_hir::def_id::{CRATE_DEF_ID, LocalDefId};
use rustc_middle::ty::{self, Ty, TyCtxt, TypeFoldable, TypeVisitableExt};
use rydshift_ir::island::classification::homes::Place;
use rydshift_ir::island::manifest::Injection;
use rydshift_ir::island::shim::values::{
    IslandModule, MODULE, RELEASE, RENEW, homed_module, support_path, table, wire_path,
};

use super::super::{path_named, printed};
use super::homes::values_of;
use super::visible::Visible;
use crate::resolve::classify::home::place::module_end;
use super::super::slots::lifetime_name;
use super::written::ValueReceiver;
use super::{Associated, Family, mention_name};
use super::super::adapters::objects::held_impl;
use crate::resolve::Resolver;
use crossing::mention_of;
use functions::{Named, function_items};
use gathered::{functions, written_in};
use naming::{Naming, Relative, Valued};

mod bound;
mod crossing;
mod functions;
mod gathered;
mod naming;

/// The parameter a table's functions take the island's type as.
const VALUE: &str = "__RydshiftValue";

/// What the island module is written of for one family.
struct Writer<'family, 'tcx> {
    tcx: TyCtxt<'tcx>,
    family: &'family Family<'tcx>,
    naming: Naming,
    /// The family's lifetimes as a declaration and a use write them, empty where it has none.
    lifetimes: String,
}

impl<'family, 'tcx> Writer<'family, 'tcx> {
    fn new(
        tcx: TyCtxt<'tcx>,
        family: &'family Family<'tcx>,
        naming: Naming,
    ) -> Writer<'family, 'tcx> {
        let lifetimes = naming.lifetimes();
        Writer {
            tcx,
            family,
            naming,
            lifetimes,
        }
    }

    /// `value` printed as the table of the island value at `place` sees it.
    fn relative<T: TypeFoldable<TyCtxt<'tcx>> + std::fmt::Display>(
        &self,
        place: usize,
        value: T,
    ) -> String {
        printed(self.seen(place, value))
    }

    /// `value` as the table of the island value at `place` sees it.
    fn seen<T: TypeFoldable<TyCtxt<'tcx>>>(&self, place: usize, value: T) -> T {
        value.fold_with(&mut Relative {
            tcx: self.tcx,
            family: self.family,
            place,
            naming: &self.naming,
        })
    }

    fn name(&self, place: usize) -> &str {
        self.family
            .nodes
            .get(place)
            .map_or("", |node| node.name.as_str())
    }

    /// The table of the island value at `place`, as a type is written.
    fn table_type(&self, place: usize) -> String {
        format!("{}{}", table(self.name(place)), self.lifetimes)
    }

    /// The entries of the implementations of the family's slot types, as its tables' functions
    /// hold them, or nothing where it names none.
    fn types(&self) -> String {
        if self.family.mentioned.is_empty() {
            String::new()
        } else {
            "types".to_owned()
        }
    }

    /// The writer of the sibling at `index`, at this family's names for what its family names.
    fn sibling(&self, index: usize) -> Option<Writer<'family, 'tcx>> {
        let sibling = self.family.siblings.get(index)?;
        let pick = |names: &[String], at: &[usize]| {
            at.iter()
                .map(|at| names.get(*at).cloned())
                .collect::<Option<Vec<String>>>()
        };
        let naming = Naming {
            value: self.naming.siblings.get(index)?.clone(),
            lifetimes: pick(&self.naming.lifetimes, &sibling.lifetimes)?,
            mentioned: pick(&self.naming.mentioned, &sibling.mentioned)?,
            siblings: pick(&self.naming.siblings, &sibling.siblings)?,
        };
        Some(Writer::new(self.tcx, &sibling.family, naming))
    }

    /// The island value `ty` is, of the family's or of a sibling's, as the table of the island
    /// value at `place` takes and gives it.
    fn valued(&self, place: usize, ty: Ty<'tcx>) -> Option<Valued> {
        let ty::Adt(adt, _) = ty.kind() else {
            return None;
        };
        let name = self.tcx.item_name(adt.did());
        if let Some(node) = self
            .family
            .nodes
            .iter()
            .position(|node| node.name == name.as_str())
        {
            return Some(self.own_valued(place, node));
        }
        let (index, node) = self.family.sibling_named(name.as_str())?;
        self.sibling_valued(index, node)
    }

    /// The island value at `node` of the sibling at `index`, as this family's tables take and
    /// give it: made with the entries of the slot types it names, from among this family's.
    fn sibling_valued(&self, index: usize, node: usize) -> Option<Valued> {
        let writer = self.sibling(index)?;
        let mut valued = writer.own_valued(0, node);
        let mentioned: Vec<String> = self
            .family
            .siblings
            .get(index)?
            .mentioned
            .iter()
            .map(|at| format!("types[{at}]"))
            .collect();
        valued.types = if mentioned.is_empty() {
            String::new()
        } else {
            format!("[{}]", mentioned.join(", "))
        };
        Some(valued)
    }

    /// The family's island value at `node`, as the table of the one at `place` takes and gives it.
    fn own_valued(&self, place: usize, node: usize) -> Valued {
        let island = self.relative(
            place,
            self.family
                .nodes
                .get(node)
                .map_or(self.tcx.types.unit, |node| node.ty),
        );
        let ty = self
            .family
            .nodes
            .get(node)
            .map_or(self.tcx.types.unit, |node| node.ty);
        Valued {
            name: self.name(node).to_owned(),
            phantom: !self.family.lifetimes.is_empty() || !self.family.mentioned.is_empty(),
            // One generic over the family is a cell wherever an instance of it may be one.
            frozen: !ty.has_param() && ty.is_freeze(self.tcx, ty::TypingEnv::fully_monomorphized()),
            table: self.table_type(node),
            path: table(self.name(node)),
            island,
            made_at: self.naming.made_at(),
            types: self.types(),
        }
    }

    /// Whether `ty` holds an island value of the family, or a value of a slot type it names.
    fn holds(&self, ty: Ty<'tcx>) -> bool {
        ty.walk()
            .filter_map(|argument| argument.as_type())
            .any(|part| self.valued(0, part).is_some() || mention_of(part).is_some())
    }

    /// Whether every type `ty` names, as the table of the island value at `place` sees it, is
    /// one the table names: the island's type, a slot type or a sibling's island type.
    fn names(&self, place: usize, ty: Ty<'tcx>) -> bool {
        self.seen(place, ty)
            .walk()
            .filter_map(|part| part.as_type())
            .all(|part| match part.kind() {
                ty::Param(parameter) => {
                    let name = parameter.name.as_str();
                    name == self.naming.value
                        || self.naming.mentioned.iter().any(|known| known == name)
                        || self.naming.siblings.iter().any(|known| known == name)
                }
                _ => true,
            })
    }

    /// Whether `fixed`, as the table of the island value at `place` sees it, is `associated` of
    /// the island's type itself, which a bound fixing it to that says nothing of.
    fn is_own(&self, place: usize, associated: &Associated<'tcx>, fixed: Ty<'tcx>) -> bool {
        match self.seen(place, fixed).kind() {
            ty::Alias(_, alias) => {
                alias.kind.try_to_projection() == Some(associated.item)
                    && matches!(
                        alias.self_ty().kind(),
                        ty::Param(parameter) if parameter.name.as_str() == self.naming.value
                    )
            }
            _ => false,
        }
    }
}

/// The functions of the module of island values, by their names.
fn functions(tcx: TyCtxt<'_>) -> BTreeMap<String, LocalDefId> {
    tcx.hir_crate_items(())
        .definitions()
        .filter(|def| tcx.def_kind(*def) == DefKind::Fn)
        .filter(|def| {
            tcx.opt_local_parent(*def)
                .is_some_and(|parent| is_values_module(tcx, parent))
        })
        .map(|def| (tcx.item_name(def.to_def_id()).to_string(), def))
        .collect()
}

/// The island's module of island values, or nothing where the crate has none. What cannot be
/// written is reported at its function.
pub(in crate::resolve) fn island_module(resolver: &Resolver<'_>) -> Option<IslandModule> {
    let tcx = resolver.tcx;
    let values = resolver.island_values.borrow();
    // The analysis has the module wherever it has code of a family or an adapter, and the
    // island has the functions the analysis found in it.
    if values.injected_families().next().is_none()
        && values.adapting.helpers.is_empty()
        && values.adapting.analysed.is_empty()
    {
        return None;
    }
    let defs = functions(tcx);
    let wire = wire_path();
    let mut root = format!(
        "#[doc(hidden)] pub mod {MODULE} {{ #[doc(hidden)] pub fn {RELEASE}(entry: u64) {{ {wire}::island_values::release(entry) }} #[doc(hidden)] pub fn {RENEW}(entry: u64) -> u64 {{ {wire}::island_values::renew(entry) }}\n"
    );
    // What names what is private to a module is written into a module of island values there.
    let mut homed: BTreeMap<String, (LocalDefId, String)> = BTreeMap::new();
    let mut counter = 0_usize;
    for helper in values.adapting.helpers.values() {
        let text = written_in(tcx, &mut root, &mut homed, helper.home);
        text.push_str(&helper.island);
        text.push('\n');
    }
    for (name, family) in values.injected_families() {
        let declared: Vec<String> = (0..family.lifetimes.len()).map(lifetime_name).collect();
        let lifetimes = if declared.is_empty() {
            String::new()
        } else {
            format!("<{}>", declared.join(", "))
        };
        let writer = Writer::new(tcx, family, Naming::of(family));
        let mentioned: Vec<String> = (0..family.mentioned.len()).map(mention_name).collect();
        // The island value is generic over the slot types too, which its table is not.
        let generics: Vec<String> = declared.iter().chain(&mentioned).cloned().collect();
        let generics = if generics.is_empty() {
            String::new()
        } else {
            format!("<{}>", generics.join(", "))
        };
        let held: Vec<String> = declared
            .iter()
            .map(|lifetime| format!("&{lifetime} ()"))
            .chain(mentioned.iter().map(|name| format!("fn() -> {name}")))
            .collect();
        let phantom = if held.is_empty() {
            String::new()
        } else {
            format!(
                ", pub crate::__rydshift_extern_core::marker::PhantomData<({},)>",
                held.join(", ")
            )
        };
        // Each table holds the trait's lifetimes in a marker, as its methods may name none of them.
        let lifetimes_marker = (!declared.is_empty()).then(|| {
            let held: Vec<String> = declared
                .iter()
                .map(|lifetime| format!("&{lifetime} ()"))
                .collect();
            format!(
                "crate::__rydshift_extern_core::marker::PhantomData<({},)>",
                held.join(", ")
            )
        });
        let made_at = writer.naming.made_at();
        let count = family.mentioned.len();
        let (types_field, types_parameter) = if count == 0 {
            (None, String::new())
        } else {
            (
                Some(format!("pub types: [u64; {count}]")),
                format!("types: [u64; {count}]"),
            )
        };
        let proxied: Vec<String> = mentioned
            .iter()
            .map(|name| format!("{name}: {wire}::proxy::Proxy"))
            .collect();
        // What the table keeps of the call that made it, for as long as a value it holds.
        let kept = if count == 0 {
            String::new()
        } else {
            format!(
                "fn retain(&self) {{ for types in self.types {{ {wire}::proxy::retain(types) }} }} fn let_go(&self) {{ for types in self.types {{ if let crate::__rydshift_extern_core::result::Result::Err(failure) = {wire}::proxy::let_go(types) {{ {support}::host_broke(&failure) }} }} }} ",
                support = support_path()
            )
        };
        for (place, node) in family.nodes.iter().enumerate() {
            let mut fields = Vec::new();
            let mut filled = Vec::new();
            for (function, (owner, value_function)) in &values.functions {
                if owner != name || value_function.node != place {
                    continue;
                }
                let Some(def) = defs.get(function) else {
                    resolver.error_island(
                        tcx.def_span(CRATE_DEF_ID),
                        format!("rydshift: the island function `{function}` of an island value's method is not in the crate it was written into; this is a bug in rydshift"),
                    );
                    continue;
                };
                let module = format!("__rydshift_value_function{counter}");
                counter = counter.saturating_add(1);
                let field = format!("function{}", fields.len());
                let named = Named {
                    function,
                    module: &module,
                    field: &field,
                };
                match function_items(resolver, &writer, *def, &named, value_function) {
                    Ok(items) => {
                        text.push_str(&items);
                        text.push('\n');
                    }
                    Err(message) => {
                        resolver.error_island(tcx.def_span(*def), message);
                        continue;
                    }
                }
                fields.push(format!("pub {field}: {module}::Signature{lifetimes}"));
                filled.push(format!("{field}: {module}::table::<{VALUE}{made_at}>"));
            }
            let same: Vec<String> = (0..fields.len())
                .map(|index| {
                    format!("crate::__rydshift_extern_core::ptr::fn_addr_eq(self.function{index}, other.function{index})")
                })
                .collect();
            let same = if same.is_empty() {
                "true".to_owned()
            } else {
                same.join(" && ")
            };
            let marker_field = lifetimes_marker
                .as_ref()
                .map(|marker| format!("pub lifetimes: {marker}"));
            let marker_filled = lifetimes_marker
                .as_ref()
                .map(|_| "lifetimes: crate::__rydshift_extern_core::marker::PhantomData");
            let bounds: Vec<String> = writer
                .bounds(place)
                .into_iter()
                .chain(proxied.iter().cloned())
                .collect();
            // The types of the island values a method of no value is called for.
            let bound = writer.bound(place, &|owner, at| {
                values.functions.values().any(|(family, value_function)| {
                    family == owner
                        && value_function.node == at
                        && matches!(
                            value_function.receiver,
                            ValueReceiver::Typed | ValueReceiver::Passed
                        )
                })
            });
            text.push_str(&format!(
                "#[doc(hidden)] pub struct {}{generics}(pub u64{phantom}); \
                 #[doc(hidden)] #[derive(Clone, Copy)] pub struct {table}{lifetimes} {{ {fields} }} \
                 impl{lifetimes} {wire}::island_values::Table for {table}{lifetimes} {{ fn same(&self, other: &Self) -> bool {{ {same} }} {copies}{kept}}} \
                 impl{lifetimes} {table}{lifetimes} {{ pub fn of<{VALUE}{made_at}>({types_parameter}) -> Self where {bounds} {{ {table} {{ {filled} }} }} \
                 pub fn bind<{VALUE}{made_at}>({types_parameter}) -> {wire}::island_values::Bound where {bounds} {{ {wire}::island_values::bind(&[{bound}]) }} {given}}} ",
                node.name,
                table = table(&node.name),
                // A trait of no method the island calls has a table of the slots' types alone.
                fields = fields
                    .iter()
                    .chain(&types_field)
                    .chain(&marker_field)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", "),
                bounds = bounds.join(", "),
                filled = filled
                    .iter()
                    .map(String::as_str)
                    .chain(types_field.as_ref().map(|_| "types"))
                    .chain(marker_filled)
                    .collect::<Vec<_>>()
                    .join(", "),
                bound = bound.join(", "),
                copies = match (node.copied, family.outlasts) {
                    (false, _) => String::new(),
                    (true, outlasts) => format!(
                        "const COPIES: {wire}::island_values::Copies = {wire}::island_values::Copies::{}; ",
                        if outlasts { "ForRun" } else { "ForCall" }
                    ),
                },
                given = writer.given_whole(place, node.sized),
            ));
            text.push('\n');
        }
    }
    root.push('}');
    let source = match &values.visible {
        Some(visible) => visible.renamed(&root),
        None => root,
    };
    let homes: Vec<LocalDefId> = homed.values().map(|(home, _)| *home).collect();
    let mut injections = Vec::new();
    for (home, text) in homed.into_values() {
        let renamed = match values.visible_in(Some(home)) {
            Some(visible) => visible.renamed(&text),
            None => Visible::from_module(tcx, home).renamed(&text),
        };
        // The module sees the root's island values and those of each module around it, which
        // its siblings' code is written in.
        let seen: String = std::iter::once(None)
            .chain(
                homes
                    .iter()
                    .filter(|other| **other != home && tcx.is_descendant_of(home.to_def_id(), other.to_def_id()))
                    .map(|other| Some(*other)),
            )
            .map(|other| format!("use {}::*; ", values_of(tcx, other)))
            .collect();
        match module_end(tcx, home) {
            Ok(Place { file, position }) => injections.push(Injection {
                file,
                position,
                source: homed_module(&format!("{seen}{renamed}")),
            }),
            Err(why) => resolver.error_island(
                tcx.def_span(home),
                format!(
                    "rydshift: the island values of `{}` cannot be written there, as {why}; this is a bug in rydshift",
                    path_named(tcx, home.to_def_id())
                ),
            ),
        }
    }
    Some(IslandModule {
        source,
        homed: injections,
        features: values.kept_features(),
    })
}
