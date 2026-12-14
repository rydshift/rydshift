//! The values the program gives an island function by an adapter.

use rustc_middle::ty::{self, Ty};
use rydshift_ir::island::classification::refusals::{CannotCross, UnproxiedMethod};
use rydshift_ir::island::shim::values::{AWAITED, MODULE, POLLED, POLLED_OUTPUT, POLLS};

use super::super::super::printed;
use super::super::super::values::signature::object as reference_split;
use super::super::Helper;
use super::super::delegating::{Held, delegating};
use super::super::functions::{Pointers, pointers};
use super::super::shapes::{Form, FutureHolder, Holder, Way, form};
use super::bounds::{bounded, extras, future_output, object_clauses};
use super::{Converting, Crossed, STD, Unwritten};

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
                Ok(Crossed {
                    ty: self.holding(ty, container, &types),
                    made: Self::mapped(container, value, &made),
                    taken: Self::mapped(container, value, &taken),
                })
            }
            Form::Object { holder, object } => self.object_taken(ty, holder, object, value),
            Form::Future { holder, future } => self.future_taken(ty, holder, future, value),
            Form::Pointer(pointer) => {
                let Pointers {
                    key,
                    helper,
                    family,
                    bound,
                } = pointers(self.resolver, pointer).map_err(|why| self.refused(ty, why))?;
                self.helpers.push((key.clone(), helper));
                self.families.push(family);
                let name = self.add(&bound, false);
                let parameter = self.parameter(&name);
                Ok(Crossed {
                    ty: Ty::new_tup(tcx, &[parameter, tcx.types.u64, tcx.types.u64]),
                    made: format!("crate::{MODULE}::lent_{key}({value})"),
                    taken: format!("crate::{MODULE}::pointer_{key}({value})"),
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
                    let (name, code) = delegating(self.resolver, self.def, object, Held::Boxed)
                        .map_err(|why| self.refused(ty, why))?;
                    self.helpers.push((
                        name.clone(),
                        Helper {
                            program: code,
                            ..Helper::default()
                        },
                    ));
                    format!("crate::{MODULE}::{name}({value})")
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
        if form(tcx, given, Way::Taken, &clauses) != Some(Form::Same) {
            return Err(Unwritten::Refused(CannotCross::FutureAdapts {
                ty: printed(tcx.erase_and_anonymize_regions(ty)),
            }));
        }
        let mut bound = format!(
            "crate::{MODULE}::{POLLS}<{POLLED_OUTPUT} = {}>",
            printed(self.polled(given))
        );
        for extra in extras(tcx, future) {
            bound.push_str(" + ");
            bound.push_str(&extra);
        }
        let name = self.add(&bound, false);
        let written = printed(self.polled(ty));
        let (made, taken) = if holder == FutureHolder::Pinned {
            (
                format!("{polled}({value})"),
                format!("{STD}::boxed::Box::pin({awaited})"),
            )
        } else {
            (
                format!("{polled}({STD}::boxed::Box::into_pin({value}))"),
                format!("{STD}::boxed::Box::new({awaited})"),
            )
        };
        Ok(Crossed {
            ty: self.parameter(&name),
            made,
            taken: Self::typed(&written, &taken),
        })
    }
}
