//! The command line, run as whoever uses it runs it: files compiled alone, and what comes of
//! them run under Deno.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A directory of this test's own, emptied.
fn scratch(name: &str) -> PathBuf {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("cli")
        .join(name);
    match std::fs::remove_dir_all(&directory) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => panic!("cannot empty {}: {error}", directory.display()),
    }
    std::fs::create_dir_all(&directory)
        .unwrap_or_else(|error| panic!("cannot make {}: {error}", directory.display()));
    directory
}

/// Runs the compiler with `arguments`. Every file compiled alone builds its island under one
/// directory, so the standard library for the island's target is compiled once for all.
fn rydshift(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rydshift"))
        .args(arguments)
        .env(
            "RYDSHIFT_COMPILE_DIR",
            Path::new(env!("CARGO_TARGET_TMPDIR")).join("compile"),
        )
        .output()
        .unwrap_or_else(|error| panic!("cannot run rydshift: {error}"))
}

fn deno(script: &Path) -> Output {
    Command::new("deno")
        .args(["run", "-A"])
        .arg(script)
        .output()
        .unwrap_or_else(|error| panic!("cannot run deno: {error}"))
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn write(path: &Path, content: &str) {
    std::fs::write(path, content)
        .unwrap_or_else(|error| panic!("cannot write {}: {error}", path.display()));
}

const LIBRARY: &str = r#"
pub fn width() -> u32 {
    std::mem::size_of::<u64>() as u32
}

pub fn label(text: &str) -> String {
    let _ = std::mem::size_of::<u8>();
    format!("<{text}>")
}

pub fn translated() -> u32 {
    width() * 2
}
"#;

#[test]
fn a_library_compiled_alone_has_its_island_built_beside_it() {
    let directory = scratch("library");
    let source = directory.join("measures.rs");
    write(&source, LIBRARY);
    let out = directory.join("out");
    let compiled = rydshift(&[
        "compile",
        "--wasm",
        &source.display().to_string(),
        "--out",
        &out.display().to_string(),
    ]);
    assert!(
        compiled.status.success(),
        "rydshift compile failed:\n{}",
        text(&compiled.stderr)
    );
    for file in ["index.ts", "measures.island.ts", "measures.wasm"] {
        assert!(out.join(file).is_file(), "no {file} was written");
    }
    let script = directory.join("run.ts");
    write(
        &script,
        "import { width, label, translated } from \"./out/index.ts\";\nconsole.log(width(), label(\"x\"), translated());\n",
    );
    let ran = deno(&script);
    assert!(ran.status.success(), "deno failed:\n{}", text(&ran.stderr));
    assert_eq!(text(&ran.stdout), "8 <x> 16\n");
}

#[test]
fn a_binary_compiled_alone_runs_with_its_island() {
    let directory = scratch("binary");
    let source = directory.join("tool.rs");
    write(
        &source,
        r#"
fn width() -> u32 {
    std::mem::size_of::<u64>() as u32
}

fn checked(value: u32) -> u32 {
    let _ = std::mem::size_of::<u8>();
    assert!(value < 10, "{value} is too large");
    value
}

fn main() {
    println!("a word is {} bytes", width());
    println!("checked: {}", checked(3));
    checked(30);
}
"#,
    );
    let out = directory.join("out");
    let compiled = rydshift(&[
        "compile",
        "--bin",
        "--wasm",
        &source.display().to_string(),
        "--out",
        &out.display().to_string(),
    ]);
    assert!(
        compiled.status.success(),
        "rydshift compile failed:\n{}",
        text(&compiled.stderr)
    );
    assert!(out.join("bin/tool.wasm").is_file(), "no island was written");
    let ran = deno(&out.join("bin/tool.ts"));
    assert_eq!(
        text(&ran.stdout),
        "a word is 8 bytes\nchecked: 3\n",
        "{}",
        text(&ran.stderr)
    );
    assert_eq!(ran.status.code(), Some(101));
    assert!(
        text(&ran.stderr).contains("30 is too large"),
        "{}",
        text(&ran.stderr)
    );
}

#[test]
fn a_file_that_needs_no_island_has_none() {
    let directory = scratch("plain");
    let source = directory.join("plain.rs");
    write(
        &source,
        "pub fn doubled(value: u32) -> u32 {\n    value * 2\n}\n",
    );
    let out = directory.join("out");
    let compiled = rydshift(&[
        "compile",
        "--wasm",
        &source.display().to_string(),
        "--out",
        &out.display().to_string(),
    ]);
    assert!(compiled.status.success(), "{}", text(&compiled.stderr));
    let mut written: Vec<String> = std::fs::read_dir(&out)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", out.display()))
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    written.sort();
    assert_eq!(written, ["index.ts"]);
}

#[test]
fn a_file_with_what_needs_an_island_is_refused_without_the_opt_in() {
    let directory = scratch("refused");
    let source = directory.join("measures.rs");
    write(&source, LIBRARY);
    let compiled = rydshift(&[
        "compile",
        &source.display().to_string(),
        "--out",
        &directory.join("out").display().to_string(),
    ]);
    assert_eq!(compiled.status.code(), Some(1));
    assert!(
        text(&compiled.stderr).contains("Rust code too complex to compile without wasm"),
        "{}",
        text(&compiled.stderr)
    );
}

#[test]
fn an_option_the_command_line_does_not_have_is_refused() {
    let refused = rydshift(&["compile", "--wsam", "file.rs", "--out", "out"]);
    assert_eq!(refused.status.code(), Some(2));
    assert!(text(&refused.stderr).contains("error: unknown option `--wsam`"));
    assert!(text(&refused.stderr).contains("usage:"));
}
