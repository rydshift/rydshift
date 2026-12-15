//! Covers: fixtures::bin::binary_exec_replaces.
//! `CommandExt::exec` runs its program in place of the process: what the program writes is the
//! process's, and so is the status it ends with.

use std::os::unix::process::CommandExt;
use std::process::Command;

fn main() {
    println!("before");
    let error = Command::new("sh")
        .arg("-c")
        .arg("echo replaced; echo on standard error >&2; exit 7")
        .exec();
    println!("never: {error}");
}
