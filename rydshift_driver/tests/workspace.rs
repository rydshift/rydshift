//! A build of a workspace: its packages share what they depend on, as cargo's own build has them
//! share it, and each is translated as a build of it alone translates it.

#[path = "support/deno.rs"]
mod deno;
#[path = "support/sessions.rs"]
mod sessions;
mod support;

use std::path::{Path, PathBuf};
use std::process::Output;

use deno::deno;
use sessions::{Session, Sessions, forget_runs, sessions};
use support::{driver, scratch, text, write};

/// `base`, which `app` depends on, and `tool`, each of `far` and `low`, which are no packages of the
/// workspace and have an island function each. The three have `far` alike, and `low` with other
/// features each, one of which has a type that is written into it.
const CRATES: [&str; 6] = ["base", "app", "tool", "low", "far", "marks"];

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
                "backend = \"typescript\"\nislands = true\n\n[island]\nfunctions = [\"base::kept\", \"app::paired\"]\n\n[translation.modules.\"app::sums\"]\nintegers = \"wrapping\"\n"
                    .to_owned(),
            ),
            (
                "low/Cargo.toml",
                package("low", "[features]\ndoubled = []\ntripled = []\n\n[workspace]\n"),
            ),
            ("low/src/lib.rs", format!("{READ}{FEATURES}")),
            ("far/Cargo.toml", package("far", "[workspace]\n")),
            ("far/src/lib.rs", READ.to_owned()),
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
                    "[dependencies]\nfar = { path = \"../../far\" }\nlow = { path = \"../../low\", features = [\"doubled\"] }\nmarks = { path = \"../marks\" }\n",
                ),
            ),
            (
                "work/base/src/lib.rs",
                "#[marks::marked]\npub fn kept(value: u32) -> u32 {\n    value + 1\n}\n\npub fn base(value: u32) -> u32 {\n    low::doubled(far::read(value))\n}\n"
                    .to_owned(),
            ),
            (
                "work/app/Cargo.toml",
                package(
                    "app",
                    "[dependencies]\nbase = { path = \"../base\" }\nfar = { path = \"../../far\" }\nlow = { path = \"../../low\", features = [\"tripled\"] }\n",
                ),
            ),
            (
                "work/app/src/lib.rs",
                "pub fn app(value: u32) -> u32 {\n    base::base(low::tripled(far::read(value)))\n}\n\npub fn paired(value: u32) -> low::Pair {\n    low::Pair::of(sums::next(value))\n}\n\nmod sums {\n    pub fn next(value: u32) -> u32 {\n        value.wrapping_add(1)\n    }\n}\n"
                    .to_owned(),
            ),
            (
                "work/app/src/main.rs",
                "fn main() {\n    println!(\"{} {}\", app::app(low::read(7)), app::paired(5).sum());\n}\n".to_owned(),
            ),
            (
                "work/tool/Cargo.toml",
                package(
                    "tool",
                    "[dependencies]\nfar = { path = \"../../far\" }\nlow = { path = \"../../low\" }\n",
                ),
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

    /// Where the sessions of a build are kept.
    fn runs(&self) -> PathBuf {
        self.directory.join("runs")
    }

    /// Runs a build of what `selected` names.
    fn run(&self, selected: &[&str]) -> Result<Output, String> {
        driver()
            .arg("build")
            .args(selected)
            .arg("--manifest-path")
            .arg(self.directory.join("work/Cargo.toml"))
            .arg("--target-dir")
            .arg(self.directory.join("target"))
            .arg("--out")
            .arg(self.out())
            .env("RYDSHIFT_KEEP_RUNS", self.runs())
            .output()
            .map_err(|error| format!("cannot run rydshift: {error}"))
    }

    /// Builds what `selected` names, and gives the sessions that ran.
    fn build(&self, selected: &[&str]) -> Result<Sessions, String> {
        forget_runs(&self.runs())?;
        let built = self.run(selected)?;
        println!("{}", text(&built.stderr));
        if !built.status.success() {
            return Err("the build failed".to_owned());
        }
        sessions(&self.runs(), &CRATES)
    }
}

const TOOL: &str = "fn main() {\n    println!(\"{}\", far::read(low::read(7)));\n}\n";

/// A function no output language has, for what it reads of a pointer.
const READ: &str = "pub fn read(value: u32) -> u32 {
    let pointer = std::ptr::NonNull::<u8>::dangling();
    value + u32::from(pointer != std::ptr::NonNull::dangling())
}
";

