//! What every crate compiled for the target is told about rydshift: the `rydshift` cfg, the
//! `rydshift_platform` cfg of each platform the back end reaches, and the `rydshift_tool` tool its
//! attributes are named under (`#[cfg_attr(rydshift, rydshift_tool::web(..))]`). A build without
//! rydshift sees none of them, so such a crate compiles there as plain Rust.

use std::collections::BTreeSet;

use rydshift_ir::host::HostPlatform;

/// The platforms the back end reaches, which a session cargo runs for an island is told of by the
/// build that runs it: their cfg values, joined by commas.
pub(super) const PLATFORMS_ENV: &str = "RYDSHIFT_PLATFORMS";

/// Adds the cfgs and the tool to the rustc arguments of a crate compiled for the target, for a
/// back end that reaches `platforms`.
pub(super) fn declare_tool(args: &mut Vec<String>, platforms: &BTreeSet<HostPlatform>) {
    // Cargo declares every cfg a crate may test; a file compiled on its own declares none.
    let checked = args
        .iter()
        .any(|argument| argument == "--check-cfg" || argument.starts_with("--check-cfg="));
    if checked {
        let values: Vec<String> = HostPlatform::ALL
            .iter()
            .map(|platform| format!("\"{}\"", platform.cfg_value()))
            .collect();
        args.push("--check-cfg=cfg(rydshift)".to_string());
        args.push(format!(
            "--check-cfg=cfg(rydshift_platform, values({}))",
            values.join(", ")
        ));
    }
    args.extend(
        platforms
            .iter()
            .map(|platform| format!("--cfg=rydshift_platform=\"{}\"", platform.cfg_value())),
    );
    args.extend(
        [
            "--cfg=rydshift",
            "-Zcrate-attr=feature(register_tool)",
            "-Zcrate-attr=register_tool(rydshift_tool)",
        ]
        .map(String::from),
    );
}

/// The platforms `written`, the value of `PLATFORMS_ENV`, names.
pub(super) fn platforms_of(written: &str) -> Result<BTreeSet<HostPlatform>, String> {
    written
        .split(',')
        .filter(|value| !value.is_empty())
        .map(|value| {
            HostPlatform::of_cfg_value(value)
                .ok_or_else(|| {
                    format!("rydshift: the platforms an island's session is told of name `{value}`, which is none")
                })
        })
        .collect()
}

/// The value of `PLATFORMS_ENV` that names `platforms`.
pub(super) fn platforms_written(platforms: &BTreeSet<HostPlatform>) -> String {
    platforms
        .iter()
        .map(|platform| platform.cfg_value())
        .collect::<Vec<_>>()
        .join(",")
}

/// Whether rustc compiles these arguments' crate for the target, rather than for the host a
/// build script or a procedural macro runs on.
pub(super) fn for_target(args: &[String]) -> bool {
    args.iter()
        .any(|argument| argument == "--target" || argument.starts_with("--target="))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use rydshift_ir::host::HostPlatform;

    use super::{declare_tool, platforms_of, platforms_written};

    #[test]
    fn a_crate_is_told_of_each_platform_its_back_end_reaches() {
        let mut args = vec!["--check-cfg=cfg(feature)".to_string()];
        declare_tool(&mut args, &BTreeSet::from([HostPlatform::Apple]));
        assert!(args.contains(&"--cfg=rydshift_platform=\"apple\"".to_string()));
        assert!(
            !args
                .iter()
                .any(|argument| argument.contains("\"web\"") && argument.starts_with("--cfg="))
        );
        assert!(args.contains(
            &"--check-cfg=cfg(rydshift_platform, values(\"web\", \"apple\"))".to_string()
        ));
    }

    #[test]
    fn the_platforms_an_island_is_told_of_are_read_back() {
        let platforms = BTreeSet::from([HostPlatform::Web, HostPlatform::Apple]);
        assert_eq!(platforms_of(&platforms_written(&platforms)), Ok(platforms));
        assert_eq!(platforms_of(""), Ok(BTreeSet::new()));
        assert!(platforms_of("windows").is_err());
    }
}
