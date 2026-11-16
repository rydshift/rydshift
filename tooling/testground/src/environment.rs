//! Covers: fixtures::env_access.
//! The process's environment: variables set, read, read as operating-system text and removed,
//! what reading one gives when it is absent or not UTF-8, the paths a variable lists split and
//! joined, and the iterators over the arguments and variables, written as Rust writes them.

use std::env::{self, VarError};
use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::PathBuf;

const KEY: &str = "RYDSHIFT_FIXTURE_ENV";

fn variables() {
    // SAFETY: the fixture runs on one thread, which nothing else reads the environment on.
    unsafe {
        env::set_var(KEY, "first");
    }
    println!("{:?}", env::var(KEY));
    println!("{:?}", env::var_os(KEY));
    // SAFETY: as above.
    unsafe {
        env::set_var(KEY, "second value");
    }
    println!(
        "{:?} {:?}",
        env::var(KEY),
        env::var(KEY).map(|value| value.len())
    );
    let ours: Vec<(String, String)> = env::vars().filter(|(key, _)| key == KEY).collect();
    println!("{ours:?}");
    let ours_os: Vec<(OsString, OsString)> = env::vars_os().filter(|(key, _)| key == KEY).collect();
    println!("{ours_os:?}");
    // SAFETY: as above.
    unsafe {
        env::remove_var(KEY);
    }
    println!("{:?} {:?}", env::var(KEY), env::var_os(KEY));
}

fn errors() {
    let absent = env::var("RYDSHIFT_FIXTURE_ABSENT");
    println!("{absent:?}");
    if let Err(error) = &absent {
        println!("{error} | {error:?} | {error:>20}|");
    }
    let invalid = OsStr::from_bytes(&[0x66, 0x6f, 0xff, 0x6f]);
    // SAFETY: as above.
    unsafe {
        env::set_var(KEY, invalid);
    }
    let read = env::var(KEY);
    println!("{read:?}");
    if let Err(VarError::NotUnicode(text)) = &read {
        println!("{} {:?}", text.as_bytes().len(), text);
        println!("{}", VarError::NotUnicode(text.clone()));
    }
    println!("{:?}", env::var_os(KEY).map(OsStringExt::into_vec));
    // SAFETY: as above.
    unsafe {
        env::remove_var(KEY);
    }
}

fn listed_paths() {
    let listed: Vec<PathBuf> = env::split_paths("/usr/bin::/bin:relative/dir:").collect();
    println!("{listed:?}");
    println!("{:?}", env::split_paths(""));
    let joined = env::join_paths(["/a", "/b/c", "d"].iter());
    println!("{joined:?}");
    let refused = env::join_paths(["/a", "b:c"].iter());
    println!("{refused:?}");
    if let Err(error) = &refused {
        println!("{error} | {error:?}");
    }
    let mut paths = env::split_paths("/one:/two:/three");
    println!("{:?} {:?}", paths.next(), paths.size_hint());
}

fn iterators() {
    // How many follow the program's own path differs by where it runs, so only whether each
    // iterator says so of itself is written.
    let rest: Vec<String> = env::args().skip(1).collect();
    println!("{:?}", env::args().skip(1).size_hint().0 == rest.len());
    let rest_os: Vec<OsString> = env::args_os().skip(1).collect();
    println!("{}", rest_os.len() == rest.len());
    let first_is_path = env::args().next().is_some();
    println!("{first_is_path}");
}

pub fn main() {
    variables();
    errors();
    listed_paths();
    iterators();
}

/// A key with an `=` in it is no variable's name.
pub fn panic_case_set_var_key_with_equals() {
    // SAFETY: as above.
    unsafe {
        env::set_var("a=b", "value");
    }
}

/// Nor is an empty key.
pub fn panic_case_remove_var_empty_key() {
    // SAFETY: as above.
    unsafe {
        env::remove_var("");
    }
}

/// Nor one with a NUL in it.
pub fn panic_case_set_var_value_with_nul() {
    // SAFETY: as above.
    unsafe {
        env::set_var(KEY, "a\0b");
    }
}
