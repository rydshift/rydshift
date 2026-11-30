//! `release-swift <root> [--push]`: writes each Swift runtime, as the last commit has it, into a
//! checkout of its own repository under `target/mirrors/`, commits it there and tags the release,
//! which `pixi run release:swift` runs. Nothing leaves the machine without `--push`.
//!
//! SwiftPM takes a package from the root of a repository, which it clones whole, so a runtime is
//! released from a repository that holds it alone.

use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const REPOSITORIES: &str = "https://github.com/rydshift";
const BRANCH: &str = "main";

/// A runtime: its repository, which its package is named for, and its directory here.
struct Runtime {
    repository: &'static str,
    directory: &'static str,
}

const RUNTIMES: [Runtime; 2] = [
    Runtime {
        repository: "mirror-swift",
        directory: "mirror/swift",
    },
    Runtime {
        repository: "mirror-swift-aborting",
        directory: "mirror/swift-aborting",
    },
];

/// What a runtime's directory holds for this repository's gates alone.
const GATES: [&str; 2] = ["runtime.hash", "tests.hash"];

/// How git lists a symbolic link.
const LINK: &str = "120000 ";

/// Whether a release is pushed.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Push {
    Pushed,
    Kept,
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let (root, push) = match arguments.as_slice() {
        [root] => (root, Push::Kept),
        [root, flag] if flag == "--push" => (root, Push::Pushed),
        _ => {
            eprintln!("usage: pixi run release:swift [--push]");
            return ExitCode::FAILURE;
        }
    };
    for runtime in &RUNTIMES {
        if let Err(error) = release(runtime, Path::new(root), push) {
            eprintln!("release-swift: {}: {error}", runtime.repository);
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

fn release(runtime: &Runtime, root: &Path, push: Push) -> Result<(), String> {
    let checkout = checked_out(runtime, root)?;
    let tagged = git(&checkout, &["tag", "--list", VERSION])?;
    if !tagged.is_empty() {
        return Err(format!("{VERSION} is already released"));
    }
    git(&checkout, &["rm", "-rq", "--ignore-unmatch", "."])?;
    extract_runtime(runtime, root, &checkout)?;
    for gate in GATES {
        let path = checkout.join(gate);
        if path.exists() {
            std::fs::remove_file(&path)
                .map_err(|error| format!("cannot remove {}: {error}", path.display()))?;
        }
    }
    let license = git(root, &["show", "HEAD:LICENSE"])?;
    std::fs::write(checkout.join("LICENSE"), license)
        .map_err(|error| format!("cannot write the license: {error}"))?;
    git(&checkout, &["add", "--all"])?;
    git(&checkout, &["commit", "--quiet", "--message", VERSION])?;
    git(&checkout, &["tag", VERSION])?;
    match push {
        Push::Pushed => {
            git(&checkout, &["push", "--atomic", "origin", BRANCH, VERSION])?;
            println!("{}: pushed {VERSION}", runtime.repository);
        }
        Push::Kept => println!(
            "{}: {VERSION} in {}",
            runtime.repository,
            checkout.display()
        ),
    }
    Ok(())
}

/// A fresh checkout of the repository of `runtime`.
fn checked_out(runtime: &Runtime, root: &Path) -> Result<PathBuf, String> {
    let mirrors = root.join("target/mirrors");
    let checkout = mirrors.join(runtime.repository);
    if checkout.exists() {
        std::fs::remove_dir_all(&checkout)
            .map_err(|error| format!("cannot remove {}: {error}", checkout.display()))?;
    }
    std::fs::create_dir_all(&mirrors)
        .map_err(|error| format!("cannot make {}: {error}", mirrors.display()))?;
    let url = format!("{REPOSITORIES}/{}.git", runtime.repository);
    git(&mirrors, &["clone", "--quiet", &url, runtime.repository])?;
    git(&checkout, &["checkout", "--quiet", "-B", BRANCH])?;
    Ok(checkout)
}

/// Writes the files of `runtime` the last commit has into `checkout`.
fn extract_runtime(runtime: &Runtime, root: &Path, checkout: &Path) -> Result<(), String> {
    extract(root, Path::new(runtime.directory), checkout)?;
    // What a runtime shares with the other is a link to it, which its repository does not have.
    let listing = git(root, &["ls-tree", "-r", "HEAD", runtime.directory])?;
    for line in listing.lines().filter(|line| line.starts_with(LINK)) {
        let (_, link) = line
            .split_once('\t')
            .ok_or_else(|| format!("git ls-tree lists no path: {line}"))?;
        let target = git(root, &["show", &format!("HEAD:{link}")])?;
        let link = Path::new(link);
        let shared = normalized(&link.with_file_name("").join(target))?;
        let copied = checkout.join(
            link.strip_prefix(runtime.directory)
                .map_err(|error| format!("{}: {error}", link.display()))?,
        );
        std::fs::remove_file(&copied)
            .and_then(|()| std::fs::create_dir(&copied))
            .map_err(|error| format!("cannot replace {}: {error}", copied.display()))?;
        extract(root, &shared, &copied)?;
    }
    Ok(())
}

/// `path` without the `..` in it.
fn normalized(path: &Path) -> Result<PathBuf, String> {
    let mut plain = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => plain.push(part),
            Component::CurDir => {}
            Component::ParentDir if plain.pop() => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(format!("{} is outside the repository", path.display()));
            }
        }
    }
    Ok(plain)
}

/// Writes the files the last commit has in `directory` into `into`.
fn extract(root: &Path, directory: &Path, into: &Path) -> Result<(), String> {
    let tree = format!("HEAD:{}", directory.display());
    let mut archive = Command::new("git")
        .args(["archive", "--format=tar", &tree])
        .current_dir(root)
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| format!("cannot run git: {error}"))?;
    let files = archive
        .stdout
        .take()
        .ok_or("git archive writes to nothing")?;
    let extracted = Command::new("tar")
        .args(["-x", "-f", "-"])
        .current_dir(into)
        .stdin(files)
        .status()
        .map_err(|error| format!("cannot run tar: {error}"))?;
    let archived = archive
        .wait()
        .map_err(|error| format!("cannot wait for git: {error}"))?;
    if archived.success() && extracted.success() {
        Ok(())
    } else {
        Err(format!("cannot copy {}", directory.display()))
    }
}

/// What `git` prints, run in `directory`.
fn git(directory: &Path, arguments: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(arguments)
        .current_dir(directory)
        .output()
        .map_err(|error| format!("cannot run git: {error}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(format!(
            "git {}: {}",
            arguments.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}
