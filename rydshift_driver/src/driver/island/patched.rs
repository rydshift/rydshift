//! Crates whose WASI code assumes less of the system than an island's host gives, compiled for a
//! widened WASI target as they are for unix: mio wakes a thread waiting on its poll through a
//! pipe, as unix's `poll(2)` selector does, and tokio's I/O driver is woken through it; tokio's
//! networking, files and threads are those of the second version of WASI, whose sockets the island
//! has; and dirs-sys finds the home directory and the user's directories as on unix. Each text
//! replaced is held to be in its file as often as it says, so a version written otherwise is
//! refused rather than compiled as it is.

use std::path::{Path, PathBuf};

use super::random::{crate_root, widened_wasi};
use super::session::value_of;

/// A text of a file under a crate's root directory, how often the file holds it, and what it
/// becomes.
struct Replacement {
    file: &'static [&'static str],
    from: &'static str,
    to: &'static str,
    times: usize,
}

const fn once(file: &'static [&'static str], from: &'static str, to: &'static str) -> Replacement {
    Replacement { file, from, to, times: 1 }
}

/// Mio's waker, which another thread wakes a poll through, and the pipe it is made of.
const MIO: [Replacement; 10] = [
    once(
        &["lib.rs"],
        "#[cfg(not(any(target_os = \"horizon\", target_os = \"wasi\")))]\nmod waker;",
        "#[cfg(not(target_os = \"horizon\"))]\nmod waker;",
    ),
    once(
        &["lib.rs"],
        "#[cfg(not(any(target_os = \"horizon\", target_os = \"wasi\")))]\npub use waker::Waker;",
        "#[cfg(not(target_os = \"horizon\"))]\npub use waker::Waker;",
    ),
    Replacement {
        file: &["poll.rs"],
        from: "#[cfg(all(debug_assertions, not(any(target_os = \"wasi\", target_os = \"horizon\"))))]",
        to: "#[cfg(all(debug_assertions, not(target_os = \"horizon\")))]",
        times: 6,
    },
    once(
        &["sys", "unix", "mod.rs"],
        "        all(target_os = \"wasi\", target_env = \"p1\")\n    ), path = \"waker/pipe.rs\")]\n    #[cfg_attr(any(target_os = \"horizon\", all(target_os = \"wasi\", not(target_env = \"p1\"))), path = \"waker/single_threaded.rs\")]",
        "        target_os = \"wasi\"\n    ), path = \"waker/pipe.rs\")]\n    #[cfg_attr(target_os = \"horizon\", path = \"waker/single_threaded.rs\")]",
    ),
    once(
        &["sys", "unix", "mod.rs"],
        "            target_os = \"cygwin\",\n        ),\n        not(target_os = \"hermit\"),\n        not(target_os = \"wasi\"),\n    ))]\n    pub(crate) mod pipe;",
        "            target_os = \"cygwin\",\n            target_os = \"wasi\",\n        ),\n        not(target_os = \"hermit\"),\n    ))]\n    pub(crate) mod pipe;",
    ),
    once(
        &["sys", "unix", "pipe.rs"],
        "    Ok(fds)\n}",
        "    #[cfg(target_os = \"wasi\")]\n    unsafe {\n        extern \"C\" {\n            fn pipe2(fds: *mut RawFd, flags: libc::c_int) -> libc::c_int;\n        }\n        if pipe2(fds.as_mut_ptr(), libc::O_NONBLOCK) != 0 {\n            return Err(io::Error::last_os_error());\n        }\n    }\n\n    Ok(fds)\n}",
    ),
    once(
        &["sys", "unix", "selector", "poll.rs"],
        "    #[cfg(not(any(target_os = \"horizon\", target_os = \"wasi\")))]\n    pub fn wake(&self, token: Token) -> io::Result<()> {\n        self.state.wake(token)",
        "    #[cfg(not(target_os = \"horizon\"))]\n    pub fn wake(&self, token: Token) -> io::Result<()> {\n        self.state.wake(token)",
    ),
    once(
        &["sys", "unix", "selector", "poll.rs"],
        "    #[cfg(not(any(target_os = \"horizon\", target_os = \"wasi\")))]\n    pub fn wake(&self, token: Token) -> io::Result<()> {\n        self.pending_wake_token",
        "    #[cfg(not(target_os = \"horizon\"))]\n    pub fn wake(&self, token: Token) -> io::Result<()> {\n        self.pending_wake_token",
    ),
    once(
        &["sys", "unix", "selector", "poll.rs"],
        "#[cfg(not(any(target_os = \"wasi\", target_os = \"horizon\")))]\n#[derive(Debug)]\npub(crate) struct Waker {",
        "#[cfg(not(target_os = \"horizon\"))]\n#[derive(Debug)]\npub(crate) struct Waker {",
    ),
    once(
        &["sys", "unix", "selector", "poll.rs"],
        "#[cfg(not(any(target_os = \"wasi\", target_os = \"horizon\")))]\nimpl Waker {",
        "#[cfg(not(target_os = \"horizon\"))]\nimpl Waker {",
    ),
];

