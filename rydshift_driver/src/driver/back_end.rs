//! What the driver holds a back end's capabilities to before anything is classified by them.

use rustc_session::config::Sysroot;
use rustc_target::spec::{Target, TargetTuple};
use rydshift_ir::backend::{Backend, Capabilities, IslandSupport, IslandTarget};

/// The capabilities of `back_end`, each target it compiles islands for one rustc knows, with the
/// pointers rustc says it has: an island function's integers cross by that width.
pub(super) fn capabilities(back_end: &dyn Backend) -> Result<Capabilities, String> {
    let capabilities = back_end.capabilities();
    if let IslandSupport::Enabled(host) = &capabilities.islands {
        for target in [&host.target, &host.threaded] {
            held_to_rustc(target)?;
        }
    }
    Ok(capabilities)
}

fn held_to_rustc(target: &IslandTarget) -> Result<(), String> {
    let sysroot = Sysroot::new(None).default;
    let (known, _) = Target::search(&TargetTuple::from_tuple(&target.triple), &sysroot, true)
        .map_err(|error| {
            format!(
                "rydshift: the back end compiles islands for `{}`, which rustc does not know: {error}",
                target.triple
            )
        })?;
    if u32::from(known.pointer_width) == target.pointer_width {
        Ok(())
    } else {
        Err(format!(
            "rydshift: the back end says a pointer is {} bits on `{}`, where rustc says it is {}",
            target.pointer_width, target.triple, known.pointer_width
        ))
    }
}
