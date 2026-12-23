//! A trait's method that only some of its impls track. A call through a bound hands the caller's
//! location; a trait object hands none, and Rust's shim calls a tracked impl with its own
//! definition. Each witness meets both: the requirement that takes the location, and
//! `_shim_<method>` that takes none, which a trait object's entry calls.

use rydshift_ir::call::TraitId;
use rydshift_ir::item::{CallerKind, Function, RequirementCaller};

use super::names::{lent_name, method_name, placed_name, shim_name};
use super::recast::recast;
use crate::SwiftCodegen;
use crate::body::addressed_references::fixed;
use crate::body::locations::{CALLER, location_literal};
use crate::runtime::Runtime;
use crate::runtime::thrown::panic_type;
use crate::swift::{
    Argument, Declaration, Expression, Function as SwiftFunction, Param, Statement, Type,
};

/// What a requirement of a protocol is called with: each of `params` by its label.
pub(crate) fn forwarded(params: &[Param]) -> Vec<Argument> {
    params
        .iter()
        .map(|param| Argument {
            label: param.label.clone(),
            value: if param.inout {
                Expression::InOut(Box::new(Expression::name(&param.name)))
            } else {
                Expression::name(&param.name)
            },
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

/// The function `declared` is, and what puts a member beside it as `declared` is put: on the
/// main actor where it is.
fn declared_function(
    declared: &Declaration,
) -> Option<(&SwiftFunction, impl Fn(Declaration) -> Declaration + '_)> {
    let function = if let Declaration::Function(function) = declared {
        function
    } else if let Declaration::MainActor(inner) = declared
        && let Declaration::Function(function) = &**inner
    {
        function
    } else {
        return None;
    };
    let isolated = matches!(declared, Declaration::MainActor(_));
    Some((function, move |member: Declaration| {
        if isolated {
            Declaration::MainActor(Box::new(member))
        } else {
            member
        }
    }))
}

impl SwiftCodegen<'_> {
    /// The member a call of `function`, an impl's method of `trait_id` named `name`, calls: the one
    /// that keeps the place of the part it lends, where it has one.
    pub(crate) fn called_member(
        &self,
        function: &Function,
        name: &str,
        trait_id: TraitId,
    ) -> String {
        let member = method_name(name, trait_id);
        if self.lends_standard_part(function) || self.gives_placed_inside(function) {
            placed_name(&member)
        } else {
            member
        }
    }
}

/// `declared`, an impl's method that gives `own`, under a name of its own, and the member that meets
/// the runtime's requirement, which gives the same as `plain`.
pub(super) fn valued_inside(
    declared: &Declaration,
    (own, plain): (&Type, Type),
) -> Option<[Declaration; 2]> {
    let (function, wrapped) = declared_function(declared)?;
    let placed = SwiftFunction {
        name: placed_name(&function.name),
        ..function.clone()
    };
    let call = Expression::TypeName(Type::Conforming)
        .member(&placed.name)
        .call_with(forwarded(&function.params))
        .tried();
    let crossed = recast(Expression::name("given"), own, &plain, &|_, _| false)?;
    let valued = SwiftFunction {
        output: plain,
        body: Some(vec![
            Statement::Let {
                name: "given".to_owned(),
                ty: None,
                value: Some(call),
            },
            Statement::Return(Some(crossed)),
        ]),
        ..function.clone()
    };
    Some([
        wrapped(Declaration::Function(placed)),
        wrapped(Declaration::Function(valued)),
    ])
}

/// How the member of an impl that keeps places gives the part it lends.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum PartLent {
    /// As the `MutSlice` of a slice.
    Slice,
    /// As the `MutRef` of its place.
    Place,
    /// As its value, whose place nothing reads.
    Value,
}

/// `declared`, an impl's method that gives a part of its receiver as `lent` says, under a name of its
/// own, and the member that meets the runtime's requirement, which reads the value of that part.
pub(super) fn placed_members(
    declared: &Declaration,
    lent: PartLent,
    (receiver, value): (Option<Type>, Type),
) -> Option<[Declaration; 3]> {
    let (function, wrapped) = declared_function(declared)?;
    let placed = SwiftFunction {
        name: placed_name(&function.name),
        ..function.clone()
    };
    let generic = lent_member(function, &placed.name, (receiver.is_some(), lent), &value)?;
    let mut arguments = forwarded(&function.params);
    let mut params = function.params.clone();
    // The library hands the receiver as its value, which lies nowhere the program reads.
    if let (Some(receiver), Some(param), Some(argument)) =
        (receiver, params.first_mut(), arguments.first_mut())
    {
        param.ty = receiver;
        argument.value = fixed(argument.value.clone());
    }
    let call = Expression::TypeName(Type::Conforming)
        .member(&placed.name)
        .call_with(arguments);
    let call = match lent {
        PartLent::Slice => call.member("shared"),
        PartLent::Place => call.member("value"),
        PartLent::Value => call,
    }
    .tried();
    let valued = SwiftFunction {
        params,
        output: value,
        body: Some(vec![Statement::Return(Some(call))]),
        ..function.clone()
    };
    let members = [
        wrapped(Declaration::Function(placed)),
        wrapped(Declaration::Function(valued)),
        wrapped(Declaration::Function(generic)),
    ];
    Some(members)
}

/// The member generic code calls for the place of what `placed`, the member of `function` that
/// keeps it, lends of `value`'s type as `lent` says: `held` where that takes the receiver's place.
/// An index is handed its caller's location, which one that tracks none
/// drops.
fn lent_member(
    function: &SwiftFunction,
    placed: &str,
    (held, lent): (bool, PartLent),
    value: &Type,
) -> Option<SwiftFunction> {
    let mut arguments = forwarded(&function.params);
    let mut params = function.params.clone();
    if !held {
        let (param, argument) = (params.first_mut()?, arguments.first_mut()?);
        param.ty = Runtime::MutRef.ty(vec![param.ty.clone()]);
        argument.value = argument.value.clone().member("value");
    }
    let tracked = params
        .iter()
        .any(|param| param.label.as_deref() == Some("at"));
    if function.name == "index" && !tracked {
        params.push(Param {
            escaping: true,
            label: Some("at".to_owned()),
            name: CALLER.to_owned(),
            ty: Runtime::Location.ty(Vec::new()),
            inout: false,
        });
    }
    let made = Expression::TypeName(Type::Conforming)
        .member(placed)
        .call_with(arguments)
        .tried();
    let made = match lent {
        PartLent::Slice => made.member("lent"),
        PartLent::Place => made,
        PartLent::Value => fixed(made),
    };
    Some(SwiftFunction {
        name: lent_name(&function.name),
        params,
        output: Runtime::MutRef.ty(vec![value.clone()]),
        body: Some(vec![Statement::Return(Some(made))]),
        ..function.clone()
    })
}

/// The member that meets `ExtendWitness`'s `extendOne`, which is handed what drops the item where
/// Rust's default leaves it, for `adapter`, an impl's own `extend_one`, which takes the item: the
/// drop goes before the location an impl that tracks takes.
pub(super) fn dropping_overload(adapter: &Declaration) -> Option<Declaration> {
    let (function, wrapped) = declared_function(adapter)?;
    let arguments = forwarded(&function.params);
    let item = function.params.get(1)?.ty.clone();
    let mut params = function.params.clone();
    let at = params
        .iter()
        .position(|param| param.label.as_deref() == Some("at"))
        .unwrap_or(params.len());
    params.insert(
        at,
        Param {
            escaping: true,
            label: None,
            name: "dropItem".to_owned(),
            ty: Type::Named {
                path: vec!["Swift".to_owned(), "Optional".to_owned()],
                arguments: vec![Type::Function {
                    params: vec![item],
                    throws: Some(Box::new(panic_type())),
                    output: Box::new(Type::unit()),
                }],
            },
            inout: false,
        },
    );
    Some(wrapped(forwarding(
        function,
        function.name.clone(),
        params,
        arguments,
    )))
}

/// The member that meets a requirement of the runtime's protocol which takes the caller's
/// location, `at`, for `declared`, a method of an impl that does not track: it drops the location
/// and calls the method.
pub(super) fn located_overload(declared: &Declaration) -> Option<Declaration> {
    let (function, wrapped) = declared_function(declared)?;
    let arguments = forwarded(&function.params);
    let mut located = function.params.clone();
    located.push(Param {
        escaping: true,
        label: Some("at".to_owned()),
        name: CALLER.to_owned(),
        ty: Runtime::Location.ty(Vec::new()),
        inout: false,
    });
    Some(wrapped(forwarding(
        function,
        function.name.clone(),
        located,
        arguments,
    )))
}

impl SwiftCodegen<'_> {
    /// What a witness adds to `declared`, its method that meets a requirement `requirement` and
    /// tracks as `caller` says: for a method only some impl tracks, the requirement it does not
    /// declare itself and the entry a trait object calls.
    pub(crate) fn caller_members(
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
    let Some((function, wrapped)) = declared_function(declared) else {
        return Some(Vec::new());
    };
    match (requirement, caller) {
        // The protocol takes no location. Its overload calls the tracked implementation with the
        // definition location rustc's shim supplies.
        (RequirementCaller::Own, CallerKind::Tracked { definition }) => {
            let mut params = function.params.clone();
            let caller = params.pop()?;
            let mut arguments = forwarded(&params);
            arguments.push(Argument {
                label: caller.label,
                value: location_literal(source_files, definition)?,
            });
            Some(vec![wrapped(forwarding(
                function,
                function.name.clone(),
                params,
                arguments,
            ))])
        }
        (RequirementCaller::Own, CallerKind::Own)
        | (RequirementCaller::Tracked, CallerKind::Own | CallerKind::Tracked { .. }) => {
            Some(Vec::new())
        }
        // It takes the location last: the shim hands it its own definition.
        (RequirementCaller::ImplTracked, CallerKind::Tracked { definition }) => {
            let mut params = function.params.clone();
            let caller = params.pop()?;
            let mut arguments = forwarded(&params);
            arguments.push(Argument {
                label: caller.label,
                value: location_literal(source_files, definition)?,
            });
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
                escaping: true,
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
