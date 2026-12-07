//! Covers: fixtures::os_paths.
//! Operating-system text and paths apart from the file system: built, boxed, taken apart into
//! components and ancestors, joined, given extensions, stripped, compared across their kinds,
//! hashed and written, invalid UTF-8 among them, and each panic their methods raise.

use std::collections::hash_map::DefaultHasher;
use std::ffi::{OsStr, OsString};
use std::hash::{Hash, Hasher};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Component, Path, PathBuf};

fn hashed<T: Hash + ?Sized>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn text() {
    let mut owned = OsString::with_capacity(4);
    owned.push("ab");
    owned.push(OsStr::new("cd"));
    println!("{owned:?} {} {}", owned.len(), owned.capacity() >= 4);
    let borrowed: &OsStr = &owned;
    println!(
        "{:?} {:?} {}",
        borrowed.to_str(),
        borrowed.to_string_lossy(),
        borrowed.is_empty()
    );
    let invalid = OsStr::from_bytes(b"x\xffy");
    println!(
        "{invalid:?} {:?} {}",
        invalid.to_str(),
        invalid.to_string_lossy()
    );
    println!("{}", invalid.display());
    let bytes = OsString::from_vec(vec![0x61, 0x80, 0x62]).into_vec();
    println!("{bytes:?}");
    println!(
        "{:?} {:?}",
        OsStr::new("Mixed").to_ascii_lowercase(),
        OsStr::new("Mixed").to_ascii_uppercase()
    );
    println!("{}", OsStr::new("ABC").eq_ignore_ascii_case("abc"));
    owned.clear();
    println!("{owned:?} {}", owned.is_empty());
}

fn components() {
    let path = Path::new("/usr/./local//bin/../lib.tar.gz");
    for component in path.components() {
        let shown = match component {
            Component::RootDir => String::from("root"),
            Component::CurDir => String::from("current"),
            Component::ParentDir => String::from("parent"),
            Component::Normal(name) => format!("normal {name:?}"),
            Component::Prefix(_) => String::from("prefix"),
        };
        println!("{shown}");
    }
    println!("{:?}", path.components());
    println!("{:?}", path.iter().collect::<Vec<_>>());
    println!("{:?}", path.components().rev().collect::<Vec<_>>());
    println!("{:?}", path.ancestors().collect::<Vec<_>>());
    println!(
        "{:?} {:?} {:?}",
        path.file_name(),
        path.file_stem(),
        path.extension()
    );
    println!("{:?} {:?}", path.file_prefix(), path.parent());
    println!(
        "{} {}",
        path.is_absolute(),
        Path::new("rel/a").is_relative()
    );
    println!("{} {}", path.has_root(), path.starts_with("/usr"));
    println!("{}", path.ends_with("lib.tar.gz"));
    let mut components = Path::new("a/b/c").components();
    components.next_back();
    println!("{:?} {:?}", components.as_path(), components);
    // A component is `Copy`: a copy whose name a binding replaces leaves the first as it was.
    if let Some(first) = Path::new("x/y").components().next() {
        let mut renamed = first;
        if let Component::Normal(ref mut name) = renamed {
            *name = std::ffi::OsStr::new("z");
        }
        println!("{first:?} {renamed:?}");
    }
}

fn built() {
    let mut path = PathBuf::from("/tmp");
    path.push("dir");
    path.push("file.txt");
    println!("{} {:?}", path.display(), path);
    println!("{}", path.set_extension("rs"));
    println!("{path:?}");
    path.set_file_name("other.tar.gz");
    println!("{path:?}");
    let popped = path.pop();
    println!("{popped} {path:?}");
    path.push("/absolute");
    println!("{path:?}");
    println!("{:?}", Path::new("a").join("b").join("../c"));
    println!("{:?}", Path::new("/a/b/c").strip_prefix("/a"));
    println!("{:?}", Path::new("/a/b/c").strip_prefix("/x"));
    if let Err(error) = Path::new("/a").strip_prefix("/b") {
        println!("{error} | {error:?}");
    }
    println!("{:?}", Path::new("file").with_extension("txt"));
    println!("{:?}", Path::new("dir/file.old").with_file_name("new"));
    let collected: PathBuf = ["one", "two", "three"].iter().collect();
    println!("{collected:?}");
    let mut extended = PathBuf::new();
    extended.extend(["x", "y"]);
    println!("{extended:?}");
    println!("{:?}", extended.into_os_string());
    let boxed: Box<Path> = Path::new("a/b").into();
    let boxed_text: Box<OsStr> = OsStr::new("os").into();
    println!("{:?} {:?}", boxed.clone(), boxed_text.clone());
}

fn compared() {
    let path = Path::new("/a/b");
    let buffer = PathBuf::from("/a/b");
    let text = OsStr::new("/a/b");
    println!("{} {} {}", path == buffer, buffer == *path, path == text);
    println!(
        "{} {}",
        Path::new("/a/./b") == Path::new("/a/b"),
        Path::new("a//b") == Path::new("a/b")
    );
    println!("{:?}", Path::new("/a/b").cmp(Path::new("/a/c")));
    println!("{:?}", Path::new("/a").partial_cmp(Path::new("/a/")));
    println!(
        "{}",
        hashed(Path::new("/a/./b")) == hashed(Path::new("/a/b"))
    );
    println!("{}", hashed(OsStr::new("x")) == hashed(OsStr::new("x")));
    println!(
        "[{:>10}] [{:<10}] [{:.3}]",
        Path::new("ab").display(),
        Path::new("cd").display(),
        Path::new("efghij").display()
    );
    println!("{:?}", Path::new("tab\there\"q\""));
}

pub fn main() {
    text();
    components();
    built();
    compared();
}

/// An extension with a separator in it is refused.
pub fn panic_case_set_extension_with_separator() {
    let mut path = PathBuf::from("file");
    path.set_extension("a/b");
}
