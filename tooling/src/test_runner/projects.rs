//! The testground's projects: programs built as a user's would be and driven through what a user
//! drives, a page in each engine Playwright ships and an app through XCUITest. A project runs
//! for a back end that reaches its platform, on a host that has what it runs on, one at a time:
//! each builds through the workspace's target directory and serves on a port of its own.

use std::net::{Ipv4Addr, TcpListener};
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use rydshift_ir::host::HostPlatform;

use super::arguments::{Config, RunnerError};
use super::process::{BackEnd, process_failure, run_command};
use super::selection::Checks;

/// How long a step of a project may take: a translation, or every spec in three engines.
const PROJECT_TIMEOUT: Duration = Duration::from_secs(1800);

/// What a project runs on.
#[derive(Clone, Copy)]
enum Host {
    Any,
    MacOs,
}

impl Host {
    /// Whether this host is one the project runs on.
    const fn here(self) -> bool {
        match self {
            Host::Any => true,
            Host::MacOs => cfg!(target_os = "macos"),
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Host::Any => "any host",
            Host::MacOs => "macOS",
        }
    }
}

pub(super) struct Project {
    pub(super) name: &'static str,
    platform: HostPlatform,
    host: Host,
    /// The variable the project reads the port it serves on from, which the run gives a free one.
    port: Option<&'static str>,
    /// Each command, run from the workspace root, in order.
    steps: &'static [&'static [&'static str]],
}

const APPLE_TRANSPILE: &str = "tooling/testground/apple/scripts/transpile.ts";
const APPLE_TEST: &str = "tooling/testground/apple/scripts/test.ts";

/// A project of an Apple app: its crate translated, then the app driven by XCUITest.
const fn apple(name: &'static str, steps: &'static [&'static [&'static str]]) -> Project {
    Project {
        name,
        platform: HostPlatform::Apple,
        host: Host::MacOs,
        port: None,
        steps,
    }
}

pub(super) const PROJECTS: &[Project] = &[
    // The page, built with the runtime as its package, in Chromium, Firefox and WebKit.
    Project {
        name: "web",
        platform: HostPlatform::Web,
        host: Host::Any,
        port: Some("TESTGROUND_WEB_PORT"),
        steps: &[
            &[
                "deno",
                "run",
                "-A",
                "tooling/testground/web/scripts/transpile.ts",
            ],
            // The specs against the generated code's types and the packed runtime's.
            &[
                "deno",
                "run",
                "-A",
                "npm:typescript@7.0.2/tsc",
                "-p",
                "tooling/testground/web",
            ],
            &[
                "npx",
                "playwright",
                "test",
                "--config",
                "tooling/testground/web/playwright.config.ts",
            ],
        ],
    },
    apple(
        "apple/macos",
        &[
            &["deno", "run", "-A", APPLE_TRANSPILE, "appkit"],
            &["deno", "run", "-A", APPLE_TEST, "macos"],
        ],
    ),
    apple(
        "apple/ios",
        &[
            &["deno", "run", "-A", APPLE_TRANSPILE, "uikit"],
            &["deno", "run", "-A", APPLE_TEST, "ios"],
        ],
    ),
    apple(
        "apple/catalyst",
        &[
            &["deno", "run", "-A", APPLE_TRANSPILE, "uikit"],
            &["deno", "run", "-A", APPLE_TEST, "catalyst"],
        ],
    ),
    apple(
        "apple/swiftui-macos",
        &[
            &["deno", "run", "-A", APPLE_TRANSPILE, "swiftui"],
            &["deno", "run", "-A", APPLE_TEST, "swiftui-macos"],
        ],
    ),
    apple(
        "apple/swiftui-ios",
        &[
            &["deno", "run", "-A", APPLE_TRANSPILE, "swiftui"],
            &["deno", "run", "-A", APPLE_TEST, "swiftui-ios"],
        ],
    ),
    apple(
        "apple/swiftui-catalyst",
        &[
            &["deno", "run", "-A", APPLE_TRANSPILE, "swiftui"],
            &["deno", "run", "-A", APPLE_TEST, "swiftui-catalyst"],
        ],
    ),
];

pub(super) struct ProjectReport {
    pub(super) name: String,
    /// The step that failed and what it printed; `None` when every step passed.
    pub(super) problem: Option<String>,
}

/// Whether `back_end` reaches the platform of `project`.
pub(super) fn reaches(back_end: &BackEnd, project: &Project) -> bool {
    back_end.description.reaches.contains(&project.platform)
}

/// Runs each project `checks` covers that `back_end` reaches, saying of each this host cannot
/// run that it is not run.
pub(super) fn run_projects(
    root: &Path,
    back_end: &BackEnd,
    config: &Config,
    checks: &Checks<'_>,
) -> Result<Vec<ProjectReport>, RunnerError> {
    let mut reports = Vec::new();
    for project in PROJECTS
        .iter()
        .filter(|project| reaches(back_end, project) && checks.covers(project.name))
    {
        if !project.host.here() {
            println!(
                "project/{}: not run, as it runs on {}",
                project.name,
                project.host.name()
            );
            continue;
        }
        println!("project/{}: running", project.name);
        reports.push(ProjectReport {
            name: project.name.to_owned(),
            problem: run_project(root, project, config)?,
        });
    }
    Ok(reports)
}

/// Runs each step of `project`; what the first that failed printed.
fn run_project(
    root: &Path,
    project: &Project,
    config: &Config,
) -> Result<Option<String>, RunnerError> {
    let port = match project.port {
        Some(variable) => Some((variable, free_port()?)),
        None => None,
    };
    for step in project.steps {
        let Some((program, arguments)) = step.split_first() else {
            continue;
        };
        let mut command = Command::new(program);
        command.args(arguments);
        if let Some((variable, port)) = port {
            command.env(variable, port.to_string());
        }
        let output = run_command(command, root, PROJECT_TIMEOUT, config.verbose)?;
        if !output.status.success() || output.timed_out {
            return Ok(Some(format!(
                "`{}` failed\n{}",
                step.join(" "),
                process_failure(&output)
            )));
        }
    }
    Ok(None)
}

/// A port nothing listens on, for a project to serve on.
fn free_port() -> Result<u16, RunnerError> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .map_err(|error| RunnerError::io("failed to find a free port", error))?;
    let address = listener
        .local_addr()
        .map_err(|error| RunnerError::io("failed to read a bound port", error))?;
    Ok(address.port())
}
