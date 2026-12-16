//! The island function of each method of an island value, its signature, and the function of
//! the table that it calls.

use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::print::PrintTraitRefExt;
use rustc_middle::ty::{self, Ty};
use rydshift_ir::island::shim::values::{MODULE, support_path, wire_path};
use rydshift_ir::island::shim::{proxies_path, slot_types};

use super::super::super::methods::{split_binder, split_tuple};
use super::super::super::slots::slots;
use super::super::super::{clauses, printed};
use super::super::written::{ValueFunction, ValueReceiver};
use super::super::{MENTION_PREFIX, mention_name};
use super::{VALUE, Writer};
use crate::resolve::Resolver;
use recast::recast;

mod recast;

/// What an island function of an island value's method is named by: itself, the module its
/// signature and its table's function are written in, and the field of the table that holds
/// that function.
pub(super) struct Named<'names> {
    pub(super) function: &'names str,
    pub(super) module: &'names str,
    pub(super) field: &'names str,
}

/// The item `parameter`, a type parameter of the island function `def`, yields where it is an
/// iterator of the program's island values (`Extend::extend`'s `T: IntoIterator<Item = A>`, of a
/// sibling `A`): the table hands the method the iterator mapped to the island's values, which
/// the proxy, yielding the program's, is not.
fn iterated_island_values<'tcx>(
    writer: &Writer<'_, 'tcx>,
    def: LocalDefId,
    parameter: ty::ParamTy,
) -> Option<Ty<'tcx>> {
    let tcx = writer.tcx;
    clauses(tcx, def.to_def_id()).find_map(|clause| {
        let projection = clause.as_projection_clause()?.skip_binder();
        let associated = projection.def_id();
        let iterated = [rustc_span::sym::IntoIterator, rustc_span::sym::Iterator]
            .into_iter()
            .any(|name| tcx.is_diagnostic_item(name, tcx.parent(associated)));
        let item = projection.term.as_type()?;
        let island_valued = item
            .walk()
            .filter_map(|part| part.as_type())
            .any(|part| writer.valued(0, part).is_some());
        (iterated
            && tcx.item_name(associated) == rustc_span::sym::Item
            && projection.projection_term.self_ty()
                == Ty::new_param(tcx, parameter.index, parameter.name)
            && island_valued)
            .then_some(item)
    })
}

/// How a proxy of the method's own type parameter is named: at the family's slot types, as the
/// table calls the method, or at the island function's own, as it takes and answers it.
#[derive(Clone, Copy)]
enum Naming {
    Mentions,
    Own,
}