/// Tokio's features of WebAssembly that WASI's second version has, its I/O driver's waker, and
/// what it leaves out on WASI alone.
const TOKIO: [Replacement; 6] = [
    once(
        &["lib.rs"],
        "    not(tokio_unstable),\n    target_family = \"wasm\",\n    not(target_os = \"emscripten\"),\n",
        "    not(tokio_unstable),\n    target_family = \"wasm\",\n    not(target_os = \"emscripten\"),\n    not(target_os = \"wasi\"),\n",
    ),
    once(
        &["runtime", "io", "driver.rs"],
        "    #[cfg(not(target_os = \"wasi\"))]\n    waker: mio::Waker,",
        "    waker: mio::Waker,",
    ),
    once(
        &["runtime", "io", "driver.rs"],
        "        #[cfg(not(target_os = \"wasi\"))]\n        let waker = mio::Waker::new(",
        "        let waker = mio::Waker::new(",
    ),
    once(
        &["runtime", "io", "driver.rs"],
        "            #[cfg(not(target_os = \"wasi\"))]\n            waker,\n",
        "            waker,\n",
    ),
    once(
        &["runtime", "io", "driver.rs"],
        "        #[cfg(not(target_os = \"wasi\"))]\n        self.waker.wake()",
        "        self.waker.wake()",
    ),
    once(
        &["macros", "cfg.rs"],
        "macro_rules! cfg_not_wasi {\n    ($($item:item)*) => {\n        $(\n            #[cfg(not(target_os = \"wasi\"))]\n            $item",
        "macro_rules! cfg_not_wasi {\n    ($($item:item)*) => {\n        $(\n            $item",
    ),
];

/// dirs-sys's home directory, which is the standard library's, and the user's directories, read
/// as unix reads them.
const DIRS_SYS: [Replacement; 4] = [
    once(
        &["lib.rs"],
        "#[cfg(all(unix, not(target_os = \"redox\")))]\npub use self::target_unix_not_redox::home_dir;",
        "#[cfg(all(unix, not(target_os = \"redox\")))]\npub use self::target_unix_not_redox::home_dir;\n\n#[cfg(target_os = \"wasi\")]\npub fn home_dir() -> Option<PathBuf> {\n    std::env::home_dir()\n}",
    ),
    once(
        &["lib.rs"],
        "#[cfg(all(unix, not(any(target_os = \"macos\", target_os = \"ios\"))))]\nmod xdg_user_dirs;",
        "#[cfg(any(target_os = \"wasi\", all(unix, not(any(target_os = \"macos\", target_os = \"ios\")))))]\nmod xdg_user_dirs;",
    ),
    once(
        &["lib.rs"],
        "#[cfg(all(unix, not(any(target_os = \"macos\", target_os = \"ios\"))))]\nmod target_unix_not_mac {",
        "#[cfg(any(target_os = \"wasi\", all(unix, not(any(target_os = \"macos\", target_os = \"ios\")))))]\nmod target_unix_not_mac {",
    ),
    once(
        &["lib.rs"],
        "#[cfg(all(unix, not(any(target_os = \"macos\", target_os = \"ios\"))))]\npub use self::target_unix_not_mac::{user_dir, user_dirs};",
        "#[cfg(any(target_os = \"wasi\", all(unix, not(any(target_os = \"macos\", target_os = \"ios\")))))]\npub use self::target_unix_not_mac::{user_dir, user_dirs};",
    ),
];

