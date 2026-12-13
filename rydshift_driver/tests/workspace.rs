//! A build of a workspace: its packages share what they depend on, as cargo's own build has them
//! share it, and each is translated as a build of it alone translates it.

#[path = "support/deno.rs"]
mod deno;
#[path = "support/sessions.rs"]
mod sessions;
mod support;

use std::path::{Path, PathBuf};

use deno::deno;
use sessions::{Session, Sessions, forget_runs, sessions};
use support::{driver, scratch, text, write};

/// `base`, which `app` depends on, and `tool`, each of `low`, which is no package of the workspace
/// and has an island function, and which `base` and `app` take other features of.
const CRATES: [&str; 5] = ["base", "app", "tool", "low", "marks"];

struct Workspace {
    directory: PathBuf,
}

impl Workspace {
    fn new(test: &str) -> Result<Workspace, String> {
        let directory = scratch(test)?;
        let package = |name: &str, rest: &str| {
            format!(
                "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n{rest}"
            )
        };
        for (path, content) in [
            (
                "work/Cargo.toml",
                "[workspace]\nmembers = [\"base\", \"app\", \"tool\", \"marks\"]\nresolver = \"3\"\n"
                    .to_owned(),
            ),
            (
                "work/rydshift.toml",
                "backend = \"typescript\"\nislands = true\n\n[island]\nfunctions = [\"base::kept\"]\n"
                    .to_owned(),
            ),
            (
                "low/Cargo.toml",
                package("low", "[features]\ndoubled = []\ntripled = []\n\n[workspace]\n"),
            ),
            (
                "low/src/lib.rs",
                "pub fn read(value: u32) -> u32 {\n    let pointer = std::ptr::NonNull::<u8>::dangling();\n    value + u32::from(pointer != std::ptr::NonNull::dangling())\n}\n\n#[cfg(feature = \"doubled\")]\npub fn doubled(value: u32) -> u32 {\n    read(value) * 2\n}\n\n#[cfg(feature = \"tripled\")]\npub fn tripled(value: u32) -> u32 {\n    read(value) * 3\n}\n"
                    .to_owned(),
            ),
            (
                "work/marks/Cargo.toml",
                package("marks", "[lib]\nproc-macro = true\n"),
            ),
            (
                "work/marks/src/lib.rs",
                "use proc_macro::TokenStream;\n\n#[proc_macro_attribute]\npub fn marked(_: TokenStream, item: TokenStream) -> TokenStream {\n    item\n}\n"
                    .to_owned(),
            ),
            (
                "work/base/Cargo.toml",
                package(
                    "base",
                    "[dependencies]\nlow = { path = \"../../low\", features = [\"doubled\"] }\nmarks = { path = \"../marks\" }\n",
                ),
            ),
            (
                "work/base/src/lib.rs",
                "#[marks::marked]\npub fn kept(value: u32) -> u32 {\n    value + 1\n}\n\npub fn base(value: u32) -> u32 {\n    low::doubled(value)\n}\n"
                    .to_owned(),
            ),
            (
                "work/app/Cargo.toml",
                package(
                    "app",
                    "[dependencies]\nbase = { path = \"../base\" }\nlow = { path = \"../../low\", features = [\"tripled\"] }\n",
                ),
            ),
            (
                "work/app/src/lib.rs",
                "pub fn app(value: u32) -> u32 {\n    base::base(low::tripled(value))\n}\n"
                    .to_owned(),
            ),
            (
                "work/app/src/main.rs",
                "fn main() {\n    println!(\"{}\", app::app(low::read(7)));\n}\n".to_owned(),
            ),
            (
                "work/tool/Cargo.toml",
                package("tool", "[dependencies]\nlow = { path = \"../../low\" }\n"),
            ),
            ("work/tool/src/main.rs", TOOL.to_owned()),
        ] {
            let path = directory.join(path);
            path.parent()
                .map_or(Ok(()), std::fs::create_dir_all)
                .map_err(|error| error.to_string())?;
            write(&path, &content)?;
        }
        Ok(Workspace { directory })
    }

    fn out(&self) -> PathBuf {
        self.directory.join("out")
    }

    /// Builds what `selected` names, and gives the sessions that ran.
    fn build(&self, selected: &[&str]) -> Result<Sessions, String> {
        let runs = self.directory.join("runs");
        forget_runs(&runs)?;
        let built = driver()
            .arg("build")
            .args(selected)
            .arg("--manifest-path")
            .arg(self.directory.join("work/Cargo.toml"))
            .arg("--target-dir")
            .arg(self.directory.join("target"))
            .arg("--out")
            .arg(self.out())
            .env("RYDSHIFT_KEEP_RUNS", &runs)
            .output()
            .map_err(|error| format!("cannot run rydshift: {error}"))?;
        println!("{}", text(&built.stderr));
        if !built.status.success() {
            return Err("the build failed".to_owned());
        }
        sessions(&runs, &CRATES)
    }
}

