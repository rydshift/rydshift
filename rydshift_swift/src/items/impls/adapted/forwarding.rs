//! The member that meets a requirement for an impl's method generic other than it: it hands the
//! method the requirement's witnesses and glue in the places the method takes them.

use rydshift_ir::generics::TraitRef;
use rydshift_ir::item::{CallerKind, Code, Function, Impl};
use rydshift_ir::types::tried::standard_projections;

use super::Met;
use super::alike::renamed_alike;
use super::forms::{requirement_renamed, types_renamed};
use crate::SwiftCodegen;
use crate::body::locations::{CALLER, location_literal};
use crate::drops::projected::names::projected_drop_parameter;
use crate::generics::witness_parameter;
use crate::items::recast::{erased_form, erased_leaf, recast};
use crate::runtime::Runtime;
use crate::swift::{Argument, Declaration, Expression, Param, Statement, Type as SwiftType};

impl SwiftCodegen<'_> {
    /// The members that meet `met` for `function` of `implementation`, declared as `declared`:
    /// none where the method takes the requirement's witnesses itself.
    pub(super) fn met_members(
        &self,
        implementation: &Impl,
        function: &Function,
        declared: &Declaration,
        met: Met,
    ) -> Option<Vec<Declaration>> {
        let Some((implemented, isolated)) = callee(declared) else {
            return Some(Vec::new());
        };
        let mut implemented = std::borrow::Cow::Borrowed(implemented);
        let Code::Body { params, .. } = &function.code else {
            return Some(Vec::new());
        };
        let Declaration::Function(required) = &met.requirement else {
            return Some(Vec::new());
        };
        // Which of the requirement's witnesses each of the method's witnesses is.
        let offset = implementation.generics.bounds.len();
        let mut handed = Vec::new();
        let mut glues = Vec::new();
        let mut bridges = Vec::new();
        // Each witness of the method's own bounds, beside the requirement's.
        let mut witnesses = Vec::new();
        for (position, bound) in function.generics.bounds.iter().enumerate() {
            let own_name = witness_parameter(offset.saturating_add(position)).to_lowercase();
            if !implemented
                .params
                .iter()
                .any(|param| param.name == own_name)
            {
                continue;
            }
            // A bound the trait's method does not declare is one a bound it declares implies, as
            // a supertrait of it: its witness is that bound's witness of the supertrait.
            let (declared_position, implied) = match declared_bound(&met.bounds, bound) {
                Some(position) => (position, None),
                None => {
                    let Some((position, witness)) = self.implied_bound(&met, bound) else {
                        self.error_unplaced(
                            "rydshift: a bound of an impl's method that its trait's method does not declare",
                        );
                        return None;
                    };
                    (position, Some(witness))
                }
            };
            let required = witness_parameter(met.offset.saturating_add(declared_position));
            if let Some(witness) = implied {
                bridges.push((own_name.clone(), witness));
            }
            // The glue of what the bound gives is the requirement's of the same bound.
            for (associated, occurrence) in self.bound_given(bound, &function.generics.projections)
            {
                let own_glue = projected_drop_parameter(
                    offset.saturating_add(position),
                    associated,
                    occurrence,
                );
                if implemented
                    .params
                    .iter()
                    .any(|param| param.name == own_glue)
                {
                    glues.push((
                        own_glue,
                        projected_drop_parameter(
                            met.offset.saturating_add(declared_position),
                            associated,
                            occurrence,
                        ),
                    ));
                }
            }
            if met.bridged
                && let Some(bridge) = self.bridge(
                    bound,
                    &required,
                    &function.output,
                    self.symbol_span(function.symbol),
                )
            {
                bridges.push((own_name.clone(), bridge?));
            }
            witnesses.push((
                witness_parameter(offset.saturating_add(position)),
                required.clone(),
            ));
            handed.push((own_name, required.to_lowercase()));
        }
        glues.extend(
            met.glues
                .iter()
                .filter(|(own, required)| {
                    own != required && implemented.params.iter().any(|param| param.name == *own)
                })
                .cloned(),
        );
        let required_witnesses: Vec<&str> = required
            .params
            .iter()
            .filter(|param| param.name.starts_with("witness"))
            .map(|param| param.name.as_str())
            .collect();
        let same = handed.len() == required_witnesses.len()
            && handed
                .iter()
                .zip(&required_witnesses)
                .all(|((_, required_name), name)| required_name == name)
            && (met.located || caller_label(&required.params) == caller_label(&implemented.params));
        // A value of an associated type generic over parameters of its own is `Any` where the
        // requirement takes or gives it, and of the impl's type where the method does; and a
        // `&mut` of a type the impl makes an object or a slice the requirement's `MutRef`.
        let written = || {
            (
                required
                    .params
                    .iter()
                    .map(|param| param.ty.clone())
                    .collect(),
                required.output.clone(),
            )
        };
        let (mut wanted, mut wanted_output): (Vec<SwiftType>, SwiftType) = met
            .forms
            .as_ref()
            .map_or_else(written, |forms| forms.renamed(&[]));
        let erasing = erased_form(&wanted_output, &implemented.output)
            || wanted
                .iter()
                .zip(&implemented.params)
                .zip(&required.params)
                .any(|((form, own), given)| {
                    !lent_to_place(given, own) && erased_form(form, &own.ty)
                });
        // The method meets the requirement itself where it takes the same witnesses and glue in
        // the same places, whatever it names them.
        let placed_alike = |own: &str, wanted: &str| {
            implemented
                .params
                .iter()
                .position(|param| param.name == own)
                == required
                    .params
                    .iter()
                    .position(|param| param.name == wanted)
        };
        if !erasing
            && bridges.is_empty()
            && (same && glues.iter().all(|(own, wanted)| placed_alike(own, wanted))
                || renamed_alike(
                    required,
                    &implemented,
                    &self.swift_type(&implementation.self_ty, None)?,
                ))
        {
            return Some(Vec::new());
        }
        handed.extend(glues);
        // The requirement's member takes the method's name, and the shim's keeps its own.
        let mut requirement = met.requirement;
        let mut shim = met.shim;
        // A member that names the types it converts names its own generics apart from the
        // witness's, which they would shadow, and each of the method's as the one in its place.
        if erasing
            && let Some(forms) = &met.forms
            && let Declaration::Function(required) = &requirement
        {
            let names: Vec<(String, String)> = required
                .generics
                .iter()
                .map(|generic| (generic.name.clone(), format!("Lent{}", generic.name)))
                .collect();
            let own: Vec<(String, String)> = forms
                .generics
                .iter()
                .chain(&witnesses)
                .map(|(own, required)| (own.clone(), format!("Lent{required}")))
                .collect();
            requirement = requirement_renamed(requirement, &names);
            shim = shim.map(|shim| requirement_renamed(shim, &names));
            for (_, bridge) in &mut bridges {
                *bridge = bridge.renamed(&names);
            }
            (wanted, wanted_output) = forms.renamed(&own);
            implemented = std::borrow::Cow::Owned(types_renamed(implemented.into_owned(), &own));
        }
        if let Declaration::Function(adapter) = &mut requirement {
            adapter.name.clone_from(&implemented.name);
        }
        std::iter::once(requirement)
            .chain(shim)
            .map(|adapter| {
                let adapter = self.forwarding_adapter(
                    adapter,
                    &implemented,
                    Forwarded {
                        values: params.len(),
                        wanted: (&wanted, &wanted_output),
                        handed: &handed,
                        bridges: &bridges,
                        bitcast: met.bridged,
                    },
                    function.caller,
                )?;
                // A call that names the impl's witness means the method itself.
                let adapter = match adapter {
                    Declaration::Function(adapter) if erasing => Declaration::Disfavored(adapter),
                    adapter => adapter,
                };
                Some(if isolated {
                    Declaration::MainActor(Box::new(adapter))
                } else {
                    adapter
                })
            })
            .collect()
    }

    /// The position among `met`'s bounds of the one that implies `bound`, a supertrait of it on
    /// the same type, and the witness that bound's requirement holds of `bound`.
    fn implied_bound(&self, met: &Met, bound: &TraitRef) -> Option<(usize, SwiftType)> {
        let bound = bound.map_types(standard_projections);
        met.bounds
            .iter()
            .enumerate()
            .find_map(|(position, declared)| {
                let witness =
                    SwiftType::named(&witness_parameter(met.offset.saturating_add(position)), &[]);
                self.user_supertrait_witness(
                    &declared.map_types(standard_projections),
                    &bound,
                    witness,
                    &mut Vec::new(),
                )
                .map(|found| (position, found))
            })
    }

    /// `adapter`, a requirement, with the body that calls `implemented`: its first `values`
    /// parameters are the requirement's, each witness of `handed` the requirement's it names,
    /// and the rest the requirement's of the same name, or, for the caller's location it does
    /// not take, the definition Rust's shim hands.
    fn forwarding_adapter(
        &self,
        adapter: Declaration,
        implemented: &crate::swift::Function,
        forwarded: Forwarded<'_>,
        caller: CallerKind,
    ) -> Option<Declaration> {
        let Forwarded {
            values,
            wanted: (wanted, wanted_output),
            handed,
            bridges,
            bitcast,
        } = forwarded;
        let Declaration::Function(mut adapter) = adapter else {
            return None;
        };
        let mut arguments = Vec::new();
        // A place the requirement takes as `Any` is held as the method's type while the call
        // runs, and written back however it ends.
        let mut placed = Vec::new();
        for (position, param) in implemented.params.iter().enumerate() {
            let given = if position < values {
                adapter.params.get(position)
            } else if let Some((_, required_name)) =
                handed.iter().find(|(own_name, _)| *own_name == param.name)
            {
                adapter
                    .params
                    .iter()
                    .find(|given| given.name == *required_name)
            } else {
                adapter.params.iter().find(|given| given.name == param.name)
            };
            // The form the requirement holds the value in.
            let form = given.map(|given| {
                wanted
                    .get(position)
                    .filter(|_| position < values)
                    .unwrap_or(&given.ty)
                    .clone()
            });
            let bridge = bridges.iter().find(|(own_name, _)| *own_name == param.name);
            let value = match (given.zip(form), caller) {
                (Some(_), _) if let Some((_, bridge)) = bridge => {
                    Expression::Metatype(bridge.clone())
                }
                (Some((given, form)), _)
                    if !lent_to_place(given, param) && erased_form(&form, &param.ty) =>
                {
                    let given_value = Expression::name(&given.name);
                    let Some(read) = recast(given_value.clone(), &form, &param.ty, &erased_leaf)
                    else {
                        self.error_unplaced(
                            "rydshift: a value an impl's method takes of another form than its requirement's",
                        );
                        return None;
                    };
                    if given.inout {
                        let held = format!("held{position}");
                        let Some(written) =
                            recast(Expression::name(&held), &param.ty, &form, &erased_leaf)
                        else {
                            self.error_unplaced(
                                "rydshift: a value an impl's method takes of another form than its requirement's",
                            );
                            return None;
                        };
                        placed.push(Statement::Var {
                            name: held.clone(),
                            ty: Some(param.ty.clone()),
                            value: Some(read),
                        });
                        placed.push(Statement::Defer(vec![Statement::Assign {
                            target: given_value,
                            value: written,
                        }]));
                        Expression::InOut(Box::new(Expression::name(&held)))
                    } else {
                        read
                    }
                }
                (Some((given, _)), _) => passed(given),
                (None, CallerKind::Tracked { definition }) if param.name == CALLER => {
                    let literal = location_literal(&self.context.krate.source_files, definition);
                    if literal.is_none() {
                        self.error_unplaced("rydshift: a panic location names no source file");
                    }
                    literal?
                }
                (None, CallerKind::Own | CallerKind::Tracked { .. }) => {
                    self.error_unplaced(
                        "rydshift: an impl's method takes what its trait's requirement does not hand",
                    );
                    return None;
                }
            };
            arguments.push(Argument {
                label: param.label.clone(),
                value,
            });
        }
        let call = Expression::TypeName(SwiftType::Conforming)
            .member(&implemented.name)
            .call_with(arguments)
            .tried();
        // What the impl gives at its concrete types is the requirement's, as Rust's types say.
        let call = if bitcast {
            Expression::path("Swift", &["unsafeBitCast"]).call_with(vec![
                Argument::unlabelled(call),
                Argument {
                    label: Some("to".to_owned()),
                    value: Expression::Metatype(adapter.output.clone()),
                },
            ])
        } else {
            call
        };
        // What the method gives at the impl's type is held as that first, so the call is the
        // method's and not the member's own, which gives it as `Any`, and then made the
        // requirement's.
        if erased_form(wanted_output, &implemented.output) {
            let Some(given) = recast(
                Expression::name("given"),
                &implemented.output,
                wanted_output,
                &erased_leaf,
            ) else {
                self.error_unplaced(
                    "rydshift: a value an impl's method gives of another form than its requirement's",
                );
                return None;
            };
            placed.push(Statement::Let {
                name: "given".to_owned(),
                ty: Some(implemented.output.clone()),
                value: Some(call),
            });
            placed.push(Statement::Return(Some(given)));
            adapter.body = Some(placed);
            return Some(Declaration::Function(adapter));
        }
        placed.push(Statement::Return(Some(call)));
        adapter.body = Some(placed);
        Some(Declaration::Function(adapter))
    }
}

