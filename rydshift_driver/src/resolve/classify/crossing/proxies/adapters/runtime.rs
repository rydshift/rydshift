//! The adapter of a function whose body a macro writes, where nothing can be written in the body's
//! place: a function of its module that calls the island function, which the program calls in
//! place of the body. The body stays as the crate has it, where const code and the island run it,
//! and what it needs is the island function's (`Resolver::original_of`).

use rustc_hir::def_id::{CRATE_DEF_ID, LocalDefId};
use rustc_middle::ty::TyCtxt;
use rydshift_ir::island::classification::refusals::{CannotCross, Unproxied};
use rydshift_ir::island::shim::values::RUNTIME_OF;

use super::super::values::named::{narrowest_module, visibility_within};
use super::super::{clauses_written, printed};
use super::convert::bounds::future_output;
use super::convert::{CORE, Unwritten};
use super::edits::Parameter;
use super::number;
use super::signature::Declared;

/// The name of the function the program calls in place of the body of the function `number`.
pub(in crate::resolve) fn runtime_name(number: u64) -> String {
    format!("{RUNTIME_OF}{number:016x}")
}

/// What a parameter named `name` is named in that function, where `self` names none.
pub(super) fn runtime_parameter(name: &str) -> String {
    if name == "self" {
        "__rydshift_receiver".to_owned()
    } else {
        name.to_owned()
    }
}

/// The function of `def`'s module the program calls in place of its body, `body`, of
/// parameters `named` and the types `declared` gives them.
pub(super) fn runtime_function<'tcx>(
    tcx: TyCtxt<'tcx>,
    def: LocalDefId,
    declared: &Declared<'tcx>,
    named: &[Parameter],
    body: &str,
) -> Result<String, Unwritten> {
    let bounds = clauses_written(tcx, &declared.clauses).map_err(|what| {
        Unwritten::Refused(CannotCross::Unproxied {
            parameter: what.clone(),
            why: Box::new(Unproxied::OtherBound { bound: what }),
        })
    })?;
    let generics: Vec<String> = declared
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
            declared
                .constants
                .iter()
                .map(|(name, ty, _)| format!("const {name}: {ty}")),
        )
        .collect();
    let generics = if generics.is_empty() {
        String::new()
    } else {
        format!("<{}>", generics.join(", "))
    };
    let parameters: Vec<String> = named
        .iter()
        .zip(&declared.inputs)
        .map(|(parameter, ty)| format!("{}: {}", parameter.name, printed(*ty)))
        .collect();
    let bounds = if bounds.is_empty() {
        String::new()
    } else {
        format!(" where {}", bounds.join(", "))
    };
    // One in place of an `async fn`'s body is an `async fn` answering what its future does.
    let (asynchronous, output) = if tcx.asyncness(def).is_async() {
        let output = future_output(tcx, declared.output)
            .ok_or(Unwritten::Refused(CannotCross::AdaptedBody))?;
        ("async ", output)
    } else {
        ("", declared.output)
    };
    // Nothing names it but the program's calls in place of the body, which the driver writes.
    let narrowest = narrowest_module(tcx, declared.inputs.iter().copied().chain([output]))
        .unwrap_or(CRATE_DEF_ID.to_def_id());
    Ok(format!(
        "#[doc(hidden)] {} {asynchronous}{}fn {}{generics}({}) -> {}{bounds} {body}\n",
        visibility_within(tcx, Some(narrowest)),
        if declared.is_unsafe { "unsafe " } else { "" },
        runtime_name(number(tcx, def)),
        parameters.join(", "),
        printed(output)
    ))
}