const TOOL: &str = "fn main() {\n    println!(\"{}\", low::read(7));\n}\n";

fn counted(expected: &[(&str, Session)]) -> Sessions {
    expected
        .iter()
        .map(|(name, session)| (((*name).to_owned(), *session), 1))
        .collect()
}

/// The exports of the island functions of the crate `krate` in the island at `path`.
fn exports_of(path: &Path, krate: &str) -> Result<usize, String> {
    let bytes = std::fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let name = format!("rydshift:lib:{krate}:");
    Ok(bytes
        .windows(name.len())
        .filter(|window| *window == name.as_bytes())
        .count())
}

#[test]
fn the_packages_of_a_workspace_share_what_they_depend_on() -> Result<(), String> {
    let workspace = Workspace::new("workspace")?;
    let ran = workspace.build(&["--workspace"])?;
    // `base` is what a build of it makes, and a dependency of `app`, which are two. The binary of
    // `app` reaches `low` itself, so it has an island of its own, which holds the library.
    let mut expected = counted(&[
        ("marks", Session::Host),
        ("low", Session::Dependency),
        ("low", Session::DependencyIsland),
        ("base", Session::Package),
        ("base", Session::PackageIsland),
        ("base", Session::Dependency),
        ("base", Session::DependencyIsland),
        ("tool", Session::Package),
        ("tool", Session::PackageIsland),
    ]);
    expected.insert(("app".to_owned(), Session::Package), 2);
    expected.insert(("app".to_owned(), Session::PackageIsland), 3);
    assert_eq!(ran, expected);

    let out = workspace.out();
    for file in [
        "base/index.ts",
        "base/base.wasm",
        "app/index.ts",
        "app/app.wasm",
        "app/bin/app.ts",
        "app/bin/app.wasm",
        "tool/bin/tool.ts",
    ] {
        assert!(out.join(file).is_file(), "no {file} was written");
    }
    for (script, printed) in [("app/bin/app.ts", "42\n"), ("tool/bin/tool.ts", "7\n")] {
        let ran = deno(&out.join(script))?;
        assert_eq!(text(&ran.stdout), printed, "{}", text(&ran.stderr));
    }
    // The island of `app` holds no function of `base`, which only `base`'s own sets aside.
    assert!(exports_of(&out.join("base/base.wasm"), "base")? > 0);
    assert_eq!(exports_of(&out.join("app/app.wasm"), "base")?, 0);
    assert!(exports_of(&out.join("app/app.wasm"), "low")? > 0);

    assert_eq!(workspace.build(&["--workspace"])?, Sessions::new());

    // A change to one package is done again for that package.
    write(
        &workspace.directory.join("work/tool/src/main.rs"),
        &TOOL.replace('7', "8"),
    )?;
    assert_eq!(
        workspace.build(&["--workspace"])?,
        counted(&[("tool", Session::Package), ("tool", Session::PackageIsland)])
    );
    Ok(())
}

#[test]
fn a_package_built_after_another_discards_nothing_of_it() -> Result<(), String> {
    let workspace = Workspace::new("one-by-one")?;
    workspace.build(&["-p", "base"])?;
    workspace.build(&["-p", "tool"])?;
    let again = workspace.build(&["-p", "base"])?;
    // What is written into `low` is what the package built reaches of it; no analysis is redone.
    assert!(
        again
            .keys()
            .all(|(_, session)| !matches!(session, Session::Package | Session::Dependency)),
        "{again:?}"
    );
    Ok(())
}

#[test]
fn the_packages_of_a_workspace_are_chosen_together_or_one_by_one() -> Result<(), String> {
    let refused = |arguments: &[&str], why: &str| -> Result<(), String> {
        let ran = driver()
            .args(arguments)
            .output()
            .map_err(|error| format!("cannot run rydshift: {error}"))?;
        assert!(!ran.status.success());
        let said = text(&ran.stderr);
        assert!(said.contains(why), "{said}");
        Ok(())
    };
    refused(
        &["build", "--workspace", "-p", "app"],
        "--workspace builds every package, and --package names one",
    )?;
    refused(
        &["build", "--exclude", "app"],
        "--exclude leaves a package out of --workspace",
    )?;
    refused(
        &["package", "--workspace", "--name", "@scope/app"],
        "--workspace is an option of `build`",
    )
}
