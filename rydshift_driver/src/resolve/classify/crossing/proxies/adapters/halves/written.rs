//! The island function an adapter calls as the program is analysed with it and as the island
//! has it: the island's declares each type of the program's a value it gives names as a proxy,
//! whose slot's implementations that value's table keeps.

use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::{self, TyCtxt};
use rydshift_ir::island::classification::refusals::CannotCross;
use rydshift_ir::island::shim::values::wire_path;

use super::super::super::{clauses_written, printed};
use super::super::convert::{CORE, Converting, Crossed, Unwritten};
use super::super::{half_name, number};
use super::{Halves, called, visibility};

impl<'tcx> Halves<'tcx> {
    /// The island function as the program is analysed with it, as the island has it, and the call
    /// of it that stands for the function's body.
    pub(super) fn written(
        tcx: TyCtxt<'tcx>,
        def: LocalDefId,
        converting: &mut Converting<'_, 'tcx>,
        taken: &[Crossed<'tcx>],
        given: &Crossed<'tcx>,
    ) -> Result<(String, String, String, String), Unwritten> {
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
        // The function's types a value the island gives names, each a proxy where the island runs.
        let named: Vec<String> = converting
            .families
            .iter()
            .flat_map(|family| family.mentioned.iter())
            .filter_map(|named| match named.kind() {
                ty::Param(parameter) => Some(parameter.name.to_string()),
                _ => None,
            })
            .collect();
        let proxy = format!("{}::proxy::Proxy", wire_path());
        let generics = |bound: &dyn Fn(&super::super::convert::Added) -> String,
                        proxied: &[String]|
         -> String {
            let written: Vec<String> = declared
                .lifetimes
                .iter()
                .cloned()
                .chain(declared.types.iter().map(|parameter| {
                    match (parameter.sized, proxied.contains(&parameter.name)) {
                        (true, false) => parameter.name.clone(),
                        (true, true) => format!("{}: {proxy}", parameter.name),
                        (false, _) => format!("{}: ?{CORE}::marker::Sized", parameter.name),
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
                visibility(
                    tcx,
                    def,
                    taken.iter().map(|crossed| crossed.ty).chain([given.ty])
                ),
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
            header(generics(&|added| added.program.clone(), &[]))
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
            header(generics(&|added| added.island.clone(), &named)),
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
        // The same from a function of the module, whose parameters are the declared ones.
        let declared_names: Vec<String> = declared
            .types
            .iter()
            .map(|parameter| {
                if futures.contains(&parameter.name) {
                    "_".to_owned()
                } else {
                    parameter.name.clone()
                }
            })
            .chain(converting.added.iter().map(|_| "_".to_owned()))
            .chain(
                declared
                    .constants
                    .iter()
                    .map(|(name, _, _)| format!("{{ {name} }}")),
            )
            .collect();
        let declared_names = if declared_names.is_empty() {
            String::new()
        } else {
            format!("::<{}>", declared_names.join(", "))
        };
        let handed: Vec<String> = taken.iter().map(|crossed| crossed.made.clone()).collect();
        let handed = handed.join(", ");
        Ok((
            program,
            island,
            format!("{name}{named}({handed})"),
            format!("{name}{declared_names}({handed})"),
        ))
    }
}