/// How a member calls the method it meets a requirement through: its first `values` parameters
/// the requirement's, which holds them and what it gives as `wanted` says, each witness of `handed` the requirement's it names, those of `bridges` the
/// bridges that read the requirement's at the impl's types, and what it gives cast to the
/// requirement's where `bitcast` says.
struct Forwarded<'a> {
    values: usize,
    wanted: (&'a [SwiftType], &'a SwiftType),
    handed: &'a [(String, String)],
    bridges: &'a [(String, SwiftType)],
    bitcast: bool,
}

/// The position among `declared`, a method's bounds as its trait declares them at an impl, of
/// the one `bound`, a bound of the impl's method, is: the same trait of the same type, or the
/// only one of that trait of that type, which the impl writes at the types its trait's
/// associated types are.
fn declared_bound(declared: &[TraitRef], bound: &TraitRef) -> Option<usize> {
    // The impl's bounds name what the standard library's impls of `Try` give its types.
    let declared: Vec<TraitRef> = declared
        .iter()
        .map(|declared| declared.map_types(standard_projections))
        .collect();
    let bound = &bound.map_types(standard_projections);
    if let Some(position) = declared.iter().position(|declared| declared == bound) {
        return Some(position);
    }
    let mut alike = declared.iter().enumerate().filter(|(_, declared)| {
        declared.trait_id == bound.trait_id && declared.self_ty == bound.self_ty
    });
    let (position, _) = alike.next()?;
    alike.next().is_none().then_some(position)
}

/// The function `declared` is, and whether it runs on the main actor.
fn callee(declared: &Declaration) -> Option<(&crate::swift::Function, bool)> {
    if let Declaration::Function(function) = declared {
        return Some((function, false));
    }
    if let Declaration::MainActor(inner) = declared
        && let Declaration::Function(function) = &**inner
    {
        return Some((function, true));
    }
    None
}

/// The label of the caller's location among `params`, where they take it.
fn caller_label(params: &[Param]) -> Option<Option<&str>> {
    params
        .iter()
        .find(|param| param.name == CALLER)
        .map(|param| param.label.as_deref())
}

/// Whether the requirement takes as `given` the runtime's reference to what the method takes the
/// place of as `own`: the impl's member that takes the reference is called with it as it is.
fn lent_to_place(given: &Param, own: &Param) -> bool {
    own.inout && !given.inout && given.ty == Runtime::MutRef.ty(vec![own.ty.clone()])
}

/// What a call hands for `param`: the parameter itself, or its place where it is `inout`.
fn passed(param: &Param) -> Expression {
    let value = Expression::name(&param.name);
    if param.inout {
        Expression::InOut(Box::new(value))
    } else {
        value
    }
}
