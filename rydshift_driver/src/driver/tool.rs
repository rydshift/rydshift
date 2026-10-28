//! What every crate compiled for the target is told about rydshift: the `rydshift` cfg, and the
//! `rydshift_tool` tool its attributes are named under (`#[cfg_attr(rydshift, rydshift_tool::web(..))]`).
//! A build without rydshift sees neither, so such a crate compiles there as plain Rust.

/// Adds the cfg and the tool to the rustc arguments of a crate compiled for the target.
pub(super) fn declare_tool(args: &mut Vec<String>) {
    // Cargo declares every cfg a crate may test; a file compiled on its own declares none.
    let checked = args
        .iter()
        .any(|argument| argument == "--check-cfg" || argument.starts_with("--check-cfg="));
    if checked {
        args.push("--check-cfg=cfg(rydshift)".to_string());
    }
    args.extend(
        [
            "--cfg=rydshift",
            "-Zcrate-attr=feature(register_tool)",
            "-Zcrate-attr=register_tool(rydshift_tool)",
        ]
        .map(String::from),
    );
}

/// Whether rustc compiles these arguments' crate for the target, rather than for the host a
/// build script or a procedural macro runs on.
pub(super) fn for_target(args: &[String]) -> bool {
    args.iter()
        .any(|argument| argument == "--target" || argument.starts_with("--target="))
}
