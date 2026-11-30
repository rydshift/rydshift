//! `ProvidedMethod` is the pinned toolchain's provided methods of the iterator traits as they are:
//! every one, of the trait that declares it, and which of the others each one's default calls on
//! `self`. A toolchain bump that adds one, or changes a default, fails here.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use rydshift_ir::provided::ProvidedMethod;
use rydshift_ir::std_item::StdTrait;

/// Each trait's source file under `core/src/iter/traits`, and how its declaration starts.
const TRAITS: [(&str, &str, StdTrait); 3] = [
    (
        "iterator.rs",
        "pub const trait Iterator {",
        StdTrait::Iterator,
    ),
    (
        "double_ended.rs",
        "pub const trait DoubleEndedIterator",
        StdTrait::DoubleEndedIterator,
    ),
    (
        "exact_size.rs",
        "pub trait ExactSizeIterator",
        StdTrait::ExactSizeIterator,
    ),
];

/// The body of the trait `declaration` starts, up to the brace that closes it at the margin.
fn trait_body<'text>(text: &'text str, declaration: &str) -> Result<&'text str, String> {
    let start = text
        .find(declaration)
        .ok_or_else(|| format!("no `{declaration}` in the toolchain's source"))?;
    let rest = text.get(start..).unwrap_or_default();
    let end = rest
        .find("\n}\n")
        .ok_or_else(|| format!("`{declaration}` does not end"))?;
    Ok(rest.get(..end).unwrap_or_default())
}

/// Each method of `body` that has a body of its own, with that body, in order.
fn provided(body: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut rest = body;
    loop {
        let next = ["\n    fn ", "\n    const fn "]
            .iter()
            .filter_map(|marker| rest.find(marker).map(|at| (at, marker.len())))
            .min();
        let Some((at, length)) = next else {
            break;
        };
        let named = rest.get(at.saturating_add(length)..).unwrap_or_default();
        let name: String = named
            .chars()
            .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
            .collect();
        rest = named;
        let brace = match (named.find('{'), named.find(';')) {
            (Some(brace), Some(semicolon)) if brace < semicolon => brace,
            (Some(brace), None) => brace,
            (Some(_) | None, Some(_)) | (None, None) => continue,
        };
        let mut depth = 0_usize;
        let mut end = brace;
        for (offset, character) in named.get(brace..).unwrap_or_default().char_indices() {
            if character == '{' {
                depth = depth.saturating_add(1);
            } else if character == '}' {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    end = brace.saturating_add(offset);
                    break;
                }
            }
        }
        found.push((name, named.get(brace..=end).unwrap_or_default().to_owned()));
        rest = named.get(end..).unwrap_or_default();
    }
    found
}

#[test]
fn the_provided_methods_are_the_toolchains() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let printed = Command::new("rustc")
        .args(["--print", "sysroot"])
        .current_dir(&root)
        .output()
        .map_err(|error| format!("cannot run rustc for its sysroot: {error}"))?;
    assert!(printed.status.success(), "rustc --print sysroot failed");
    let traits = PathBuf::from(String::from_utf8_lossy(&printed.stdout).trim())
        .join("lib/rustlib/src/rust/library/core/src/iter/traits");
    let mut declared: Vec<(String, StdTrait)> = Vec::new();
    let mut bodies: BTreeMap<String, String> = BTreeMap::new();
    for (file, declaration, trait_id) in TRAITS {
        let path = traits.join(file);
        let text = std::fs::read_to_string(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        for (name, body) in provided(trait_body(&text, declaration)?) {
            declared.push((name.clone(), trait_id));
            bodies.insert(name, body);
        }
    }
    let listed: Vec<(String, StdTrait)> = ProvidedMethod::ALL
        .iter()
        .map(|method| (method.rust_name().to_owned(), method.trait_id()))
        .collect();
    assert_eq!(listed, declared, "ProvidedMethod is not the toolchain's");
    for method in ProvidedMethod::ALL {
        let body = bodies.get(method.rust_name()).cloned().unwrap_or_default();
        let called: Vec<&str> = ProvidedMethod::ALL
            .iter()
            .filter(|other| **other != method)
            .map(|other| other.rust_name())
            .filter(|name| body.contains(&format!("self.{name}(")))
            .collect();
        let listed: Vec<&str> = method
            .calls()
            .iter()
            .map(|other| other.rust_name())
            .collect();
        assert_eq!(
            listed,
            called,
            "what `{}`'s default calls is not the toolchain's",
            method.rust_name()
        );
    }
    Ok(())
}
