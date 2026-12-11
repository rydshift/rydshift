//! The specification of a target rustc lacks, made of one it has: a WebAssembly target whose
//! memory is addressed by 64 bits, made of the 32-bit target of the same system. Its atomics are
//! as wide as those of the target the crate was analysed for, which the island's support
//! implements behind a lock where the machine has none.

use rustc_session::config::Sysroot;
use rustc_target::json::ToJson;
use rustc_target::spec::{Target, TargetTuple};
use rydshift_ir::backend::IslandTarget;
use serde_json::Value;

/// The width of a pointer the driver widens a WebAssembly target to.
const WIDENED: u32 = 64;

/// What rustc says of the target `triple`.
pub(in crate::driver) fn known(triple: &str) -> Result<Target, String> {
    let sysroot = Sysroot::new(None).default;
    Target::search(&TargetTuple::from_tuple(triple), &sysroot, true)
        .map(|(known, _)| known)
        .map_err(|error| {
            format!("rydshift: rustc does not know the island's target `{triple}`: {error}")
        })
}

/// The specification of `target`, which widens `base`, a target rustc knows, with atomics of
/// `atomic_width` bits at the widest.
pub(in crate::driver) fn widened(
    target: &IslandTarget,
    base: &str,
    atomic_width: u64,
) -> Result<Value, String> {
    let known = known(base)?;
    let refused = |why: &str| {
        format!(
            "rydshift: the back end compiles islands for `{}` as `{base}` with {}-bit pointers, which the driver cannot make: {why}",
            target.triple, target.pointer_width
        )
    };
    if target.pointer_width != WIDENED {
        return Err(refused("it widens a target to 64-bit pointers alone"));
    }
    // Rustc's JSON is of its own `serde_json`, which the driver reads as text.
    let mut specification: Value = serde_json::from_str(&known.to_json().to_string())
        .map_err(|error| refused(&format!("rustc's specification of it is not JSON: {error}")))?;
    let fields = specification
        .as_object_mut()
        .ok_or_else(|| refused("rustc's specification of it is not an object"))?;
    let text = |name: &str| fields.get(name).and_then(Value::as_str).map(str::to_owned);
    if text("arch").as_deref() != Some("wasm32") {
        return Err(refused("it widens a 32-bit WebAssembly target alone"));
    }
    let layout = text("data-layout")
        .filter(|layout| layout.contains("-p:32:32-"))
        .ok_or_else(|| refused("its data layout does not say its pointers are 32 bits"))?;
    let llvm_target = text("llvm-target")
        .and_then(|llvm| {
            llvm.strip_prefix("wasm32")
                .map(|rest| format!("wasm64{rest}"))
        })
        .ok_or_else(|| refused("LLVM does not name it as a 32-bit WebAssembly target"))?;
    fields.insert("arch".to_owned(), "wasm64".into());
    fields.insert(
        "data-layout".to_owned(),
        layout.replace("-p:32:32-", "-p:64:64-").into(),
    );
    fields.insert("llvm-target".to_owned(), llvm_target.into());
    fields.insert("target-pointer-width".to_owned(), WIDENED.into());
    fields.insert("max-atomic-width".to_owned(), atomic_width.into());
    // Its sockets are WASI's second version's, which a crate compiles its unix code for, and the
    // standard library reaches everything else through the first's.
    fields.insert("env".to_owned(), "p2".into());
    // The linker is told the memory it lays out is addressed by 64 bits.
    if let Some(Value::Object(linkers)) = fields.get_mut("pre-link-args") {
        for (linker, arguments) in linkers.iter_mut() {
            let flag = if linker.ends_with("-cc") {
                "-Wl,-mwasm64"
            } else {
                "-mwasm64"
            };
            if let Value::Array(arguments) = arguments {
                arguments.push(flag.into());
            }
        }
    }
    Ok(specification)
}
