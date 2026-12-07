//! Clauses as a `where` clause of a proxy or an island value writes them.

use rustc_attr_ir::LangItem;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::print::PrintTraitRefExt;
use rustc_middle::ty::{self, GenericParamDefKind, Ty, TyCtxt};

use super::{bound_lifetimes_named, path_named, printed};

/// A clause as a `where` clause writes it: a trait's bound, to which a projection of the trait
/// adds its constraint, or any other.
enum Written {
    Bound {
        subject: String,
        path: String,
        constraints: Vec<String>,
    },
    Other(String),
}

/// `path`, a trait's path, with `constraint` among its arguments.
fn constrained(path: &str, constraint: &str) -> String {
    match path.strip_suffix('>') {
        Some(open) => format!("{open}, {constraint}>"),
        None => format!("{path}<{constraint}>"),
    }
}

/// Each clause of `clauses` as a `where` clause writes it: a projection as a constraint of its
/// trait's bound, and a function trait's bound with the output its projection fixes, as its
/// parenthesized form writes them; or, where one cannot be written, the clause. A projection
/// joins the bound of its trait, which rustc keeps apart from it where they are written apart.
pub(super) fn clauses_written<'tcx>(
    tcx: TyCtxt<'tcx>,
    clauses: &[ty::Clause<'tcx>],
) -> Result<Vec<String>, String> {
    // The output each function trait's projection fixes, by the self type and the inputs.
    let mut outputs = Vec::new();
    for clause in clauses {
        if let Some((_, predicate)) = bound_named(tcx, *clause)
            && let ty::ClauseKind::Projection(projection) = predicate
            && function_trait(tcx, projection.projection_term.trait_def_id(tcx))
        {
            let arguments = projection.projection_term.args;
            let term = projection.term.as_type().ok_or_else(|| printed(*clause))?;
            outputs.push((arguments.type_at(0), arguments.type_at(1), term));
        }
    }
    let mut written: Vec<Written> = Vec::new();
    let mut projections = Vec::new();
    for clause in clauses {
        let refused = || printed(*clause);
        let (bound, predicate) = bound_named(tcx, *clause).ok_or_else(refused)?;
        let binder = if bound.is_empty() {
            String::new()
        } else {
            format!("for<{}> ", bound.join(", "))
        };
        match predicate {
            ty::ClauseKind::Trait(trait_predicate)
                if function_trait(tcx, trait_predicate.def_id()) =>
            {
                let self_ty = trait_predicate.self_ty();
                let inputs = trait_predicate.trait_ref.args.type_at(1);
                let ty::Tuple(parts) = inputs.kind() else {
                    return Err(refused());
                };
                let output = outputs
                    .iter()
                    .find(|(owner, handed, _)| *owner == self_ty && *handed == inputs)
                    .map(|(_, _, output)| *output)
                    .ok_or_else(refused)?;
                let parts: Vec<String> = parts.iter().map(printed).collect();
                written.push(Written::Other(format!(
                    "{binder}{}: {}({}) -> {}",
                    printed(self_ty),
                    path_named(tcx, trait_predicate.def_id()),
                    parts.join(", "),
                    printed(output)
                )));
            }
            ty::ClauseKind::Trait(trait_predicate)
                if trait_predicate.polarity == ty::ClausePolarity::Positive =>
            {
                written.push(Written::Bound {
                    subject: format!("{binder}{}", printed(trait_predicate.self_ty())),
                    path: printed(trait_predicate.trait_ref.print_only_trait_path()),
                    constraints: Vec::new(),
                });
            }
            ty::ClauseKind::Projection(projection) => projections.push((binder, projection)),
            ty::ClauseKind::Trait(_)
            | ty::ClauseKind::RegionOutlives(_)
            | ty::ClauseKind::TypeOutlives(_)
            | ty::ClauseKind::ConstArgHasType(..)
            | ty::ClauseKind::WellFormed(_)
            | ty::ClauseKind::ConstEvaluatable(_)
            | ty::ClauseKind::HostEffect(_)
            | ty::ClauseKind::UnstableFeature(_) => written.push(Written::Other(printed(*clause))),
        }
    }
    for (binder, projection) in projections {
        let refused = || printed(projection);
        let ty::AliasTermKind::ProjectionTy { def_id: associated } =
            projection.projection_term.kind
        else {
            return Err(refused());
        };
        let (trait_ref, own) = projection.projection_term.trait_ref_and_own_args(tcx);
        // A function trait's output is written with its bound.
        if function_trait(tcx, trait_ref.def_id) {
            continue;
        }
        let term = projection.term.as_type().ok_or_else(refused)?;
        let own: Vec<String> = own.iter().map(printed).collect();
        let own = if own.is_empty() {
            String::new()
        } else {
            format!("<{}>", own.join(", "))
        };
        let constraint = format!("{}{own} = {}", tcx.item_name(associated), printed(term));
        let subject = format!("{binder}{}", printed(trait_ref.self_ty()));
        let path = printed(trait_ref.print_only_trait_path());
        let joined = written.iter_mut().find_map(|entry| match entry {
            Written::Bound {
                subject: bounded,
                path: bound,
                constraints,
            } if *bounded == subject && *bound == path => Some(constraints),
            Written::Bound { .. } | Written::Other(_) => None,
        });
        match joined {
            Some(constraints) => constraints.push(constraint),
            None => written.push(Written::Bound {
                subject,
                path,
                constraints: vec![constraint],
            }),
        }
    }
    Ok(written
        .into_iter()
        .map(|entry| match entry {
            Written::Bound {
                subject,
                path,
                constraints,
            } => {
                let path = constraints
                    .iter()
                    .fold(path, |path, constraint| constrained(&path, constraint));
                format!("{subject}: {path}")
            }
            Written::Other(text) => text,
        })
        .collect())
}