/// The signature, the table's function and the island function of an island function.
pub(super) fn function_items<'tcx>(
    resolver: &Resolver<'tcx>,
    writer: &Writer<'_, 'tcx>,
    def: LocalDefId,
    named: &Named<'_>,
    value_function: &ValueFunction<'tcx>,
) -> Result<String, String> {
    let Named {
        function,
        module,
        field,
    } = *named;
    let tcx = resolver.tcx;
    let place = value_function.node;
    let found = slots(tcx, def, None).map_err(|reason| {
        format!("rydshift: the island function of an island value's method has no proxies, as {reason}; this is a bug in rydshift")
    })?;
    let symbol = resolver.symbol_of(def.to_def_id()).ok_or_else(|| {
        "rydshift: the island function of an island value's method has no symbol; this is a bug in rydshift".to_owned()
    })?;
    let proxies = proxies_path(
        &format!("crate::{MODULE}"),
        &format!("island_{}", symbol.index),
    );
    let with_proxies =
        |text: &str| text.replace("__RydshiftProxy", &format!("{proxies}::__RydshiftProxy"));
    let sig = tcx.fn_sig(def).instantiate_identity().skip_normalization();
    let whole = sig.map_bound(|sig| Ty::new_tup(tcx, sig.inputs_and_output));
    let (late, written) = split_binder(&found.written(tcx, whole));
    let mut types: Vec<String> = split_tuple(&written)
        .iter()
        .map(|ty| with_proxies(ty))
        .collect();
    let output = types.pop().unwrap_or_else(|| "()".to_owned());
    let early = found.lifetime_names();
    let family_count = writer.family.lifetimes.len();
    let (family_lifetimes, own_early) = early.split_at(family_count.min(early.len()));
    let mut higher: Vec<String> = own_early.to_vec();
    higher.extend(late.iter().cloned());
    let unsafety = if sig.safety().is_safe() {
        ""
    } else {
        "unsafe "
    };
    let erased = tcx.instantiate_bound_regions_with_erased(sig);
    let inputs = erased.inputs();
    let parameters: Vec<String> = types
        .iter()
        .enumerate()
        .map(|(index, ty)| format!("argument{index}: {ty}"))
        .collect();
    let arguments: Vec<String> = (0..types.len())
        .map(|index| format!("argument{index}"))
        .collect();
    // A lifetime only the answer names is the receiver's, which the table reads from its entry:
    // a function pointer cannot bind it, so its signature answers for as long as the program
    // reads the answer, which it does before the entry can go.
    let (bound, unbound): (Vec<String>, Vec<String>) = higher
        .iter()
        .cloned()
        .partition(|lifetime| types.iter().any(|input| names_lifetime(input, lifetime)));
    let signature_output = unbound.iter().fold(output.clone(), |text, lifetime| {
        with_lifetime(&text, lifetime, "'static")
    });
    let for_all = if bound.is_empty() {
        String::new()
    } else {
        format!("for<{}> ", bound.join(", "))
    };
    let family_generics = if family_lifetimes.is_empty() {
        String::new()
    } else {
        format!("<{}>", family_lifetimes.join(", "))
    };
    let mut table_generics: Vec<String> = family_lifetimes.to_vec();
    table_generics.extend(higher.iter().cloned());
    table_generics.push(VALUE.to_owned());
    // The slot types the family names: the island's types of the call that gave the island
    // value, whose implementations' entries the table holds.
    let count = writer.family.mentioned.len();
    let mentioned: Vec<String> = (0..count).map(mention_name).collect();
    table_generics.extend(
        writer
            .naming
            .mentioned
            .iter()
            .chain(&writer.naming.siblings)
            .cloned(),
    );
    let (types_input, types_parameter) = if count == 0 {
        (Vec::new(), Vec::new())
    } else {
        (
            vec![format!("[u64; {count}]")],
            vec![format!("types: [u64; {count}]")],
        )
    };
    // This call's slot of each, which what is given back of it is held by.
    let generics_of = tcx.generics_of(def);
    let inner = mentioned
        .iter()
        .map(|name| {
            let parameter = generics_of.own_params.iter().find(|parameter| parameter.name.as_str() == name)?;
            let ty = Ty::new_param(tcx, parameter.index, parameter.name);
            found.place(tcx, ty).map(|slot| slot_types(&proxies, slot))
        })
        .collect::<Option<Vec<String>>>()
        .ok_or_else(|| {
            "rydshift: an island value's method names a slot's type its island function has no slot of; this is a bug in rydshift".to_owned()
        })?;
    let mut island_generics: Vec<String> = early.clone();
    island_generics.extend(late.iter().cloned());
    let island_generics = if island_generics.is_empty() {
        String::new()
    } else {
        format!("<{}>", island_generics.join(", "))
    };
    let wire = wire_path();
    let broke = format!("{}::host_broke(&failure)", support_path());
    let table_type = writer.table_type(place);
    // The receiver, read from the table, and each other argument as the island's.
    let has_entry = value_function.receiver != ValueReceiver::Typed;
    let held = writer.relative(
        place,
        writer
            .family
            .nodes
            .get(place)
            .map_or(tcx.types.unit, |node| node.ty),
    );
    let mut body = String::new();
    // What the method keeps of what it is handed may borrow for the family's lifetimes, which
    // are the call's that gave the island value: that call's frame keeps it.
    if !writer.family.lifetimes.is_empty() {
        body.push_str(&format!(
            "let _within = {wire}::island_values::within(\"{}\"); ",
            writer.name(place)
        ));
    }
    // Each value the program hands this call of a slot type of the family is held in the slot of
    // the call that gave the island value, whose methods the island value's types call.
    for (index, slot) in inner.iter().enumerate() {
        body.push_str(&format!(
            "if let crate::__rydshift_extern_core::result::Result::Err(failure) = {wire}::proxy::alias({slot}, types[{index}]) {{ {broke} }} "
        ));
    }
    // The proxy of each of the method's own type parameters, generic over the family's slot
    // types where it names any: at the island value's in the call, and as the island function
    // names it, at its own.
    let at_mentions = |proxy: String| -> String {
        if count == 0 {
            return proxy;
        }
        let named = mentioned.join(", ");
        match proxy.strip_suffix('>') {
            Some(open) => format!("{open}, {named}>"),
            None => format!("{proxy}<{named}>"),
        }
    };
    let own_proxy = |index: u32, at: Naming| -> Option<String> {
        if count == 0 {
            return None;
        }
        let parameter = generics_of.own_params.iter().find(|parameter| {
            parameter.index == index
                && matches!(parameter.kind, ty::GenericParamDefKind::Type { .. })
                && !parameter.name.as_str().starts_with(MENTION_PREFIX)
        })?;
        let proxy = with_proxies(
            &found.proxy(found.place(tcx, Ty::new_param(tcx, parameter.index, parameter.name))?),
        );
        Some(match at {
            Naming::Mentions => at_mentions(proxy),
            Naming::Own => proxy,
        })
    };
    let mut passed = Vec::new();
    let read = |function: &str| {
        format!(
            "let receiver = match unsafe {{ {wire}::island_values::{function}::<{table_type}, {held}>(argument0) }} {{ crate::__rydshift_extern_core::result::Result::Ok(value) => value, crate::__rydshift_extern_core::result::Result::Err(failure) => {broke} }}; "
        )
    };
    match value_function.receiver {
        ValueReceiver::Typed => {}
        ValueReceiver::Shared => body.push_str(&read("value")),
        ValueReceiver::Mutable => body.push_str(&read("value_mut")),
        ValueReceiver::Moved => body.push_str(&format!(
            "let receiver = match {wire}::island_values::take::<{table_type}, {held}>(argument0) {{ crate::__rydshift_extern_core::result::Result::Ok(value) => value, crate::__rydshift_extern_core::result::Result::Err(failure) => {broke} }}; "
        )),
    }
    if has_entry {
        passed.push("receiver".to_owned());
    }
    let skipped = usize::from(has_entry);
    // Each of the method's own type parameters handed as an iterator of island values read back.
    let mut mapped = Vec::new();
    for (index, ty) in inputs.iter().enumerate().skip(skipped) {
        if let ty::Param(parameter) = ty.kind()
            && let Some(item) = iterated_island_values(writer, def, *parameter)
        {
            let item = writer
                .taken(place, item, "item", false)
                .ok_or_else(|| format!("rydshift: an island value's method takes `{}`, which holds an island value the island cannot read back; this is a bug in rydshift", printed(*ty)))?;
            passed.push(format!(
                "crate::__rydshift_extern_core::iter::Iterator::map(crate::__rydshift_extern_core::iter::IntoIterator::into_iter(argument{index}), |item| {item})"
            ));
            mapped.push(parameter.name);
            continue;
        }
        let taken = writer
            .taken(place, *ty, &format!("argument{index}"), true)
            .ok_or_else(|| format!("rydshift: an island value's method takes `{}`, which holds an island value the island cannot read back; this is a bug in rydshift", printed(*ty)))?;
        passed.push(
            recast(tcx, *ty, &taken, &|index| {
                own_proxy(index, Naming::Mentions)
            })?
            .unwrap_or(taken),
        );
    }
    // A function trait's method takes its arguments as one tuple, which the island function
    // takes one by one.
    let method_arguments = ty::GenericArgs::identity_for_item(tcx, value_function.method)
        .rebase_onto(
            tcx,
            value_function.trait_ref.def_id,
            value_function.trait_ref.args,
        );
    let method_sig = tcx
        .fn_sig(value_function.method)
        .instantiate(tcx, method_arguments)
        .skip_normalization();
    if method_sig.abi() == rustc_abi::ExternAbi::RustCall {
        let tuple = method_sig
            .skip_binder()
            .inputs()
            .last()
            .copied()
            .unwrap_or(tcx.types.unit);
        let mut taken = passed.split_off(skipped).into_iter();
        let tupled = retupled(tuple, &mut taken).ok_or_else(|| {
            "rydshift: an island value's method takes fewer arguments than its tuple holds; this is a bug in rydshift".to_owned()
        })?;
        passed.push(tupled);
    }
    // Each type parameter of the method's own is the proxy of the slot of its place, past the
    // slot types the family names, which the island function declares first.
    let own: Vec<&ty::GenericParamDef> = tcx
        .generics_of(value_function.method)
        .own_params
        .iter()
        .filter(|parameter| matches!(parameter.kind, ty::GenericParamDefKind::Type { .. }))
        .collect();
    let synthetic = own.iter().any(|parameter| {
        matches!(
            parameter.kind,
            ty::GenericParamDefKind::Type {
                synthetic: true,
                ..
            }
        )
    });
    // A parameter a bound fixes has no slot, and is called at what it is fixed to.
    let proxies_of: Vec<String> = own
        .iter()
        .map(|parameter| {
            if mapped.contains(&parameter.name) {
                return "_".to_owned();
            }
            let declared = generics_of
                .own_params
                .iter()
                .find(|declared| {
                    declared.name == parameter.name
                        && !declared.name.as_str().starts_with(MENTION_PREFIX)
                })
                .map(|declared| Ty::new_param(tcx, declared.index, declared.name));
            match declared.map(|ty| (ty, found.place(tcx, ty))) {
                Some((_, Some(place))) => at_mentions(with_proxies(&found.proxy(place))),
                Some((ty, None)) => with_proxies(&found.written(tcx, ty)),
                None => "_".to_owned(),
            }
        })
        .collect();
    let turbofish = if own.is_empty() || synthetic {
        String::new()
    } else {
        format!("::<{}>", proxies_of.join(", "))
    };
    let trait_path = writer.relative(place, value_function.trait_ref.print_only_trait_path());
    let call = format!(
        "<{VALUE} as {trait_path}>::{}{turbofish}({})",
        tcx.item_name(value_function.method),
        passed.join(", ")
    );
    let call = if unsafety.is_empty() {
        call
    } else {
        format!("unsafe {{ {call} }}")
    };
    let answer = match value_function.answers_reference {
        Some(reference) => {
            let answered = writer.own_valued(place, reference.node);
            let same = if reference.node == place
                && matches!(value_function.receiver, ValueReceiver::Shared | ValueReceiver::Mutable)
            {
                body.push_str("let address: *const () = crate::__rydshift_extern_core::ptr::from_ref(&*receiver).cast(); ");
                "crate::__rydshift_extern_core::ptr::addr_eq(answer, address)"
            } else {
                "false"
            };
            let lend = if reference.mutable { "lend_mut" } else { "lend" };
            format!(
                "let answer = {call}; if {same} {{ (true, 0) }} else {{ let lent = {wire}::island_values::{lend}(answer, {}); let entry = lent.entry(); crate::__rydshift_extern_core::mem::forget(lent); (false, entry) }}",
                answered.of()
            )
        }
        None => writer
            .given(place, erased.output(), &recast(tcx, erased.output(), &call, &|index| own_proxy(index, Naming::Own))?.unwrap_or(call), &inner)
            .ok_or_else(|| format!("rydshift: an island value's method answers `{}`, which holds an island value the island cannot give; this is a bug in rydshift", printed(erased.output())))?,
    };
    // What borrows the receiver is read at its own lifetime, which is the answer's.
    let answer = if unbound.is_empty() {
        answer
    } else {
        format!(
            "let answer = {{ {answer} }}; unsafe {{ crate::__rydshift_extern_core::mem::transmute::<_, {output}>(answer) }}"
        )
    };
    let entry = if has_entry {
        "crate::__rydshift_extern_core::result::Result::Ok(argument0)".to_owned()
    } else {
        format!("{wire}::island_values::current(\"{}\")", writer.name(place))
    };
    let bounds: Vec<String> = writer
        .bounds(place)
        .into_iter()
        .chain(
            mentioned
                .iter()
                .map(|name| format!("{name}: {wire}::proxy::Proxy")),
        )
        .collect();
    let where_clause = if bounds.is_empty() {
        String::new()
    } else {
        format!(" where {}", bounds.join(", "))
    };
    let signature_inputs: Vec<String> = types.iter().cloned().chain(types_input).collect();
    let table_parameters: Vec<String> = parameters.iter().cloned().chain(types_parameter).collect();
    let mut table_arguments = arguments.clone();
    if count > 0 {
        table_arguments.push("table.types".to_owned());
    }
    Ok(format!(
        "#[doc(hidden)] pub mod {module} {{ use super::*; \
         pub type Signature{family_generics} = {for_all}{unsafety}fn({signature_inputs}) -> {signature_output}; \
         pub {unsafety}fn table<{table_generics}>({table_parameters}) -> {output}{where_clause} {{ {body}{answer} }} }} \
         #[doc(hidden)] pub {unsafety}fn {function}{island_generics}({parameters}) -> {output} {{ let table: {table_type} = match {entry}.and_then({wire}::island_values::table) {{ crate::__rydshift_extern_core::result::Result::Ok(table) => table, crate::__rydshift_extern_core::result::Result::Err(failure) => {broke} }}; {call_table} }} ",
        signature_inputs = signature_inputs.join(", "),
        table_parameters = table_parameters.join(", "),
        table_generics = table_generics.join(", "),
        parameters = parameters.join(", "),
        call_table = {
            let called = format!("(table.{field})({})", table_arguments.join(", "));
            if unsafety.is_empty() {
                called
            } else {
                format!("unsafe {{ {called} }}")
            }
        },
    ))
}

