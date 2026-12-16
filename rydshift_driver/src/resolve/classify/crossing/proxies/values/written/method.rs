//! A method of an island value's impl, and the island function the driver writes for it.

use rydshift_ir::island::classification::proxies::Arguments;
use rydshift_ir::island::shim::values::{ALLOC, RENEW};

use super::super::signature::Signature;
use super::super::{Family, mention_name};
use super::{Reference, ValueReceiver, at_root, lifetime_name, value_type};

/// A method of an island value's impl, and the island function it calls.
pub(super) fn method(
    family: &Family<'_>,
    name: &str,
    function: &str,
    node: usize,
    receiver: ValueReceiver,
    answers_reference: Option<(Reference, String)>,
    signature: &Signature<'_>,
    visibility: &str,
) -> (String, String) {
    let generics = if signature.generics.is_empty() {
        String::new()
    } else {
        format!("<{}>", signature.generics.join(", "))
    };
    let where_clause = if signature.where_clause.is_empty() {
        String::new()
    } else {
        format!(" where {}", signature.where_clause.join(", "))
    };
    let unsafety = if signature.unsafety { "unsafe " } else { "" };
    let mut inputs: Vec<String> = signature.inputs.clone();
    let entry = match receiver {
        ValueReceiver::Typed | ValueReceiver::Passed => None,
        ValueReceiver::Shared | ValueReceiver::Mutable => Some("self.0"),
        ValueReceiver::Moved => Some("entry"),
    };
    // A receiver that crosses as an argument is the island function's first.
    let passed_receiver = receiver == ValueReceiver::Passed && !inputs.is_empty();
    let offset = usize::from(passed_receiver);
    // The receiver is written with its type, so that the lifetimes of its reference stay
    // bound by the method's signature as the trait's are; a function trait's, whose lifetime
    // is its own, as `self` alone, which is all the rust-call ABI takes for one.
    let mut function_inputs: Vec<String> = signature.function_inputs.clone();
    let receiver_text = match entry {
        None if passed_receiver => Some(format!("self: {}", inputs.remove(0))),
        Some(_) if !inputs.is_empty() => {
            function_inputs.remove(0);
            let typed = inputs.remove(0);
            Some(match (signature.arguments, receiver) {
                (Arguments::Tupled, ValueReceiver::Shared) => "&self".to_owned(),
                (Arguments::Tupled, ValueReceiver::Mutable) => "&mut self".to_owned(),
                (Arguments::Tupled, ValueReceiver::Moved) => "self".to_owned(),
                (Arguments::Tupled, ValueReceiver::Typed | ValueReceiver::Passed)
                | (
                    Arguments::Separate,
                    ValueReceiver::Typed
                    | ValueReceiver::Shared
                    | ValueReceiver::Mutable
                    | ValueReceiver::Moved
                    | ValueReceiver::Passed,
                ) => format!("self: {typed}"),
            })
        }
        Some(_) | None => None,
    };
    let parameters: Vec<String> = inputs
        .iter()
        .enumerate()
        .map(|(index, ty)| format!("argument{}: {ty}", index + offset))
        .collect();
    // The island function takes each argument of a tuple of them on its own.
    let arguments: Vec<String> = (0..function_inputs.len())
        .map(|index| format!("argument{index}"))
        .collect();
    let apart = |call: String| match &signature.tupled {
        Some(pattern) => format!("{{ let {pattern} = argument0; {call} }}"),
        None => call,
    };
    let mut method_parameters: Vec<String> = receiver_text.into_iter().collect();
    method_parameters.extend(parameters.iter().cloned());
    let mut function_parameters: Vec<String> =
        entry.map(|_| "entry: u64".to_owned()).into_iter().collect();
    function_parameters.extend(
        function_inputs
            .iter()
            .enumerate()
            .map(|(index, ty)| format!("argument{index}: {ty}")),
    );
    let mut passed: Vec<String> = entry.map(str::to_owned).into_iter().collect();
    passed.extend(arguments.iter().cloned());
    // The family's slot types come first, then the method's own, then each trait object's
    // parameter, which is the object's type.
    let mentioned: Vec<String> = (0..family.mentioned.len()).map(mention_name).collect();
    let turbofish = match &signature.turbofish {
        Some(names) if !names.is_empty() || !mentioned.is_empty() => {
            let objects = signature.object_generics.iter().map(|_| "_".to_owned());
            let named: Vec<String> = mentioned
                .iter()
                .cloned()
                .chain(names.iter().cloned())
                .chain(objects)
                .collect();
            format!("::<{}>", named.join(", "))
        }
        None if !mentioned.is_empty() => format!("::<{}>", mentioned.join(", ")),
        Some(_) | None => String::new(),
    };
    let call = apart(format!("{function}{turbofish}({})", passed.join(", ")));
    let call = if signature.unsafety {
        format!("unsafe {{ {call} }}")
    } else {
        call
    };
    let (function_output, body) = match answers_reference {
        // The island answers whether the reference is to the receiver, and the entry of what it
        // refers to where it is not, which the program holds for as long as the reference.
        // The island says it is the receiver only where it refers to a value of the receiver's
        // type at the receiver's address, which is the receiver.
        Some((answered, constructor)) => {
            let same = match receiver {
                ValueReceiver::Shared if answered.node == node && !answered.mutable => "self",
                ValueReceiver::Mutable if answered.node == node => "self",
                ValueReceiver::Typed
                | ValueReceiver::Shared
                | ValueReceiver::Mutable
                | ValueReceiver::Moved
                | ValueReceiver::Passed => "crate::__rydshift_extern_core::unreachable!()",
            };
            (
                "(bool, u64)".to_owned(),
                format!(
                    "let (same, entry) = {call}; if same {{ {same} }} else {{ {alloc}::boxed::Box::leak({alloc}::boxed::Box::new({constructor})) }}",
                    alloc = at_root(ALLOC),
                ),
            )
        }
        None => (signature.output.clone(), call),
    };
    let is_copied = |node: usize| family.nodes.get(node).is_some_and(|node| node.copied);
    // What is changed of a copy is that copy's alone: it takes an entry of its own first.
    let mut renewed = String::new();
    let renew = at_root(RENEW);
    if receiver == ValueReceiver::Mutable && is_copied(node) {
        renewed.push_str(&format!("self.0 = {renew}(self.0); "));
    }
    for (index, ty) in inputs.iter().enumerate() {
        let is_changed = ty.strip_prefix('&').is_some_and(|referred| {
            let (_, held) = referred.split_once("mut ").unwrap_or_default();
            referred.contains("mut ")
                && (0..family.nodes.len())
                    .any(|node| is_copied(node) && held == value_type(family, node))
        });
        if is_changed {
            let index = index + offset;
            renewed.push_str(&format!("argument{index}.0 = {renew}(argument{index}.0); "));
        }
    }
    if passed_receiver {
        renewed.insert_str(0, "let argument0 = self; ");
    }
    let body = if receiver == ValueReceiver::Moved && !is_copied(node) {
        format!("let entry = self.0; crate::__rydshift_extern_core::mem::forget(self); {body}")
    } else if receiver == ValueReceiver::Moved {
        format!("let entry = self.0; {body}")
    } else {
        format!("{renewed}{body}")
    };
    // A function trait's method takes its arguments as one tuple, which the island function
    // takes as it is.
    let abi = match signature.arguments {
        Arguments::Separate => "",
        Arguments::Tupled => "extern \"rust-call\" ",
    };
    let method_text = format!(
        "{unsafety}{abi}fn {name}{generics}({}) -> {}{where_clause} {{ {body} }} ",
        method_parameters.join(", "),
        signature.output
    );
    // The family's lifetimes come first and are early bound, as the island's proxies of the
    // function take them.
    // Every lifetime is declared before the slot types and the method's own types.
    let lifetimes: Vec<String> = (0..family.lifetimes.len()).map(lifetime_name).collect();
    let (own_lifetimes, own_types): (Vec<&String>, Vec<&String>) = signature
        .generics
        .iter()
        .partition(|generic| generic.starts_with('\''));
    let mut function_generics = lifetimes.clone();
    function_generics.extend(signature.bound.iter().cloned());
    function_generics.extend(own_lifetimes.into_iter().cloned());
    function_generics.extend(mentioned.iter().cloned());
    function_generics.extend(own_types.into_iter().cloned());
    function_generics.extend(signature.object_generics.iter().cloned());
    let function_generics = if function_generics.is_empty() {
        String::new()
    } else {
        format!("<{}>", function_generics.join(", "))
    };
    let mut function_where: Vec<String> = lifetimes
        .iter()
        .map(|lifetime| format!("{lifetime}: {lifetime}"))
        .collect();
    function_where.extend(signature.where_clause.iter().cloned());
    function_where.extend(signature.mention_where.iter().cloned());
    let function_where = if function_where.is_empty() {
        String::new()
    } else {
        format!(" where {}", function_where.join(", "))
    };
    let unused: Vec<String> = entry
        .map(|_| "entry".to_owned())
        .into_iter()
        .chain(arguments)
        .collect();
    let function_text = format!(
        "#[doc(hidden)] {visibility} {unsafety}fn {function}{function_generics}({}) -> {function_output}{function_where} {{ let _ = ({}); crate::__rydshift_extern_core::unreachable!() }} ",
        function_parameters.join(", "),
        unused
            .iter()
            .map(|name| format!("{name}, "))
            .collect::<String>()
    );
    (method_text, function_text)
}
