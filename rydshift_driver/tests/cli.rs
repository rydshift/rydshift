//! The command line, run as whoever uses it runs it: files compiled alone, and what comes of
//! them run under Deno.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A directory of this test's own, emptied.
fn scratch(name: &str) -> Result<PathBuf, String> {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("cli")
        .join(name);
    match std::fs::remove_dir_all(&directory) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("cannot empty {}: {error}", directory.display())),
    }
    std::fs::create_dir_all(&directory)
        .map_err(|error| format!("cannot make {}: {error}", directory.display()))?;
    Ok(directory)
}

/// The back end the tests generate with, as a command names it after its subcommand.
const BACK_END: [&str; 2] = ["--backend", "typescript"];

/// The driver, with the TypeScript back end's plugin built beside it.
fn driver() -> Command {
    let driver = Path::new(env!("CARGO_BIN_EXE_rydshift-driver"));
    let plugin = driver.with_file_name(format!(
        "rydshift-typescript{}",
        std::env::consts::EXE_SUFFIX
    ));
    let mut command = Command::new(driver);
    command.env("RYDSHIFT_PLUGIN", plugin);
    command
}

/// Runs the compiler with `arguments`. Every file compiled alone builds its island under one
/// directory, so the standard library for the island's target is compiled once for all.
fn rydshift(arguments: &[&str]) -> Result<Output, String> {
    let mut command = driver();
    // The back end is named right after the command, so an option left without its value is
    // still the last.
    if let Some((subcommand, rest)) = arguments.split_first() {
        command.arg(subcommand).args(BACK_END).args(rest);
    }
    command
        .env(
            "RYDSHIFT_COMPILE_DIR",
            Path::new(env!("CARGO_TARGET_TMPDIR")).join("compile"),
        )
        .output()
        .map_err(|error| format!("cannot run rydshift: {error}"))
}

