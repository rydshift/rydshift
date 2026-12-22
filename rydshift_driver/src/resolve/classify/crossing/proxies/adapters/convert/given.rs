//! The values an island function gives the program by an adapter.

use rustc_hir::def::DefKind;
use rustc_middle::ty::{Clause, GenericArg, Region, Ty};
use rydshift_ir::island::classification::refusals::CannotCross;
use rydshift_ir::island::shim::values::{AWAITED, MAPPED, MODULE, POLLED, table_path};

use super::super::super::printed;
use super::super::super::values::homes::values_of;
use super::super::super::values::{Family, family, is_values_module};
use super::super::Helper;
use super::super::delegating::{Held, delegating};
use super::super::functions::{Pointers, pointers};
use super::super::shapes::{Container, Form, FutureHolder, Holder, Way, form};
use super::bounds::{captured, future_output, object_clauses, opaque_clauses, regions, sized};
use super::records::Reached;
use super::{CORE, Converting, Crossed, STD, Side, Unwritten};

impl<'tcx> Converting<'_, 'tcx> {
    /// `value`, of `ty`, which the island gives the program.
    pub(in super::super) fn give(
        &mut self,
        ty: Ty<'tcx>,
        value: &str,
    ) -> Result<Crossed<'tcx>, Unwritten> {
        let tcx = self.tcx();
        let clauses = self.declared.clauses.clone();
        let Some(form) = form(tcx, ty, Way::Given, &clauses) else {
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
                    let crossed = self.give(part, "value")?;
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
            Form::Object { holder, object } => self.object_given(ty, holder, object, value),
            Form::SharedObject(object) => self.shared_object(ty, object, value),
            Form::Opaque(opaque) => {
                let parameter = self.next_given();
                let mut clauses = opaque_clauses(tcx, opaque, parameter);
                clauses.extend(sized(tcx, parameter));
                let crossed = self.island_value(ty, parameter, clauses, captured(tcx, opaque))?;
                Ok(Crossed {
                    made: crossed.given(value),
                    taken: value.to_owned(),
                    ty: crossed.ty,
                })
            }
            Form::Future { holder, future } => self.future_given(ty, holder, future, value),
            Form::Pointer(pointer) => {
                let Pointers {
                    key,
                    helper,
                    family,
                    bound: _,
                } = pointers(self.resolver, pointer).map_err(|why| self.refused(ty, why))?;
                let values = values_of(tcx, helper.home);
                self.helpers.push((key.clone(), helper));
                let held = self.valued(&family, &[]);
                self.families.push(family);
                Ok(Crossed {
                    ty: Ty::new_tup(tcx, &[tcx.types.u64, tcx.types.u64, held]),
                    made: format!("{values}::pointed_{key}({value})"),
                    taken: format!("{values}::given_{key}({value})"),
                })
            }
        }
    }

    pub(in super::super) fn next_given(&mut self) -> Ty<'tcx> {
        let name = format!("__RydshiftGiven{}", self.given);
        self.given = self.given.saturating_add(1);
        self.parameter(&name)
    }

    fn object_given(
        &mut self,
        ty: Ty<'tcx>,
        holder: Holder,
        object: Ty<'tcx>,
        value: &str,
    ) -> Result<Crossed<'tcx>, Unwritten> {
        let tcx = self.tcx();
        let parameter = self.next_given();
        let mut clauses = object_clauses(tcx, object, parameter);
        let direct = self.implements(ty, parameter, &clauses);
        clauses.extend(sized(tcx, parameter));
        let lifetimes = regions(ty);
        let crossed = self.island_value(ty, parameter, clauses, lifetimes)?;
        let held = if direct {
            value.to_owned()
        } else {
            let held = match holder {
                Holder::Shared => Held::Shared,
                Holder::Mutable => Held::Mutable,
                Holder::Boxed => Held::Boxed,
            };
            let (name, code, home) = delegating(self.resolver, self.def, object, held)
                .map_err(|why| self.refused(ty, why))?;
            self.helpers.push((
                name.clone(),
                Helper {
                    island: code,
                    home,
                    ..Helper::default()
                },
            ));
            format!("{}::{name}({value})", values_of(tcx, home))
        };
        let boxed = format!("{STD}::boxed::Box::new({value})");
        // A reference of an object the island holds lasts as long as the program has it, which
        // nothing but the reference says the end of.
        let taken = match holder {
            Holder::Boxed => boxed,
            Holder::Shared => format!("&*{STD}::boxed::Box::leak({boxed})"),
            Holder::Mutable => format!("{STD}::boxed::Box::leak({boxed})"),
        };
        Ok(Crossed {
            made: crossed.given(&held),
            taken: Self::typed(&self.inside(ty), &taken),
            ty: crossed.ty,
        })
    }

    fn future_given(
        &mut self,
        ty: Ty<'tcx>,
        holder: FutureHolder,
        future: Ty<'tcx>,
        value: &str,
    ) -> Result<Crossed<'tcx>, Unwritten> {
        let tcx = self.tcx();
        let output = future_output(tcx, future).ok_or(CannotCross::Async)?;
        // What the future gives is named by the island value's bounds, so the crate has to have
        // the type of it first.
        let others = std::mem::take(&mut self.later);
        let inner = self.give(output, "value")?;
        if self.later {
            return Err(Unwritten::Later);
        }
        self.later = others;
        let parameter = self.next_given();
        let Some(mut clauses) = self
            .polling
            .as_ref()
            .map(|polling| polling.bounds(parameter, inner.ty))
        else {
            return Err(Unwritten::Later);
        };
        clauses.extend(sized(tcx, parameter));
        let lifetimes = match holder {
            FutureHolder::Value => captured(tcx, future),
            FutureHolder::Boxed | FutureHolder::Pinned => regions(future),
        };
        let crossed = self.island_value(ty, parameter, clauses, lifetimes)?;
        let pinned = match holder {
            FutureHolder::Value => format!("{STD}::boxed::Box::pin({value})"),
            FutureHolder::Boxed => format!("{STD}::boxed::Box::into_pin({value})"),
            FutureHolder::Pinned => value.to_owned(),
        };
        let polled = format!("crate::{MODULE}::{POLLED}");
        let awaited = format!("crate::{MODULE}::{AWAITED}({value})");
        let mapped = |future: &str, with: &str| {
            format!(
                "crate::{MODULE}::{MAPPED}({future}, {CORE}::option::Option::Some(move |value| {with}))"
            )
        };
        let same = inner.made == "value" && inner.taken == "value";
        let (made, taken) = if same {
            (format!("{polled}({pinned})"), awaited)
        } else {
            (
                format!(
                    "{polled}({STD}::boxed::Box::pin({}))",
                    mapped(&pinned, &inner.made)
                ),
                mapped(&format!("{STD}::boxed::Box::pin({awaited})"), &inner.taken),
            )
        };
        let taken = match holder {
            FutureHolder::Value => taken,
            FutureHolder::Boxed => Self::typed(
                &self.inside(ty),
                &format!("{STD}::boxed::Box::new({taken})"),
            ),
            FutureHolder::Pinned => Self::typed(
                &self.inside(ty),
                &format!("{STD}::boxed::Box::pin({taken})"),
            ),
        };
        Ok(Crossed {
            made: crossed.given(&made),
            taken,
            ty: crossed.ty,
        })
    }

    /// The island value of `clauses`, what is known of `parameter`, which `ty` crosses as and
    /// which may hold what `lifetimes` borrow.
    pub(in super::super) fn island_value(
        &mut self,
        ty: Ty<'tcx>,
        parameter: Ty<'tcx>,
        clauses: Vec<Clause<'tcx>>,
        lifetimes: Vec<Region<'tcx>>,
    ) -> Result<IslandValue<'tcx>, Unwritten> {
        let tcx = self.tcx();
        let clauses: Vec<Clause<'tcx>> = clauses
            .into_iter()
            .map(|clause| self.polled(clause))
            .collect();
        let home = self.declared.clauses.clone();
        let mut family = family(tcx, self.def.to_def_id(), parameter, &clauses, &home)
            .map_err(|why| self.refused(ty, why))?;
        family.borrowing(lifetimes);
        self.resolver.home(&mut family).map_err(|why| {
            Unwritten::Refused(CannotCross::IslandValue {
                ty: printed(tcx.erase_and_anonymize_regions(ty)),
                why: Box::new(why),
            })
        })?;
        // The types of the program's it names are the function's own, each a proxy in the island.
        let arguments: Vec<GenericArg<'tcx>> = family
            .lifetimes
            .iter()
            .map(|lifetime| (*lifetime).into())
            .chain(family.mentioned.iter().map(|named| (*named).into()))
            .collect();
        let value = IslandValue {
            ty: self.valued(&family, &arguments),
            table: table_path(&values_of(tcx, family.home), family.root()),
            family: family.root().to_owned(),
        };
        self.families.push(family);
        Ok(value)
    }

    /// The type of the parameter's island value of `family`, where the crate has it, at
    /// `arguments`.
    fn valued(&mut self, family: &Family<'tcx>, arguments: &[GenericArg<'tcx>]) -> Ty<'tcx> {
        let tcx = self.tcx();
        let written = tcx
            .hir_crate_items(())
            .free_items()
            .map(|item| item.owner_id.def_id)
            .find(|def| {
                tcx.def_kind(*def) == DefKind::Struct
                    && is_values_module(tcx, tcx.local_parent(*def))
                    && tcx.item_name(def.to_def_id()).as_str() == family.root()
            });
        match written {
            Some(def) => {
                let arguments = tcx.mk_args(arguments);
                tcx.type_of(def)
                    .instantiate(tcx, arguments)
                    .skip_normalization()
            }
            None => {
                self.later = true;
                tcx.types.unit
            }
        }
    }
}

/// The island value a value of the island's is given as.
pub(in super::super) struct IslandValue<'tcx> {
    pub(in super::super) ty: Ty<'tcx>,
    table: String,
    family: String,
}

impl IslandValue<'_> {
    /// The name of its family.
    pub(in super::super) fn family(&self) -> &str {
        &self.family
    }

    /// `value`, of the island's, given to the program.
    fn given(&self, value: &str) -> String {
        format!("{}::given({value})", self.table)
    }
}