/// The replacements of the crate cargo names `name`, which an island compiles for a widened WASI
/// target.
fn replacements(name: &str) -> &'static [Replacement] {
    match name {
        "mio" => &MIO,
        "tokio" => &TOKIO,
        "dirs_sys" => &DIRS_SYS,
        _ => &[],
    }
}

/// What a crate is compiled with in place of its files: each file's replacements.
pub(super) struct Patched {
    pub root: PathBuf,
    pub files: Vec<(PathBuf, Vec<(&'static str, &'static str, usize)>)>,
}

/// The patches of the crate these rustc arguments compile, where they compile it for a widened
/// WASI target; nothing for any other crate or target.
pub(super) fn patched(args: &[String]) -> Result<Option<Patched>, String> {
    let name = value_of(args, "--crate-name").unwrap_or_default();
    let replacements = replacements(name);
    if replacements.is_empty() || !widened_wasi(args)? {
        return Ok(None);
    }
    let root = crate_root(args, name)?;
    let directory = root.parent().unwrap_or(Path::new("."));
    let mut files: Vec<(PathBuf, Vec<(&'static str, &'static str, usize)>)> = Vec::new();
    for replacement in replacements {
        let file = replacement
            .file
            .iter()
            .fold(directory.to_path_buf(), |path, part| path.join(part));
        let edit = (replacement.from, replacement.to, replacement.times);
        match files.iter_mut().find(|(path, _)| *path == file) {
            Some((_, edits)) => edits.push(edit),
            None => files.push((file, vec![edit])),
        }
    }
    Ok(Some(Patched { root, files }))
}

/// `text`, the file `file` of a crate, with `edits` made in it: each text replaced is in it as
/// often as the edit says.
pub(super) fn replaced(
    mut text: String,
    file: &Path,
    edits: &[(&'static str, &'static str, usize)],
) -> Result<String, String> {
    for (from, to, times) in edits {
        let found = text.matches(from).count();
        if found != *times {
            return Err(format!(
                "rydshift: {} {}'s {} holds {found} of a text the island replaces, not {times}: the island knows another version of the crate",
                std::env::var("CARGO_PKG_NAME").unwrap_or_default(),
                std::env::var("CARGO_PKG_VERSION").unwrap_or_default(),
                file.display()
            ));
        }
        text = text.replace(from, to);
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{DIRS_SYS, MIO, TOKIO, replaced, replacements};

    #[test]
    fn each_patched_crate_names_its_replacements() {
        assert_eq!(replacements("mio").len(), MIO.len());
        assert_eq!(replacements("tokio").len(), TOKIO.len());
        assert_eq!(replacements("dirs_sys").len(), DIRS_SYS.len());
        assert!(replacements("serde").is_empty());
    }

    #[test]
    fn a_text_is_replaced_as_often_as_the_edit_says() {
        let file = Path::new("lib.rs");
        assert_eq!(
            replaced("a b a".to_owned(), file, &[("a", "c", 2)]),
            Ok("c b c".to_owned())
        );
        let refused = replaced("a b a".to_owned(), file, &[("a", "c", 1)]);
        assert!(refused.is_err_and(|error| error.contains("holds 2 of a text")));
        assert!(replaced("a b".to_owned(), file, &[("d", "c", 1)]).is_err());
    }
}