fn deno(script: &Path) -> Result<Output, String> {
    Command::new("deno")
        .args(["run", "-A", "--import-map"])
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../deno.json"))
        .arg(script)
        .output()
        .map_err(|error| format!("cannot run deno: {error}"))
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn write(path: &Path, content: &str) -> Result<(), String> {
    std::fs::write(path, content)
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

const LIBRARY: &str = r#"
pub fn width() -> u32 {
    std::mem::size_of::<u64>() as u32
}

pub fn label(text: &str) -> String {
    let value = 0_u8;
    let pointer = &value as *const u8;
    let _ = unsafe { pointer.read() };
    format!("<{text}>")
}

pub fn translated() -> u32 {
    let value = 0_u32;
    let pointer = &value as *const u32;
    width() * 2 + unsafe { pointer.read() }
}
"#;

#[test]
fn a_library_compiled_alone_has_its_island_built_beside_it() -> Result<(), String> {
    let directory = scratch("library")?;
    let source = directory.join("measures.rs");
    write(&source, LIBRARY)?;
    let out = directory.join("out");
    let compiled = rydshift(&[
        "compile",
        "--islands",
        &source.display().to_string(),
        "--out",
        &out.display().to_string(),
    ])?;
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
    )?;
    let ran = deno(&script)?;
    assert!(ran.status.success(), "deno failed:\n{}", text(&ran.stderr));
    assert_eq!(text(&ran.stdout), "8 <x> 16\n");
    Ok(())
}

#[test]
fn a_binary_compiled_alone_runs_with_its_island() -> Result<(), String> {
    let directory = scratch("binary")?;
    let source = directory.join("tool.rs");
    write(
        &source,
        r#"
fn width() -> u32 {
    std::mem::size_of::<u64>() as u32
}

fn checked(value: u32) -> u32 {
    let marker = 0_u8;
    let pointer = &marker as *const u8;
    let _ = unsafe { pointer.read() };
    assert!(value < 10, "{value} is too large");
    value
}

fn main() {
    println!("a word is {} bytes", width());
    println!("checked: {}", checked(3));
    checked(30);
}
"#,
    )?;
    let out = directory.join("out");
    let compiled = rydshift(&[
        "compile",
        "--bin",
        "--islands",
        &source.display().to_string(),
        "--out",
        &out.display().to_string(),
    ])?;
    assert!(
        compiled.status.success(),
        "rydshift compile failed:\n{}",
        text(&compiled.stderr)
    );
    assert!(out.join("bin/tool.wasm").is_file(), "no island was written");
    let ran = deno(&out.join("bin/tool.ts"))?;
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
    Ok(())
}

#[test]
fn a_file_that_needs_no_island_has_none() -> Result<(), String> {
    let directory = scratch("plain")?;
    let source = directory.join("plain.rs");
    write(
        &source,
        "pub fn doubled(value: u32) -> u32 {\n    value * 2\n}\n",
    )?;
    let out = directory.join("out");
    let compiled = rydshift(&[
        "compile",
        "--islands",
        &source.display().to_string(),
        "--out",
        &out.display().to_string(),
    ])?;
    assert!(compiled.status.success(), "{}", text(&compiled.stderr));
    let mut written: Vec<String> = std::fs::read_dir(&out)
        .map_err(|error| format!("cannot read {}: {error}", out.display()))?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    written.sort();
    // The module, the crate's table of the standard library's panic locations and the module a
    // worker loads what the crate registers by, which a crate that links it imports whatever it
    // holds, and no island.
    assert_eq!(
        written,
        [
            "index.ts",
            "plain.registrations.ts",
            "plain.std-locations.ts"
        ]
    );
    Ok(())
}

#[test]
fn a_file_with_what_needs_an_island_is_refused_without_the_opt_in() -> Result<(), String> {
    let directory = scratch("refused")?;
    let source = directory.join("measures.rs");
    write(&source, LIBRARY)?;
    let compiled = rydshift(&[
        "compile",
        &source.display().to_string(),
        "--out",
        &directory.join("out").display().to_string(),
    ])?;
    assert_eq!(compiled.status.code(), Some(1));
    assert!(
        text(&compiled.stderr).contains("Rust code too complex to compile without wasm"),
        "{}",
        text(&compiled.stderr)
    );
    Ok(())
}

/// Compiles `source` to `out` with the plugin of `back_end` found by its name in `plugins`, as
/// `RYDSHIFT_PLUGIN_DIR` names it, and no plugin named by its path.
fn compiled_from_plugin_directory(
    plugins: &Path,
    back_end: &str,
    source: &Path,
    out: &Path,
) -> Result<Output, String> {
    let mut command = driver();
    command
        .env_remove("RYDSHIFT_PLUGIN")
        .env("RYDSHIFT_PLUGIN_DIR", plugins)
        .args(["compile", "--backend", back_end])
        .arg(source)
        .arg("--out")
        .arg(out)
        .env(
            "RYDSHIFT_COMPILE_DIR",
            Path::new(env!("CARGO_TARGET_TMPDIR")).join("compile"),
        )
        .output()
        .map_err(|error| format!("cannot run rydshift: {error}"))
}

#[test]
fn a_plugin_is_found_by_its_back_ends_name_in_the_plugin_directory() -> Result<(), String> {
    let directory = scratch("plugin_directory")?;
    let source = directory.join("plain.rs");
    write(
        &source,
        "pub fn doubled(value: u32) -> u32 {\n    value * 2\n}\n",
    )?;
    let out = directory.join("out");
    let plugins = Path::new(env!("CARGO_BIN_EXE_rydshift-driver"))
        .parent()
        .ok_or("the driver is in no directory")?;
    let compiled = compiled_from_plugin_directory(plugins, "typescript", &source, &out)?;
    assert!(compiled.status.success(), "{}", text(&compiled.stderr));
    assert!(out.join("index.ts").is_file());
    Ok(())
}

#[test]
fn a_back_end_whose_plugin_the_plugin_directory_lacks_is_refused() -> Result<(), String> {
    let directory = scratch("plugin_directory_lacking")?;
    let source = directory.join("plain.rs");
    write(&source, "pub fn one() -> u32 {\n    1\n}\n")?;
    let plugins = directory.join("plugins");
    std::fs::create_dir_all(&plugins)
        .map_err(|error| format!("cannot make {}: {error}", plugins.display()))?;
    let compiled =
        compiled_from_plugin_directory(&plugins, "typescript", &source, &directory.join("out"))?;
    assert_eq!(
        compiled.status.code(),
        Some(1),
        "{}",
        text(&compiled.stderr)
    );
    let stderr = text(&compiled.stderr);
    assert!(
        stderr.contains("rydshift: no plugin of the back end `typescript` is in")
            && stderr.contains("rydshift-typescript"),
        "{stderr}"
    );
    Ok(())
}

#[test]
fn an_option_the_command_line_does_not_have_is_refused() -> Result<(), String> {
    let refused = rydshift(&["compile", "--wsam", "file.rs", "--out", "out"])?;
    assert_eq!(refused.status.code(), Some(2));
    assert!(text(&refused.stderr).contains("error: unknown option `--wsam`"));
    assert!(text(&refused.stderr).contains("usage:"));
    Ok(())
}

#[test]
fn a_command_line_that_says_too_little_or_too_much_is_refused() -> Result<(), String> {
    let cases: [(&[&str], &str); 7] = [
        (&[], "missing command"),
        (
            &["frobnicate", "--out", "out"],
            "unknown command `frobnicate`",
        ),
        (&["compile", "file.rs"], "--out is required"),
        (&["compile", "file.rs", "--out"], "--out needs a value"),
        (&["compile", "--out", "out"], "missing input file"),
        (
            &["compile", "one.rs", "two.rs", "--out", "out"],
            "more than one input file",
        ),
        (
            &["build", "--out", "out", "--manifest-path"],
            "--manifest-path needs a value",
        ),
    ];
    for (arguments, message) in cases {
        let refused = rydshift(arguments)?;
        assert_eq!(refused.status.code(), Some(2), "{arguments:?}");
        let stderr = text(&refused.stderr);
        assert!(stderr.contains(message), "{arguments:?}: {stderr}");
        assert!(stderr.contains("usage:"), "{arguments:?}: {stderr}");
    }
    Ok(())
}

/// A package of its own, its library `source`, with `rydshift.toml` beside its manifest when
/// `settings` is given.
fn package(directory: &Path, source: &str, settings: Option<&str>) -> Result<PathBuf, String> {
    std::fs::create_dir_all(directory.join("src"))
        .map_err(|error| format!("cannot make {}: {error}", directory.display()))?;
    let manifest = directory.join("Cargo.toml");
    write(
        &manifest,
        "[package]\nname = \"measures\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[workspace]\n",
    )?;
    write(&directory.join("src/lib.rs"), source)?;
    if let Some(settings) = settings {
        write(&directory.join("rydshift.toml"), settings)?;
    }
    Ok(manifest)
}

/// `rydshift build` of the package at `manifest`, with `RYDSHIFT_CONFIG` set when `config` is
/// given.
fn build(manifest: &Path, out: &Path, config: Option<&Path>) -> Result<Output, String> {
    let mut command = driver();
    command
        .arg("build")
        .args(BACK_END)
        .arg("--manifest-path")
        .arg(manifest)
        .arg("--out")
        .arg(out)
        .env_remove("RYDSHIFT_CONFIG");
    if let Some(config) = config {
        command.env("RYDSHIFT_CONFIG", config);
    }
    command
        .output()
        .map_err(|error| format!("cannot run rydshift: {error}"))
}

#[test]
fn the_settings_beside_the_manifest_are_read_and_the_environment_overrides_them()
-> Result<(), String> {
    let directory = scratch("settings")?;
    let manifest = package(
        &directory.join("package"),
        LIBRARY,
        Some("islands = true\nislands_on = 1\n"),
    )?;
    let beside = build(&manifest, &directory.join("out"), None)?;
    assert_eq!(beside.status.code(), Some(1));
    let stderr = text(&beside.stderr);
    assert!(stderr.contains("rydshift.toml"), "{stderr}");
    assert!(stderr.contains("islands_on"), "{stderr}");

    // The environment's file is read in place of the one beside the manifest, which would
    // have opted in.
    let overriding = directory.join("override.toml");
    write(&overriding, "")?;
    write(&directory.join("package/rydshift.toml"), "islands = true\n")?;
    let overridden = build(&manifest, &directory.join("out"), Some(&overriding))?;
    assert_eq!(overridden.status.code(), Some(1));
    let stderr = text(&overridden.stderr);
    assert!(
        stderr.contains("Rust code too complex to compile without wasm"),
        "{stderr}"
    );

    let missing = build(
        &manifest,
        &directory.join("out"),
        Some(&directory.join("absent.toml")),
    )?;
    assert_eq!(missing.status.code(), Some(1));
    let stderr = text(&missing.stderr);
    assert!(
        stderr.contains("cannot read") && stderr.contains("absent.toml"),
        "{stderr}"
    );
    Ok(())
}

#[test]
fn a_library_and_its_binary_are_laid_out_apart() -> Result<(), String> {
    let directory = scratch("layout")?;
    let root = directory.join("package");
    let manifest = package(
        &root,
        "pub mod bin;\npub mod index;\n\npub fn greeting() -> &'static str {\n    \"hello\"\n}\n",
        None,
    )?;
    write(
        &root.join("src/bin.rs"),
        "pub fn tool() -> u8 {\n    1\n}\n",
    )?;
    write(
        &root.join("src/index.rs"),
        "pub fn page() -> u8 {\n    2\n}\n",
    )?;
    write(
        &root.join("src/main.rs"),
        "fn main() {\n    println!(\"{} {}\", measures::greeting(), measures::bin::tool() + measures::index::page());\n}\n",
    )?;
    let out = directory.join("out");
    let built = build(&manifest, &out, None)?;
    assert!(built.status.success(), "{}", text(&built.stderr));
    for file in ["index.ts", "bin_.ts", "index_.ts", "bin/measures.ts"] {
        assert!(out.join(file).is_file(), "{file} was not written");
    }
    let ran = deno(&out.join("bin/measures.ts"))?;
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(text(&ran.stdout), "hello 3\n");
    Ok(())
}
