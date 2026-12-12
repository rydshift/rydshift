//! An island function is the one the program has where it asks which system it is compiled for:
//! the island of a program analysed for a unix is compiled as unix's, whichever target the
//! island's own is, in functions chosen by a cfg, in a `cfg!`, in a macro's arms and in what a
//! system's own extensions of a file say.

use std::fs;
use std::io;

/// Makes a raw pointer, which is what sets the function around it aside.
macro_rules! set_aside {
    () => {
        let _ = std::ptr::null::<u8>().wrapping_add(0);
    };
}

/// Chosen by a macro's arms, which the crate's own source writes the cfgs of.
macro_rules! chosen {
    ($($name:literal if $predicate:meta;)*) => {{
        let mut names = Vec::new();
        $(
            #[cfg($predicate)]
            names.push($name);
        )*
        names
    }};
}

#[cfg(unix)]
fn family() -> &'static str {
    set_aside!();
    "unix"
}

#[cfg(not(unix))]
fn family() -> &'static str {
    set_aside!();
    "another"
}

/// A function only a system other than WASI has.
#[cfg(not(any(target_os = "wasi", target_family = "wasm")))]
pub fn island_native() -> &'static str {
    set_aside!();
    "native"
}

/// The family's function, and what `cfg!` and a macro's arms say of the system.
pub fn island_system() -> String {
    set_aside!();
    format!(
        "{} {} {} {:?}",
        family(),
        cfg!(any(unix, windows)),
        cfg!(any(
            target_os = "wasi",
            target_family = "wasm",
            target_env = "p2"
        )),
        chosen! {
            "unix" if target_family = "unix";
            "linux" if target_os = "linux";
            "macos" if target_os = "macos";
            "wasi" if target_os = "wasi";
            "wasm" if target_family = "wasm";
            "gnu" if target_env = "gnu";
        }
    )
}

/// Text that says what a predicate would, which is the text it is.
pub fn island_text() -> &'static str {
    set_aside!();
    "target_os = \"wasi\", target_family = \"wasm\""
}

/// The size, the mode and the change of a file, as the system's own extensions read them.
pub fn island_changed(path: &str) -> String {
    set_aside!();
    let read = (|| -> io::Result<_> {
        let metadata = fs::metadata(path)?;
        #[cfg(target_os = "linux")]
        let (size, mode) = {
            use std::os::linux::fs::MetadataExt;
            (metadata.st_size(), metadata.st_mode())
        };
        #[cfg(not(target_os = "linux"))]
        let (size, mode) = {
            use std::os::unix::fs::MetadataExt;
            (metadata.size(), metadata.mode())
        };
        #[cfg(unix)]
        let changed = {
            use std::os::unix::fs::MetadataExt;
            Some(metadata.ctime() > 0)
        };
        #[cfg(not(unix))]
        let changed: Option<bool> = None;
        Ok((size, mode & 0o170_000, changed))
    })();
    format!("{read:?}")
}

pub fn main() {
    println!("system: {}", island_system());
    println!("native: {}", island_native());
    println!("text: {}", island_text());
    let file = std::env::temp_dir().join(format!("rydshift-island-system-{}", std::process::id()));
    fs::write(&file, "seven b").unwrap();
    println!("changed: {}", island_changed(&file.to_string_lossy()));
    fs::remove_file(&file).unwrap();
    println!("missing: {}", island_changed("/rydshift/no/such/file"));
}