/// What `low` has besides, each with a feature.
const FEATURES: &str = "
#[cfg(feature = \"doubled\")]
pub fn doubled(value: u32) -> u32 {
    read(value) * 2
}

#[cfg(feature = \"tripled\")]
pub fn tripled(value: u32) -> u32 {
    read(value) * 3
}

#[cfg(feature = \"tripled\")]
pub struct Pair {
    left: u32,
    right: u32,
}

#[cfg(feature = \"tripled\")]
impl Pair {
    pub fn of(value: u32) -> Pair {
        Pair { left: value, right: value }
    }

    pub fn sum(&self) -> u32 {
        self.left + self.right
    }
}
";

fn counted(expected: &[(&str, Session)]) -> Sessions {
    expected
        .iter()
        .map(|(name, session)| (((*name).to_owned(), *session), 1))
        .collect()
}

/// The exports of the island functions of the crate `krate` in the island at `path`.
fn exports_of(path: &Path, krate: &str) -> Result<usize, String> {
    let bytes = std::fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
    // A package's own crate is keyed by its name, a dependency by its name and version.
    let count = |name: String| {
        bytes
            .windows(name.len())
            .filter(|window| *window == name.as_bytes())
            .count()
    };
    count(format!("rydshift:lib:{krate}:"))
        .checked_add(count(format!("rydshift:lib:{krate}-")))
        .ok_or_else(|| format!("{}: more exports than a count holds", path.display()))
}

#[test]
fn the_packages_of_a_workspace_share_what_they_depend_on() -> Result<(), String> {
    let workspace = Workspace::new("workspace")?;
    let ran = workspace.build(&["--workspace"])?;
    // `base` is what a build of it makes, and a dependency of `app`, which are two. The binary of
    // `app` reaches `low` itself, so it has an island of its own, which holds the library. Each
    // package has `low` with features of its own, as a build of it alone has.
    let mut expected = counted(&[
        ("marks", Session::Host),
        ("far", Session::Dependency),
        ("far", Session::DependencyIsland),
        ("base", Session::Package),
        ("base", Session::PackageIsland),
        ("base", Session::Dependency),
        ("base", Session::DependencyIsland),
        ("tool", Session::Package),
        ("tool", Session::PackageIsland),
    ]);
    expected.insert(("app".to_owned(), Session::Package), 2);
    expected.insert(("app".to_owned(), Session::PackageIsland), 3);
    expected.insert(("low".to_owned(), Session::Dependency), 3);
    expected.insert(("low".to_owned(), Session::DependencyIsland), 3);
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
    for (script, printed) in [("app/bin/app.ts", "42 12\n"), ("tool/bin/tool.ts", "7\n")] {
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
    assert_eq!(workspace.build(&["-p", "base"])?, Sessions::new());
    // Nor is anything of either done again for the workspace: what is left is `app`, and what it
    // has `low` with.
    let mut left = counted(&[
        ("low", Session::Dependency),
        ("low", Session::DependencyIsland),
        ("base", Session::Dependency),
        ("base", Session::DependencyIsland),
    ]);
    left.insert(("app".to_owned(), Session::Package), 2);
    left.insert(("app".to_owned(), Session::PackageIsland), 3);
    assert_eq!(workspace.build(&["--workspace"])?, left);
    Ok(())
}

#[test]
fn a_path_is_refused_where_neither_crate_of_its_name_has_it() -> Result<(), String> {
    let workspace = Workspace::new("namesakes")?;
    write(
        &workspace.directory.join("work/rydshift.toml"),
        "backend = \"typescript\"\nislands = true\n\n[island]\nfunctions = [\"app::paired\", \"app::main\", \"app::lost\"]\n\n[translation.modules.\"app::nowhere\"]\nintegers = \"wrapping\"\n",
    )?;
    let ran = workspace.run(&["-p", "app"])?;
    let said = text(&ran.stderr);
    assert!(!ran.status.success(), "{said}");
    // `paired` is the library's and `main` the binary's.
    let errors: Vec<&str> = said
        .lines()
        .filter(|line| line.starts_with("error"))
        .collect();
    assert_eq!(
        errors,
        [
            "error: rydshift: `[island]` sets `app::lost` aside, and the crate has no function of that path",
            "error: rydshift: `[translation.modules.\"app::nowhere\"]` names no module of the crate",
        ]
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
