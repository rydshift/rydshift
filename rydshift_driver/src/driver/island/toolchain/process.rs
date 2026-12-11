//! The processes and pipes of an island's standard library, which its host keeps: unix's own
//! process code, whose children the host starts, waits on and signals (`hosted_process.rs.txt`),
//! and pipes made through the C library's `pipe2` (`hosted_pipe.rs.txt`). A descriptor is
//! duplicated through `F_DUPFD_CLOEXEC`, which the C library asks the host for.

use std::path::Path;

use super::host_errors::{read, replaced, under, write};

/// An edit's file, under the standard library's source, the text it replaces, which the file holds
/// once, and what it becomes.
type Edit = (&'static [&'static str], &'static str, &'static str);

const PROCESS: [&str; 5] = ["std", "src", "sys", "process", "mod.rs"];
const UNIX_PROCESS: [&str; 6] = ["std", "src", "sys", "process", "unix", "mod.rs"];
const COMMON: [&str; 6] = ["std", "src", "sys", "process", "unix", "common.rs"];
const OWNED: [&str; 5] = ["std", "src", "os", "fd", "owned.rs"];

/// What changes where, under the standard library's source.
pub(super) const EDITS: [Edit; 13] = [
    (
        &PROCESS,
        "    target_family = \"unix\" => {\n        mod unix;\n        use unix as imp;\n    }",
        "    any(target_family = \"unix\", target_os = \"wasi\") => {\n        mod unix;\n        use unix as imp;\n    }",
    ),
    (
        &PROCESS,
        "#[cfg(target_family = \"unix\")]\npub use imp::getppid;",
        "#[cfg(any(target_family = \"unix\", target_os = \"wasi\"))]\npub use imp::getppid;",
    ),
    (
        &PROCESS,
        "    target_os = \"windows\"\n))]\npub fn output(",
        "    target_os = \"windows\",\n    target_os = \"wasi\"\n))]\npub fn output(",
    ),
    (
        &PROCESS,
        "    target_os = \"windows\"\n)))]\npub use imp::output;",
        "    target_os = \"windows\",\n    target_os = \"wasi\"\n)))]\npub use imp::output;",
    ),
    (
        &UNIX_PROCESS,
        "    _ => {\n        mod unix;\n        use unix as imp;\n    }",
        "    target_os = \"wasi\" => {\n        mod hosted;\n        use hosted as imp;\n    }\n    _ => {\n        mod unix;\n        use unix as imp;\n    }",
    ),
    (
        &COMMON,
        "    _ => {\n        #[allow(unused_imports)]\n        pub use libc::{sigaddset, sigemptyset};\n    }",
        "    target_os = \"wasi\" => {}\n    _ => {\n        #[allow(unused_imports)]\n        pub use libc::{sigaddset, sigemptyset};\n    }",
    ),
    (
        &COMMON,
        "pub fn getpid() -> u32 {\n    unsafe { libc::getpid() as u32 }\n}\n\npub fn getppid() -> u32 {\n    unsafe { libc::getppid() as u32 }\n}",
        "#[cfg(not(target_os = \"wasi\"))]\npub fn getpid() -> u32 {\n    unsafe { libc::getpid() as u32 }\n}\n\n#[cfg(not(target_os = \"wasi\"))]\npub fn getppid() -> u32 {\n    unsafe { libc::getppid() as u32 }\n}\n\n#[cfg(target_os = \"wasi\")]\npub use super::hosted::{getpid, getppid};",
    ),
    (
        &["std", "src", "os", "unix", "process.rs"],
        "    #[cfg(not(target_os = \"espidf\"))]\n    fn kill_process_group(&mut self) -> io::Result<()> {\n        self.handle.send_process_group_signal(libc::SIGKILL)\n    }",
        "    #[cfg(not(any(target_os = \"espidf\", target_os = \"wasi\")))]\n    fn kill_process_group(&mut self) -> io::Result<()> {\n        self.handle.send_process_group_signal(libc::SIGKILL)\n    }\n\n    #[cfg(target_os = \"wasi\")]\n    fn kill_process_group(&mut self) -> io::Result<()> {\n        self.handle.kill_process_group()\n    }",
    ),
    (
        &["std", "src", "sys", "pipe", "mod.rs"],
        "    _ => {\n        mod unsupported;\n        pub use unsupported::{Pipe, pipe};\n    }",
        "    target_os = \"wasi\" => {\n        mod hosted;\n        pub use hosted::{Pipe, pipe};\n    }\n    _ => {\n        mod unsupported;\n        pub use unsupported::{Pipe, pipe};\n    }",
    ),
    (
        &OWNED,
        "#[cfg(not(any(\n    all(target_family = \"wasm\", not(target_os = \"emscripten\")),\n    target_env = \"sgx\",",
        "#[cfg(not(any(\n    all(target_family = \"wasm\", not(any(target_os = \"emscripten\", target_os = \"wasi\"))),\n    target_env = \"sgx\",",
    ),
    (
        &OWNED,
        "        all(target_family = \"wasm\", not(target_os = \"emscripten\")),\n        target_os = \"hermit\",\n        target_os = \"trusty\",\n        target_os = \"motor\"",
        "        all(target_family = \"wasm\", not(any(target_os = \"emscripten\", target_os = \"wasi\"))),\n        target_os = \"hermit\",\n        target_os = \"trusty\",\n        target_os = \"motor\"",
    ),
    (
        &OWNED,
        "        all(target_family = \"wasm\", not(target_os = \"emscripten\")),\n        target_os = \"hermit\",\n        target_os = \"trusty\"\n    ))]",
        "        all(target_family = \"wasm\", not(any(target_os = \"emscripten\", target_os = \"wasi\"))),\n        target_os = \"hermit\",\n        target_os = \"trusty\"\n    ))]",
    ),
    // `libc` declares no `F_DUPFD_CLOEXEC` for WASI: the island's C library numbers it as musl.
    (
        &OWNED,
        "        #[cfg(not(any(target_os = \"espidf\", target_os = \"vita\")))]\n        let cmd = libc::F_DUPFD_CLOEXEC;",
        "        #[cfg(not(any(target_os = \"espidf\", target_os = \"vita\", target_os = \"wasi\")))]\n        let cmd = libc::F_DUPFD_CLOEXEC;\n        #[cfg(target_os = \"wasi\")]\n        let cmd = 1030;",
    ),
];

/// The island's process module, beside unix's own, and its pipes.
pub(super) const PROCESS_SOURCE: &str = include_str!("hosted_process.rs.txt");
pub(super) const PIPE_SOURCE: &str = include_str!("hosted_pipe.rs.txt");

/// Makes the island's standard library under `library` start, wait on and signal processes and
/// make pipes through its host.
pub(super) fn hosted(library: &Path) -> Result<(), String> {
    for (parts, from, to) in EDITS {
        let file = under(library, parts);
        write(&file, &replaced(&read(&file)?, (from, to))?)?;
    }
    write(
        &under(
            library,
            &["std", "src", "sys", "process", "unix", "hosted.rs"],
        ),
        PROCESS_SOURCE,
    )?;
    write(
        &under(library, &["std", "src", "sys", "pipe", "hosted.rs"]),
        PIPE_SOURCE,
    )
}
