//! How the island's functions of a family take and give what crosses: a value of a slot type the
//! family names rehomed from the program's proxy, an island value by its entry, and an option, a
//! result, a `ControlFlow` or a tuple of them part by part.

use rustc_attr_ir::LangItem;
use rustc_middle::ty::{self, Ty};
use rustc_span::sym;
use rydshift_ir::island::shim::values::{support_path, wire_path};

use super::super::{MENTION_PREFIX, mention_name};
use super::Writer;
use super::naming::Valued;

impl<'tcx> Writer<'_, 'tcx> {
    /// `value`, of type `ty` as the program gave it, as the island's: each island value it holds
    /// read from the table, or `None` where an island value is in it otherwise than moved, or
    /// behind a reference at the top, alone or in a slice.
    pub(super) fn taken(
        &self,
        place: usize,
        ty: Ty<'tcx>,
        value: &str,
        top: bool,
    ) -> Option<String> {
        let wire = wire_path();
        let broke = format!("{}::host_broke(&failure)", support_path());
        if !self.holds(ty) {
            return Some(value.to_owned());
        }
        let read = |function: &str, valued: &Valued| {
            format!(
                "match unsafe {{ {wire}::island_values::{function}::<{}, {}>({value}.0) }} {{ crate::__rydshift_extern_core::result::Result::Ok(value) => value, crate::__rydshift_extern_core::result::Result::Err(failure) => {broke} }}",
                valued.table, valued.island
            )
        };
        if let Some(valued) = self.valued(place, ty) {
            return Some(format!(
                "match {wire}::island_values::take::<{}, {}>({value}.0) {{ crate::__rydshift_extern_core::result::Result::Ok(value) => value, crate::__rydshift_extern_core::result::Result::Err(failure) => {broke} }}",
                valued.table, valued.island
            ));
        }
        if let Some(index) = mention_of(ty) {
            return Some(rehomed("rehome", index, &format!("&{value}")));
        }
        if let Some((housed, function)) = self.housed(place, ty) {
            return Some(format!(
                "match {wire}::island_values::{function}::<{}, {}>({value}) {{ crate::__rydshift_extern_core::result::Result::Ok(value) => value, crate::__rydshift_extern_core::result::Result::Err(failure) => {broke} }}",
                housed.table, housed.island
            ));
        }
        match ty.kind() {
            // A box of what holds island values is a box of the island's values.
            ty::Adt(adt, arguments) if adt.is_box() => {
                let boxed =
                    self.taken(place, arguments.type_at(0), &format!("(*{value})"), false)?;
                Some(format!(
                    "crate::__rydshift_extern_std::boxed::Box::new({boxed})"
                ))
            }
            // A slice of island values is lent as the values side by side (`Gathered`).
            ty::Ref(_, held, mutability)
                if top
                    && let ty::Slice(element) = held.kind()
                    && let Some(valued) = self.valued(place, *element) =>
            {
                let (gathering, lent) = match (mutability.is_mut(), valued.frozen) {
                    (true, _) => ("Changed", "values_mut"),
                    (false, true) => ("Read", "values"),
                    (false, false) => ("Celled", "values"),
                };
                Some(format!(
                    "(match unsafe {{ {wire}::gathered::Gathered::<{}>::of::<{}>(crate::__rydshift_extern_core::iter::Iterator::map({value}.iter(), |value| value.0), {wire}::gathered::Gathering::{gathering}) }} {{ crate::__rydshift_extern_core::result::Result::Ok(gathered) => gathered, crate::__rydshift_extern_core::result::Result::Err(failure) => {broke} }}).{lent}()",
                    valued.island, valued.table
                ))
            }
            ty::Ref(_, held, mutability) if top && let Some(index) = mention_of(*held) => {
                Some(if mutability.is_mut() {
                    format!("{}.lend()", rehomed("rehome_mut", index, value))
                } else {
                    format!("&{}", rehomed("rehome_lent", index, value))
                })
            }
            ty::Ref(_, held, mutability) if top => match self.valued(place, *held) {
                Some(valued) => Some(read(
                    if mutability.is_mut() {
                        "value_mut"
                    } else {
                        "value"
                    },
                    &valued,
                )),
                // A shared tuple, option or result of them is lent as the island's values of
                // each, made for the call, which the callee cannot keep past it.
                None if !mutability.is_mut() => {
                    Some(format!("&{}", self.lent_mentions(*held, value)?))
                }
                None => None,
            },
            _ => self.compound(ty, value, &|part, inner| {
                self.taken(place, part, inner, false)
            }),
        }
    }

    /// The island value an `Rc` or an `Arc` of type `ty` holds, which the island takes as one of
    /// `dyn Valued` (`wire/island_values/housed.rs`), and the function that makes it the island
    /// value's own.
    pub(super) fn housed(&self, place: usize, ty: Ty<'tcx>) -> Option<(Valued, &'static str)> {
        let ty::Adt(adt, arguments) = ty.kind() else {
            return None;
        };
        let function = if self.tcx.is_diagnostic_item(sym::Rc, adt.did()) {
            "housed_rc"
        } else if self.tcx.is_diagnostic_item(sym::Arc, adt.did()) {
            "housed_arc"
        } else {
            return None;
        };
        Some((self.valued(place, arguments.type_at(0))?, function))
    }

    /// The type the island's half takes a value of `ty` as, where it is not the program's: an
    /// `Rc` or an `Arc` of an island value is one of `dyn Valued`.
    pub(super) fn housed_type(&self, place: usize, ty: Ty<'tcx>) -> Option<String> {
        let (_, function) = self.housed(place, ty)?;
        let pointer = if function == "housed_rc" {
            "rc::Rc"
        } else {
            "sync::Arc"
        };
        Some(format!(
            "crate::__rydshift_extern_std::{pointer}<dyn {}::island_values::Valued>",
            wire_path()
        ))
    }

    /// `value`, of type `ty` as the program is given it, made of the island's: each value of an
    /// island's type it holds given to the program as an island value, and each of a slot type
    /// the family names held by this call's slot, whose implementations' entries are `inner`.
    pub(super) fn given(
        &self,
        place: usize,
        ty: Ty<'tcx>,
        value: &str,
        inner: &[String],
    ) -> Option<String> {
        if !self.holds(ty) {
            return Some(value.to_owned());
        }
        if let Some(index) = mention_of(ty) {
            return Some(format!(
                "match {}::proxy::rehome::<{}, _>(&{value}, {}) {{ crate::__rydshift_extern_core::result::Result::Ok(value) => value, crate::__rydshift_extern_core::result::Result::Err(failure) => {}::host_broke(&failure) }}",
                wire_path(),
                mention_name(index),
                inner.get(index)?,
                support_path()
            ));
        }
        if let Some(valued) = self.valued(place, ty) {
            let entry = format!(
                "{}::island_values::give({value}, {})",
                wire_path(),
                valued.of()
            );
            return Some(valued.made(&entry));
        }
        self.compound(ty, value, &|part, made| {
            self.given(place, part, made, inner)
        })
    }

    /// What `reference`, a shared reference to a value of `ty`, refers to as the island's values
    /// of the slot types it holds, each rehomed for the call: a value of one, or a tuple, an
    /// option or a result of them, part by part. Nothing where it holds another.
    fn lent_mentions(&self, ty: Ty<'tcx>, reference: &str) -> Option<String> {
        if let Some(index) = mention_of(ty) {
            return Some(rehomed("rehome_lent", index, reference));
        }
        // Each arm of a variant that holds a part lends it; `empty` are the arms of none.
        let matched = |arms: &[(&str, Ty<'tcx>)], empty: &str| -> Option<String> {
            let arms = arms
                .iter()
                .map(|(variant, part)| {
                    let lent = self.lent_mentions(*part, "value")?;
                    Some(format!("{variant}(value) => {variant}({lent}), "))
                })
                .collect::<Option<String>>()?;
            Some(format!("match {reference} {{ {arms}{empty}}}"))
        };
        match ty.kind() {
            ty::Tuple(fields) => {
                let parts = fields
                    .iter()
                    .enumerate()
                    .map(|(index, field)| {
                        self.lent_mentions(field, &format!("&({reference}).{index}"))
                    })
                    .collect::<Option<Vec<String>>>()?;
                Some(format!(
                    "({})",
                    parts
                        .iter()
                        .map(|part| format!("{part}, "))
                        .collect::<String>()
                ))
            }
            ty::Adt(adt, arguments) if self.tcx.is_diagnostic_item(sym::Option, adt.did()) => {
                matched(
                    &[(
                        "crate::__rydshift_extern_core::option::Option::Some",
                        arguments.type_at(0),
                    )],
                    "crate::__rydshift_extern_core::option::Option::None => crate::__rydshift_extern_core::option::Option::None, ",
                )
            }
            ty::Adt(adt, arguments) if self.tcx.is_diagnostic_item(sym::Result, adt.did()) => {
                matched(
                    &[
                        (
                            "crate::__rydshift_extern_core::result::Result::Ok",
                            arguments.type_at(0),
                        ),
                        (
                            "crate::__rydshift_extern_core::result::Result::Err",
                            arguments.type_at(1),
                        ),
                    ],
                    "",
                )
            }
            _ => None,
        }
    }

    /// `value` of an option, a result, a `Poll`, a `ControlFlow` or a tuple, each part of it made
    /// by `part`.
    fn compound(
        &self,
        ty: Ty<'tcx>,
        value: &str,
        part: &dyn Fn(Ty<'tcx>, &str) -> Option<String>,
    ) -> Option<String> {
        match ty.kind() {
            ty::Adt(adt, arguments) if self.tcx.is_diagnostic_item(sym::Option, adt.did()) => {
                let inner = part(arguments.type_at(0), "value")?;
                Some(format!(
                    "match {value} {{ crate::__rydshift_extern_core::option::Option::Some(value) => crate::__rydshift_extern_core::option::Option::Some({inner}), crate::__rydshift_extern_core::option::Option::None => crate::__rydshift_extern_core::option::Option::None }}"
                ))
            }
            ty::Adt(adt, arguments) if self.tcx.is_diagnostic_item(sym::Result, adt.did()) => {
                let ok = part(arguments.type_at(0), "value")?;
                let error = part(arguments.type_at(1), "value")?;
                Some(format!(
                    "match {value} {{ crate::__rydshift_extern_core::result::Result::Ok(value) => crate::__rydshift_extern_core::result::Result::Ok({ok}), crate::__rydshift_extern_core::result::Result::Err(value) => crate::__rydshift_extern_core::result::Result::Err({error}) }}"
                ))
            }
            ty::Adt(adt, arguments) if self.tcx.is_lang_item(adt.did(), LangItem::Poll) => {
                let ready = part(arguments.type_at(0), "value")?;
                Some(format!(
                    "match {value} {{ crate::__rydshift_extern_core::task::Poll::Ready(value) => crate::__rydshift_extern_core::task::Poll::Ready({ready}), crate::__rydshift_extern_core::task::Poll::Pending => crate::__rydshift_extern_core::task::Poll::Pending }}"
                ))
            }
            ty::Adt(adt, arguments) if self.tcx.is_diagnostic_item(sym::ControlFlow, adt.did()) => {
                let broken = part(arguments.type_at(0), "value")?;
                let continued = part(arguments.type_at(1), "value")?;
                Some(format!(
                    "match {value} {{ crate::__rydshift_extern_core::ops::ControlFlow::Continue(value) => crate::__rydshift_extern_core::ops::ControlFlow::Continue({continued}), crate::__rydshift_extern_core::ops::ControlFlow::Break(value) => crate::__rydshift_extern_core::ops::ControlFlow::Break({broken}) }}"
                ))
            }
            ty::Tuple(fields) => {
                let names: Vec<String> = (0..fields.len())
                    .map(|index| format!("part{index}"))
                    .collect();
                let made = fields
                    .iter()
                    .zip(&names)
                    .map(|(field, name)| part(field, name))
                    .collect::<Option<Vec<_>>>()?;
                Some(format!(
                    "{{ let ({},) = {value}; ({},) }}",
                    names.join(", "),
                    made.join(", ")
                ))
            }
            _ => None,
        }
    }
}

/// A value of a slot type the family names, at `index`, as the island's type takes it: held by
/// the call that gave the island value, from `proxy`, a reference to the program's proxy, moved or
/// lent as `through`, a function of `wire::proxy`, does.
fn rehomed(through: &str, index: usize, proxy: &str) -> String {
    format!(
        "match {}::proxy::{through}::<_, {}>({proxy}, types[{index}]) {{ crate::__rydshift_extern_core::result::Result::Ok(value) => value, crate::__rydshift_extern_core::result::Result::Err(failure) => {}::host_broke(&failure) }}",
        wire_path(),
        mention_name(index),
        support_path()
    )
}

/// The place of the slot type `ty` is among those its family names, where it is one: a type
/// parameter of an island function of the family's methods named for it.
pub(super) fn mention_of(ty: Ty<'_>) -> Option<usize> {
    match ty.kind() {
        ty::Param(parameter) => parameter
            .name
            .as_str()
            .strip_prefix(MENTION_PREFIX)?
            .parse()
            .ok(),
        _ => None,
    }
}
