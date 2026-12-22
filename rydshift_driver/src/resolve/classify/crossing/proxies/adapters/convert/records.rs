//! A struct or an enum of a crate's own that holds what an adapter carries across: it crosses as
//! its fields, a struct's as a tuple of them and an enum's as a `Result` of its first variant's or
//! of the rest, each converted as it crosses. The side that has the value takes it apart and the
//! other makes it again, so its destructor runs once, where the value ends.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, Ty};
use rustc_span::sym;
use rydshift_ir::island::classification::refusals::CannotCross;

use super::super::super::{path_named, printed};
use super::{CORE, Converting, Unwritten};

impl<'tcx> Converting<'_, 'tcx> {
    /// Whether code of the function's module can take a value of `record` apart and make one,
    /// as an adapter of it does.
    pub(super) fn record_reached(&self, ty: Ty<'tcx>, record: DefId) -> Result<(), Unwritten> {
        let tcx = self.tcx();
        let module = tcx.parent_module_from_def_id(self.def).to_def_id();
        let adt = tcx.adt_def(record);
        let foreign_closed = !record.is_local()
            && (adt.is_variant_list_non_exhaustive()
                || adt
                    .variants()
                    .iter()
                    .any(|variant| variant.is_field_list_non_exhaustive()));
        let hidden = adt
            .all_fields()
            .any(|field| !field.vis.is_accessible_from(module, tcx));
        if foreign_closed || hidden {
            return Err(Unwritten::Refused(CannotCross::RecordUnreached {
                ty: printed(tcx.erase_and_anonymize_regions(ty)),
            }));
        }
        Ok(())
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
