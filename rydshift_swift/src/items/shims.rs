//! A trait's method that only some of its impls track. A call through a bound hands the caller's
//! location; a trait object hands none, and Rust's shim calls a tracked impl with its own
//! definition. Each witness meets both: the requirement that takes the location, and
//! `_shim_<method>` that takes none, which a trait object's entry calls.

use rydshift_ir::item::{CallerKind, RequirementCaller};

use super::names::shim_name;
use crate::SwiftCodegen;
use crate::body::locations::{CALLER, location_literal};
use crate::runtime::Runtime;
use crate::swift::{
    Argument, Declaration, Expression, Function as SwiftFunction, Param, Statement, Type,
};

/// What a requirement of a protocol is called with: each of `params` by its label.
fn forwarded(params: &[Param]) -> Vec<Argument> {
    params
        .iter()
        .map(|param| Argument {
            label: param.label.clone(),
            value: Expression::name(&param.name),
        })
        .collect()
}

/// `declared` under the name `name` with `params`, whose body calls the method `declared` names
/// on `Self` with `arguments`.
fn forwarding(
    declared: &SwiftFunction,
    name: String,
    params: Vec<Param>,
    arguments: Vec<Argument>,
) -> Declaration {
    let call = Expression::TypeName(Type::Conforming)
        .member(&declared.name)
        .call_with(arguments)
        .tried();
    Declaration::Function(SwiftFunction {
        name,
        params,
        body: Some(vec![Statement::Return(Some(call))]),
        ..declared.clone()
    })
}

/// The requirement a trait object's entry calls, of a requirement `declared` that takes the
/// caller's location last: the same without it.
pub(super) fn requirement_shim(declared: &Declaration) -> Option<Declaration> {
    let Declaration::Function(function) = declared else {
        return None;
    };
    let mut params = function.params.clone();
    params.pop();
    Some(Declaration::Function(SwiftFunction {
        name: shim_name(&function.name),
        params,
        ..function.clone()
    }))
}

impl SwiftCodegen<'_> {
    /// What a witness adds to `declared`, its method that meets a requirement `requirement` and
    /// tracks as `caller` says: for a method only some impl tracks, the requirement it does not
    /// declare itself and the entry a trait object calls.
    pub(super) fn caller_members(
        &self,
        declared: &Declaration,
        requirement: RequirementCaller,
        caller: CallerKind,
    ) -> Option<Vec<Declaration>> {
        let members = shim_members(
            declared,
            requirement,
            caller,
            &self.context.krate.source_files,
        );
        if members.is_none() {
            self.error_unplaced("rydshift: a panic location names no source file");
        }
        members
    }
}

/// `caller_members`, its locations written in `source_files`.
fn shim_members(
    declared: &Declaration,
    requirement: RequirementCaller,
    caller: CallerKind,
    source_files: &[String],
) -> Option<Vec<Declaration>> {
    let function = match declared {
        Declaration::Function(function) => function,
        Declaration::MainActor(inner) => match &**inner {
            Declaration::Function(function) => function,
            _ => return Some(Vec::new()),
        },
        _ => return Some(Vec::new()),
    };
    let wrapped = |member: Declaration| match declared {
        Declaration::MainActor(_) => Declaration::MainActor(Box::new(member)),
        _ => member,
    };
    match (requirement, caller) {
        (RequirementCaller::Own | RequirementCaller::Tracked, _) => Some(Vec::new()),
        // It takes the location last: the shim hands it its own definition.
        (RequirementCaller::ImplTracked, CallerKind::Tracked { definition }) => {
            let mut params = function.params.clone();
            params.pop();
            let mut arguments = forwarded(&params);
            arguments.push(Argument::unlabelled(location_literal(
                source_files,
                definition,
            )?));
            Some(vec![wrapped(forwarding(
                function,
                shim_name(&function.name),
                params,
                arguments,
            ))])
        }
        // It takes no location: the requirement's is dropped, and the shim is the method.
        (RequirementCaller::ImplTracked, CallerKind::Own) => {
            let arguments = forwarded(&function.params);
            let mut located = function.params.clone();
            located.push(Param {
                label: None,
                name: CALLER.to_owned(),
                ty: Runtime::Location.ty(Vec::new()),
                inout: false,
            });
            Some(vec![
                wrapped(forwarding(
                    function,
                    function.name.clone(),
                    located,
                    arguments.clone(),
                )),
                wrapped(forwarding(
                    function,
                    shim_name(&function.name),
                    function.params.clone(),
                    arguments,
                )),
            ])
        }
    }
}
