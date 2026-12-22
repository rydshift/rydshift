//! A struct or an enum of a crate's own that holds what an adapter carries across: it crosses as
//! its fields, a struct's as a tuple of them and an enum's as a `Result` of its first variant's or
//! of the rest, each converted as it crosses. The side that has the value takes it apart and the
//! other makes it again, so its destructor runs once, where the value ends.

use rustc_hir::def_id::{CRATE_DEF_ID, DefId};
use rustc_middle::ty::{self, Ty};
use rustc_span::sym;
use rydshift_ir::island::classification::refusals::{CannotCross, Unproxied};

use super::super::super::values::homes::{deeper, values_of};
use super::super::super::{clauses_written, path_named, printed};
use super::super::signature::Parameters;
use super::super::{Helper, number};
use super::{CORE, Converting, Unwritten};

/// Where a value of a record is taken apart and made again.
pub(super) enum Reached {
    /// In the function's own code, which reaches every field.
    Inline,
    /// By the helpers of the record's in the module of island values at this path, which is
    /// inside every module a field is private to.
    Helped { values: String, key: String },
}

impl<'tcx> Converting<'_, 'tcx> {
    /// Where a value of `record` is taken apart and made, as an adapter of the function does.
    pub(super) fn record_reached(
        &mut self,
        ty: Ty<'tcx>,
        record: DefId,
    ) -> Result<Reached, Unwritten> {
        let tcx = self.tcx();
        let module = tcx.parent_module_from_def_id(self.def).to_def_id();
        let adt = tcx.adt_def(record);
        let unreached = || {
            Unwritten::Refused(CannotCross::RecordUnreached {
                ty: printed(tcx.erase_and_anonymize_regions(ty)),
            })
        };
        let hidden: Vec<_> = adt
            .all_fields()
            .filter(|field| !field.vis.is_accessible_from(module, tcx))
            .filter_map(|field| match field.vis {
                ty::Visibility::Restricted(within) => Some(within),
                ty::Visibility::Public => None,
            })
            .collect();
        let Some(local) = record.as_local() else {
            let closed = adt.is_variant_list_non_exhaustive()
                || adt
                    .variants()
                    .iter()
                    .any(|variant| variant.is_field_list_non_exhaustive());
            return if closed || !hidden.is_empty() {
                Err(unreached())
            } else {
                Ok(Reached::Inline)
            };
        };
        if hidden.is_empty() {
            return Ok(Reached::Inline);
        }
        // The helpers are written inside the deepest module a field is private to, which sees
        // them all, and inside every module what the fields name is private to.
        let parameters = Parameters::of(tcx, local);
        let fields: Vec<Ty<'tcx>> = adt
            .all_fields()
            .map(|field| field.ty(tcx, parameters.arguments).skip_normalization())
            .collect();
        let home = hidden
            .iter()
            .filter_map(|within| within.as_local())
            .map(|within| within.to_local_def_id())
            .filter(|within| *within != CRATE_DEF_ID)
            .fold(
                self.resolver.home_of(fields.clone(), [record]),
                |home, within| deeper(tcx, home, Some(within)),
            )
            .ok_or_else(unreached)?;
        // The function's code names the helpers through each module around them.
        let mut around = Some(home);
        while let Some(current) = around.filter(|current| *current != CRATE_DEF_ID) {
            if !tcx.visibility(current).is_accessible_from(module, tcx) {
                return Err(unreached());
            }
            around = tcx.opt_local_parent(current);
        }
        self.resolver
            .island_values
            .borrow_mut()
            .writable(tcx, home)
            .map_err(|why| self.refused(ty, why))?;
        let key = format!("record_{:016x}", number(tcx, local));
        let code = self.record_helpers(record, &key, &parameters, &fields)?;
        self.helpers.push((
            key.clone(),
            Helper {
                program: code.clone(),
                island: code,
                home: Some(home),
                ..Helper::default()
            },
        ));
        Ok(Reached::Helped {
            values: values_of(tcx, Some(home)),
            key,
        })
    }

    /// The functions that take a value of `record` apart into its fields, as it crosses, and make
    /// one of them, over its generics.
    fn record_helpers(
        &self,
        record: DefId,
        key: &str,
        parameters: &Parameters<'tcx>,
        fields: &[Ty<'tcx>],
    ) -> Result<String, Unwritten> {
        let tcx = self.tcx();
        let bounds = clauses_written(tcx, &parameters.clauses).map_err(|what| {
            Unwritten::Refused(CannotCross::Unproxied {
                parameter: what.clone(),
                why: Box::new(Unproxied::OtherBound { bound: what }),
            })
        })?;
        let bounds = if bounds.is_empty() {
            String::new()
        } else {
            format!(" where {}", bounds.join(", "))
        };
        let generics = parameters.written();
        let ty = printed(Ty::new_adt(tcx, tcx.adt_def(record), parameters.arguments));
        let holding = printed(self.record_holding(
            Ty::new_adt(tcx, tcx.adt_def(record), parameters.arguments),
            record,
            fields,
        ));
        Ok(format!(
            "#[doc(hidden)] pub(crate) fn split_{key}{generics}(value: {ty}) -> {holding}{bounds} {{ {} }} #[doc(hidden)] pub(crate) fn join_{key}{generics}(parts: {holding}) -> {ty}{bounds} {{ {} }}",
            self.record_split(record, "value", &[]),
            self.record_joined(record, "parts", &[])
        ))
    }

    /// `value`, of `record`, taken apart by its helpers into what its fields cross as, each made
    /// by `convert` of the field.
    pub(super) fn record_split_helped(
        &self,
        record: DefId,
        reached: (&str, &str),
        value: &str,
        convert: &[String],
    ) -> String {
        let (values, key) = reached;
        let arms = self.record_arms(record, convert);
        format!("match {values}::split_{key}({value}) {{ {arms} }}")
    }

    /// A value of `record` made by its helpers of `value`, what its fields cross as, each made by
    /// `convert` of what it crosses as.
    pub(super) fn record_joined_helped(
        &self,
        record: DefId,
        reached: (&str, &str),
        value: &str,
        convert: &[String],
    ) -> String {
        let (values, key) = reached;
        let arms = self.record_arms(record, convert);
        format!("{values}::join_{key}(match {value} {{ {arms} }})")
    }

    /// The arms that convert each field of each variant of `record` as its helpers have them, a
    /// variant's fields as a tuple in the `Result` it crosses in.
    fn record_arms(&self, record: DefId, convert: &[String]) -> String {
        let adt = self.tcx().adt_def(record);
        let count = adt.variants().len();
        let mut convert = convert.iter();
        adt.variants()
            .iter()
            .enumerate()
            .map(|(index, variant)| {
                let names: Vec<String> = (0..variant.fields.len())
                    .map(|field| format!("field{field}"))
                    .collect();
                let bound: String = names.iter().map(|name| format!("{name},")).collect();
                let made: String = names
                    .iter()
                    .map(|name| {
                        let made = convert.next().map_or("value", String::as_str);
                        format!("{{ let value = {name}; {made} }},")
                    })
                    .collect();
                format!(
                    "{} => {},",
                    nested_result(index, count, &format!("({bound})")),
                    nested_result(index, count, &format!("({made})"))
                )
            })
            .collect()
    }

    /// The type a value of `record`, `ty`, crosses as, of `parts`, what each of its fields crosses
    /// as, in order.
    pub(super) fn record_holding(
        &self,
        ty: Ty<'tcx>,
        record: DefId,
        parts: &[Ty<'tcx>],
    ) -> Ty<'tcx> {
        let tcx = self.tcx();
        let mut parts = parts.iter().copied();
        let variants: Vec<Ty<'tcx>> = tcx
            .adt_def(record)
            .variants()
            .iter()
            .map(|variant| {
                let fields: Vec<Ty<'tcx>> = parts.by_ref().take(variant.fields.len()).collect();
                Ty::new_tup(tcx, &fields)
            })
            .collect();
        if !tcx.adt_def(record).is_enum() {
            return variants.first().copied().unwrap_or(ty);
        }
        let Some(result) = tcx.get_diagnostic_item(sym::Result) else {
            return ty;
        };
        let mut nested = variants.iter().rev();
        let Some(last) = nested.next() else {
            return Ty::new_tup(tcx, &[]);
        };
        nested.fold(*last, |rest, variant| {
            Ty::new_adt(
                tcx,
                tcx.adt_def(result),
                tcx.mk_args(&[(*variant).into(), rest.into()]),
            )
        })
    }

    /// `value`, of `record`, taken apart into what its fields cross as, each made by `convert` of
    /// the field.
    pub(super) fn record_split(&self, record: DefId, value: &str, convert: &[String]) -> String {
        let tcx = self.tcx();
        let adt = tcx.adt_def(record);
        let path = path_named(tcx, record);
        let mut convert = convert.iter();
        let mut converted = |names: &[String]| -> String {
            let parts: Vec<String> = names
                .iter()
                .map(|name| {
                    let made = convert.next().map_or("value", String::as_str);
                    format!("{{ let value = {name}; {made} }}")
                })
                .collect();
            format!(
                "({})",
                parts
                    .iter()
                    .map(|part| format!("{part},"))
                    .collect::<String>()
            )
        };
        // The value is read field by field and never dropped: its fields are the other side's.
        let held = format!("{CORE}::mem::ManuallyDrop::new({value})");
        if !adt.is_enum() {
            let Some(variant) = adt.variants().iter().next() else {
                return "()".to_owned();
            };
            let names: Vec<String> = variant
                .fields
                .iter()
                .map(|field| {
                    format!(
                        "unsafe {{ {CORE}::ptr::read_unaligned(&raw const (*place).{}) }}",
                        field.name
                    )
                })
                .collect();
            return format!(
                "{{ let held = {held}; let place: *const _ = &*held; {} }}",
                converted(&names)
            );
        }
        let count = adt.variants().len();
        let arms: Vec<String> = adt
            .variants()
            .iter()
            .enumerate()
            .map(|(index, variant)| {
                let bound: Vec<String> = (0..variant.fields.len())
                    .map(|field| format!("field{field}"))
                    .collect();
                let pattern: Vec<String> = variant
                    .fields
                    .iter()
                    .zip(&bound)
                    .map(|(field, name)| format!("{}: {name}", field.name))
                    .collect();
                let read: Vec<String> = bound
                    .iter()
                    .map(|name| format!("unsafe {{ {CORE}::ptr::read({name}) }}"))
                    .collect();
                format!(
                    "{path}::{} {{ {} }} => {},",
                    variant.name,
                    pattern.join(", "),
                    nested_result(index, count, &converted(&read))
                )
            })
            .collect();
        format!(
            "{{ let held = {held}; match &*held {{ {} }} }}",
            arms.join(" ")
        )
    }

    /// A value of `record` made of `value`, what its fields cross as, each made by `convert` of
    /// what it crosses as.
    pub(super) fn record_joined(&self, record: DefId, value: &str, convert: &[String]) -> String {
        let tcx = self.tcx();
        let adt = tcx.adt_def(record);
        let path = path_named(tcx, record);
        let mut convert = convert.iter();
        let mut made = |variant: &ty::VariantDef, named: &str| -> String {
            let fields: Vec<String> = variant
                .fields
                .iter()
                .enumerate()
                .map(|(index, field)| {
                    let made = convert.next().map_or("value", String::as_str);
                    format!("{}: {{ let value = {named}.{index}; {made} }}", field.name)
                })
                .collect();
            format!("{{ {} }}", fields.join(", "))
        };
        if !adt.is_enum() {
            let Some(variant) = adt.variants().iter().next() else {
                return value.to_owned();
            };
            return format!(
                "{{ let parts = {value}; {path} {} }}",
                made(variant, "parts")
            );
        }
        let count = adt.variants().len();
        let arms: Vec<String> = adt
            .variants()
            .iter()
            .enumerate()
            .map(|(index, variant)| {
                format!(
                    "{} => {path}::{} {},",
                    nested_result(index, count, "parts"),
                    variant.name,
                    made(variant, "parts")
                )
            })
            .collect();
        format!("match {value} {{ {} }}", arms.join(" "))
    }
}

/// The `Result` the variant at `index` of `count` crosses in, holding `inner`: `Ok` of the first,
/// and `Err` of the rest for each that follows, the last of them alone.
fn nested_result(index: usize, count: usize, inner: &str) -> String {
    let ok = format!("{CORE}::result::Result::Ok");
    let err = format!("{CORE}::result::Result::Err");
    let last = count.saturating_sub(1);
    let mut written = if index == last {
        inner.to_owned()
    } else {
        format!("{ok}({inner})")
    };
    for _ in 0..index {
        written = format!("{err}({written})");
    }
    written
}