/// Whether `def` is a function trait, which a bound writes parenthesized.
pub(super) fn function_trait(tcx: TyCtxt<'_>, def: DefId) -> bool {
    tcx.is_fn_trait(def) || tcx.async_fn_trait_kind_from_def_id(def).is_some()
}

/// `clause` with each lifetime it binds named, and those names, or nothing where it binds a
/// type or a constant, which no `for<>` writes.
fn bound_named<'tcx>(
    tcx: TyCtxt<'tcx>,
    clause: ty::Clause<'tcx>,
) -> Option<(Vec<String>, ty::ClauseKind<'tcx>)> {
    bound_lifetimes_named(tcx, clause.kind())
}

/// An `impl Trait` in an argument's place, as a method that declares one is implemented with
/// one: by its name, the `impl` type its bounds make.
pub(super) struct ImplArguments(Vec<(String, String)>);

impl ImplArguments {
    /// `text`, a type or a clause written, with each `impl Trait` in an argument's place written
    /// by its bounds: parenthesized within another type, where a `+` would bind otherwise.
    pub(super) fn written(&self, text: &str) -> String {
        self.0
            .iter()
            .fold(text.to_owned(), |text, (name, written)| {
                if text == *name {
                    written.clone()
                } else {
                    text.replace(name.as_str(), &format!("({written})"))
                }
            })
    }
}

/// The `impl Trait`s in an argument's place among `own`, the arguments of `method`'s own
/// parameters, each written by its bounds among `clauses`; and the clauses left, which a `where`
/// clause writes. One that `clauses` do not require to be sized is `?Sized`.
pub(super) fn impl_arguments<'tcx>(
    tcx: TyCtxt<'tcx>,
    method: DefId,
    own: &[ty::GenericArg<'tcx>],
    clauses: Vec<ty::Clause<'tcx>>,
) -> Result<(ImplArguments, Vec<ty::Clause<'tcx>>), String> {
    let synthetic: Vec<Ty<'tcx>> = tcx
        .generics_of(method)
        .own_params
        .iter()
        .zip(own)
        .filter(|(parameter, _)| {
            matches!(
                parameter.kind,
                GenericParamDefKind::Type {
                    synthetic: true,
                    ..
                }
            )
        })
        .filter_map(|(_, argument)| argument.as_type())
        .collect();
    let mut left = clauses;
    let mut written = Vec::new();
    for parameter in synthetic {
        let (own_clauses, rest): (Vec<ty::Clause<'tcx>>, Vec<ty::Clause<'tcx>>) = left
            .into_iter()
            .partition(|clause| subject(*clause) == Some(parameter));
        left = rest;
        let sizing = |clause: &ty::Clause<'tcx>| {
            clause.as_trait_clause().is_some_and(|predicate| {
                [LangItem::Sized, LangItem::MetaSized, LangItem::PointeeSized]
                    .into_iter()
                    .any(|item| tcx.is_lang_item(predicate.def_id(), item))
            })
        };
        let sized = own_clauses.iter().any(|clause| {
            clause
                .as_trait_clause()
                .is_some_and(|predicate| tcx.is_lang_item(predicate.def_id(), LangItem::Sized))
        });
        let bounded: Vec<ty::Clause<'tcx>> = own_clauses
            .into_iter()
            .filter(|clause| !sizing(clause))
            .collect();
        let name = printed(parameter);
        let prefix = format!("{name}: ");
        let mut bounds: Vec<String> = Vec::new();
        if !sized {
            bounds.push("?crate::__rydshift_extern_core::marker::Sized".to_owned());
        }
        for clause in clauses_written(tcx, &bounded)? {
            if !clause.contains(&prefix) {
                return Err(clause);
            }
            bounds.push(clause.replacen(&prefix, "", 1));
        }
        if bounds.is_empty() {
            bounds.push("crate::__rydshift_extern_core::marker::Sized".to_owned());
        }
        written.push((name, format!("impl {}", bounds.join(" + "))));
    }
    Ok((ImplArguments(written), left))
}

/// The type `clause` bounds, where it is a trait's bound or a projection's.
fn subject<'tcx>(clause: ty::Clause<'tcx>) -> Option<Ty<'tcx>> {
    match clause.kind().skip_binder() {
        ty::ClauseKind::Trait(predicate) => Some(predicate.self_ty()),
        ty::ClauseKind::Projection(predicate) => Some(predicate.projection_term.self_ty()),
        ty::ClauseKind::RegionOutlives(_)
        | ty::ClauseKind::TypeOutlives(_)
        | ty::ClauseKind::ConstArgHasType(..)
        | ty::ClauseKind::WellFormed(_)
        | ty::ClauseKind::ConstEvaluatable(_)
        | ty::ClauseKind::HostEffect(_)
        | ty::ClauseKind::UnstableFeature(_) => None,
    }
}
