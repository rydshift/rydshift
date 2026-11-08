//! Every crate whose code the fixture probe runs is compiled by LLVM: the dev profile's code
//! generator is Cranelift, which emits no unwind tables, and a panic out of such a crate aborts
//! where the probe would catch and compare it.

use std::collections::{BTreeSet, VecDeque};
use std::path::Path;
use std::process::Command;

use serde_json::Value;

/// The crates of the workspace the probe runs: the fixture and testground packages it depends on, and every
/// crate of the workspace they depend on by path, but a proc macro, which runs in the compiler.
fn probed(metadata: &Value) -> BTreeSet<String> {
    let field = |value: &Value, name: &str| value.get(name).cloned().unwrap_or(Value::Null);
    let list = |value: &Value, name: &str| -> Vec<Value> {
        value
            .get(name)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    let packages = list(metadata, "packages");
    let named = |name: &str| {
        packages
            .iter()
            .filter(|package| field(package, "name").as_str() == Some(name))
            .cloned()
            .collect::<Vec<Value>>()
    };
    let is_proc_macro = |name: &str| {
        named(name)
            .iter()
            .flat_map(|package| list(package, "targets"))
            .any(|target| {
                list(&target, "kind")
                    .iter()
                    .any(|kind| kind.as_str() == Some("proc-macro"))
            })
    };
    let dependencies_of = |name: &str| -> Vec<String> {
        named(name)
            .iter()
            .flat_map(|package| list(package, "dependencies"))
            .filter(|dependency| {
                field(dependency, "path").is_string() && field(dependency, "kind").is_null()
            })
            .filter_map(|dependency| field(&dependency, "name").as_str().map(str::to_owned))
            .collect()
    };
    let mut found = BTreeSet::new();
    let mut waiting: VecDeque<String> = dependencies_of("tooling")
        .into_iter()
        .filter(|name| name.starts_with("fixtures") || name.starts_with("testground"))
        .collect();
    while let Some(name) = waiting.pop_front() {
        if !is_proc_macro(&name) && found.insert(name.clone()) {
            waiting.extend(dependencies_of(&name));
        }
    }
    found
}

/// The packages `.cargo/config.toml` compiles by LLVM.
fn compiled_by_llvm(config: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut section: Option<&str> = None;
    for line in config.lines().map(str::trim) {
        if let Some(header) = line
            .strip_prefix('[')
            .and_then(|line| line.strip_suffix(']'))
        {
            section = header.strip_prefix("profile.dev.package.");
        } else if line == "codegen-backend = \"llvm\""
            && let Some(package) = section
        {
            found.insert(package.to_owned());
        }
    }
    found
}

#[test]
fn every_crate_the_probe_runs_unwinds() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let output = Command::new(env!("CARGO"))
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .current_dir(&root)
        .output()
        .expect("cargo describes the workspace");
    assert!(output.status.success(), "cargo metadata failed");
    let metadata: Value =
        serde_json::from_slice(&output.stdout).expect("cargo metadata writes JSON");
    let config = std::fs::read_to_string(root.join(".cargo/config.toml"))
        .expect("the workspace has a cargo configuration");
    let llvm = compiled_by_llvm(&config);
    let missing: Vec<String> = probed(&metadata)
        .into_iter()
        .filter(|name| !llvm.contains(name))
        .collect();
    assert!(
        missing.is_empty(),
        "compiled by Cranelift, which cannot unwind, though the probe runs them: {}\nadd `[profile.dev.package.<name>] codegen-backend = \"llvm\"` to .cargo/config.toml",
        missing.join(", ")
    );
}
