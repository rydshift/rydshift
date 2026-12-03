//! Text of the operating system and paths across an island's boundary: borrowed and owned, in
//! and out, changed through a mutable borrow, and bytes that are not UTF-8.

use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

fn joined(base: &Path, name: &str) -> PathBuf {
    set_aside!();
    base.join(name)
}

fn extension_of(path: &Path) -> Option<String> {
    set_aside!();
    path.extension()
        .map(|extension| extension.to_string_lossy().into_owned())
}

fn parent_of(path: &Path) -> Option<&Path> {
    set_aside!();
    path.parent()
}

fn renamed(path: &mut PathBuf, extension: &str) -> bool {
    set_aside!();
    path.set_extension(extension)
}

fn named(text: &OsStr) -> OsString {
    set_aside!();
    let mut owned = text.to_os_string();
    owned.push(".bak");
    owned
}

fn components(path: PathBuf) -> Vec<String> {
    set_aside!();
    path.components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect()
}

fn unspoken() -> PathBuf {
    set_aside!();
    PathBuf::from(OsString::from_vec(vec![b'd', 0xFF, b'/', b'x']))
}

pub fn main() {
    let base = Path::new("/srv/data");
    let mut file = joined(base, "report.txt");
    println!(
        "{} {}",
        file.display(),
        file.capacity() >= file.as_os_str().len()
    );
    println!(
        "{:?} {:?}",
        extension_of(&file),
        extension_of(Path::new("plain"))
    );
    println!("{:?} {:?}", parent_of(&file), parent_of(Path::new("/")));
    println!("{} {}", renamed(&mut file, "csv"), file.display());
    file.push("deeper");
    println!("{}", file.display());
    println!("{:?}", named(OsStr::new("notes")));
    println!("{:?}", components(PathBuf::from("a/./b/../c/")));
    let strange = unspoken();
    println!(
        "{:?} {:?} {}",
        strange,
        strange.file_name(),
        strange.to_str().is_none()
    );
    println!("{:?}", parent_of(&strange));
}