/// Whether `text`, a type as written, names the lifetime `lifetime`.
fn names_lifetime(text: &str, lifetime: &str) -> bool {
    with_lifetime(text, lifetime, "") != text
}

/// `text`, a type as written, with each mention of the lifetime `from` written as `to`.
fn with_lifetime(text: &str, from: &str, to: &str) -> String {
    let mut written = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(from) {
        let (before, found) = rest.split_at(at);
        let after = found.get(from.len()..).unwrap_or_default();
        let whole = !after
            .chars()
            .next()
            .is_some_and(|next| next.is_alphanumeric() || next == '_');
        written.push_str(before);
        written.push_str(if whole { to } else { from });
        rest = after;
    }
    written.push_str(rest);
    written
}

/// The tuple `tuple` of a function trait's arguments, built of the island function's arguments
/// `taken`, in order.
fn retupled(tuple: Ty<'_>, taken: &mut impl Iterator<Item = String>) -> Option<String> {
    let ty::Tuple(fields) = tuple.kind() else {
        return taken.next();
    };
    let parts = fields
        .iter()
        .map(|field| retupled(field, taken))
        .collect::<Option<Vec<String>>>()?;
    Some(format!(
        "({})",
        parts
            .iter()
            .map(|part| format!("{part}, "))
            .collect::<String>()
    ))
}

#[cfg(test)]
mod tests {
    use super::{names_lifetime, with_lifetime};

    #[test]
    fn a_lifetime_is_found_and_written_as_a_whole_name() {
        let text = "core::option::Option<&'__rydshift0 (dyn Error + 'static)>";
        assert!(names_lifetime(text, "'__rydshift0"));
        assert!(!names_lifetime(text, "'__rydshift"));
        assert_eq!(
            with_lifetime(text, "'__rydshift0", "'static"),
            "core::option::Option<&'static (dyn Error + 'static)>"
        );
        assert_eq!(with_lifetime("&'b Ref<'bc>", "'b", "'a"), "&'a Ref<'bc>");
    }
}
