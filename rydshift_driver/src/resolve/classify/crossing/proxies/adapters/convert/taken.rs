//! The values the program gives an island function by an adapter.

use rustc_middle::ty::{self, Ty};
use rydshift_ir::island::classification::refusals::{CannotCross, UnproxiedMethod};
use rydshift_ir::island::shim::values::{AWAITED, MAPPED, MODULE, POLLED, POLLED_OUTPUT, POLLS};

use super::super::super::printed;
use super::super::super::values::homes::values_of;
use super::super::super::values::signature::object as reference_split;
use super::super::Helper;
use super::super::delegating::{Held, delegating};
use super::super::functions::{Pointers, pointers};
use super::super::shapes::{Container, Form, FutureHolder, Holder, Way, form};
use super::bounds::{bounded, extras, future_output, object_clauses};
use super::records::Reached;
use super::{CORE, Converting, Crossed, STD, Side, Unwritten};

impl<'tcx> Converting<'_, 'tcx> {
    /// `value`, of `ty`, which the program gives the island.
    pub(in super::super) fn take(
        &mut self,
        ty: Ty<'tcx>,
        value: &str,
    ) -> Result<Crossed<'tcx>, Unwritten> {
        let tcx = self.tcx();
        let clauses = self.declared.clauses.clone();
        let Some(form) = form(tcx, ty, Way::Taken, &clauses) else {
            return Err(Unwritten::Refused(CannotCross::Async));
        };
        match form {
            Form::Same => Ok(Crossed {
                ty: self.polled(ty),
                made: value.to_owned(),
                taken: value.to_owned(),
            }),
            Form::Each(container, parts) => {
                let mut types = Vec::new();
                let mut made = Vec::new();
                let mut taken = Vec::new();
                for part in parts {
                    let crossed = self.take(part, "value")?;
                    types.push(crossed.ty);
                    made.push(crossed.made);
                    taken.push(crossed.taken);
                }
                let reached = match container {
                    Container::Record(record) => self.record_reached(ty, record)?,
                    Container::Option
                    | Container::Result
                    | Container::ControlFlow
                    | Container::Boxed
                    | Container::Vector
                    | Container::Array
                    | Container::Tuple => Reached::Inline,
                };
                Ok(Crossed {
                    ty: self.holding(ty, container, &types),
                    made: self.mapped((container, &reached), Side::Made, value, &made),
                    taken: self.mapped((container, &reached), Side::Taken, value, &taken),
                })
            }
            Form::Object { holder, object } => self.object_taken(ty, holder, object, value),
            Form::SharedObject(object) => self.shared_object(ty, object, value),
            Form::Future { holder, future } => self.future_taken(ty, holder, future, value),
            Form::Pointer(pointer) => {
                let Pointers {
                    key,
                    helper,
                    family,
                    bound,
                } = pointers(self.resolver, pointer).map_err(|why| self.refused(ty, why))?;
                let values = values_of(tcx, helper.home);
                self.helpers.push((key.clone(), helper));
                self.families.push(family);
                let name = self.add(&bound, false);
                let parameter = self.parameter(&name);
                Ok(Crossed {
                    ty: Ty::new_tup(tcx, &[parameter, tcx.types.u64, tcx.types.u64]),
                    made: format!("{values}::lent_{key}({value})"),
                    taken: format!("{values}::pointer_{key}({value})"),
                })
            }
            Form::Opaque(_) => Err(Unwritten::Refused(CannotCross::Async)),
        }
    }

    fn object_taken(
        &mut self,
        ty: Ty<'tcx>,
        holder: Holder,
        object: Ty<'tcx>,
        value: &str,
    ) -> Result<Crossed<'tcx>, Unwritten> {
        let tcx = self.tcx();
        let unreadable = |this: &Self| {
            this.refused(
                ty,
                UnproxiedMethod::Unreadable {
                    what: printed(object),
                },
            )
        };
        let polled = self.polled(ty);
        match (holder, polled.kind()) {
            (Holder::Shared | Holder::Mutable, ty::Ref(region, _, mutability)) => {
                let (_, bound) =
                    reference_split(&printed(polled)).ok_or_else(|| unreadable(self))?;
                let name = self.add(&bound, true);
                let parameter = self.parameter(&name);
                Ok(Crossed {
                    ty: Ty::new_ref(tcx, *region, parameter, *mutability),
                    made: value.to_owned(),
                    taken: Self::typed(&printed(polled), value),
                })
            }
            _ => {
                let bound =
                    bounded(&printed(self.polled(object))).ok_or_else(|| unreadable(self))?;
                let parameter = self.parameter("__RydshiftHeld");
                let clauses = object_clauses(tcx, object, parameter);
                let made = if self.implements(ty, parameter, &clauses) {
                    value.to_owned()
                } else {
                    let (name, code, home) =
                        delegating(self.resolver, self.def, object, Held::Boxed)
                            .map_err(|why| self.refused(ty, why))?;
                    self.helpers.push((
                        name.clone(),
                        Helper {
                            program: code,
                            home,
                            ..Helper::default()
                        },
                    ));
                    format!("{}::{name}({value})", values_of(tcx, home))
                };
                let name = self.add(&bound, false);
                Ok(Crossed {
                    ty: self.parameter(&name),
                    made,
                    taken: Self::typed(
                        &printed(polled),
                        &format!("{STD}::boxed::Box::new({value})"),
                    ),
                })
            }
        }
    }

    fn future_taken(
        &mut self,
        ty: Ty<'tcx>,
        holder: FutureHolder,
        future: Ty<'tcx>,
        value: &str,
    ) -> Result<Crossed<'tcx>, Unwritten> {
        let tcx = self.tcx();
        if self.polling.is_none() {
            return Err(Unwritten::Later);
        }
        let polled = format!("crate::{MODULE}::{POLLED}");
        let awaited = format!("crate::{MODULE}::{AWAITED}({value})");
        if holder == FutureHolder::Value {
            return Ok(Crossed {
                ty,
                made: format!("{polled}({STD}::boxed::Box::pin({value}))"),
                taken: awaited,
            });
        }
        let given = future_output(tcx, future).ok_or(CannotCross::Async)?;
        let clauses = self.declared.clauses.clone();
        // What the future answers crosses as the adapter takes any value: the program's future is
        // mapped to answer it as it crosses, and the island's to make it again.
        let inner = match form(tcx, given, Way::Taken, &clauses) {
            Some(Form::Same) => None,
            Some(_) => Some(self.take(given, "value").map_err(|refused| match refused {
                Unwritten::Later => Unwritten::Later,
                Unwritten::Refused(_) => Unwritten::Refused(CannotCross::FutureAdapts {
                    ty: printed(tcx.erase_and_anonymize_regions(ty)),
                }),
            })?),
            None => {
                return Err(Unwritten::Refused(CannotCross::FutureAdapts {
                    ty: printed(tcx.erase_and_anonymize_regions(ty)),
                }));
            }
        };
        let answered = inner.as_ref().map_or(given, |inner| inner.ty);
        let mut bound = format!(
            "crate::{MODULE}::{POLLS}<{POLLED_OUTPUT} = {}>",
            printed(self.polled(answered))
        );
        for extra in extras(tcx, future) {
            bound.push_str(" + ");
            bound.push_str(&extra);
        }
        let name = self.add(&bound, false);
        let written = printed(self.polled(ty));
        let pinned = if holder == FutureHolder::Pinned {
            value.to_owned()
        } else {
            format!("{STD}::boxed::Box::into_pin({value})")
        };
        let (pinned, awaited) = match &inner {
            None => (pinned, awaited),
            Some(inner) => {
                let mapped = |future: &str, with: &str| {
                    format!(
                        "crate::{MODULE}::{MAPPED}({future}, {CORE}::option::Option::Some(move |value| {with}))"
                    )
                };
                (
                    format!("{STD}::boxed::Box::pin({})", mapped(&pinned, &inner.made)),
                    mapped(&format!("{STD}::boxed::Box::pin({awaited})"), &inner.taken),
                )
            }
        };
        let made = format!("{polled}({pinned})");
        let taken = if holder == FutureHolder::Pinned {
            format!("{STD}::boxed::Box::pin({awaited})")
        } else {
            format!("{STD}::boxed::Box::new({awaited})")
        };
        Ok(Crossed {
            ty: self.parameter(&name),
            made,
            taken: Self::typed(&written, &taken),
        })
    }
}
