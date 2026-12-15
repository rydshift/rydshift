//! `CommandExt`'s `pre_exec`, `groups`, `process_group` and `chroot`, which set up a child before
//! its program runs: each closure run in the child in turn after its streams are in place, the
//! error a closure or a refused step gives, and what a command shows of each.

use std::io::{self, Write};
use std::os::unix::process::CommandExt;
use std::process::Command;

fn shell(script: &str) -> Command {
    let mut command = Command::new("sh");
    command.arg("-c").arg(script);
    command
}

fn closures() {
    let mut command = shell("echo program");
    let captured = String::from("captured");
    // SAFETY: each closure writes to standard output, which no other thread holds.
    unsafe {
        command.pre_exec(|| {
            println!("first");
            Ok(())
        });
        command.pre_exec(|| io::stdout().write_all(b"second\n"));
        command.pre_exec(move || {
            println!("{captured}");
            Ok(())
        });
    }
    let output = command.output().unwrap();
    println!("{:?}", String::from_utf8_lossy(&output.stdout));
    let again = command.output().unwrap();
    println!("{}", again.stdout == output.stdout);
    println!("{command:?}");

    let mut refused = shell("echo never");
    // SAFETY: the closure touches nothing.
    unsafe {
        refused.pre_exec(|| Err(io::Error::from_raw_os_error(13)));
    }
    let error = refused.status().unwrap_err();
    println!("{error} {:?}", error.kind());

    let mut custom = shell("echo never");
    // SAFETY: the closure touches nothing.
    unsafe {
        custom.pre_exec(|| Err(io::Error::other("custom")));
    }
    println!("{:?}", custom.status().unwrap_err().raw_os_error());
}

fn groups() {
    let leader = shell("kill -0 -$$ 2>/dev/null && echo leader || echo member")
        .process_group(0)
        .output()
        .unwrap();
    println!("{:?}", String::from_utf8_lossy(&leader.stdout));
    let joined = shell("true").process_group(1).status();
    println!("{:?}", joined.map_err(|error| error.kind()));

    let mut grouped = shell("true");
    grouped.groups(&[]);
    println!("{grouped:#?}");
    println!(
        "{:?}",
        grouped
            .status()
            .map(|status| status.success())
            .map_err(|error| error.kind())
    );

    let mut rooted = shell("pwd");
    rooted.chroot("/");
    println!("{rooted:?}");
    println!(
        "{:?}",
        rooted
            .output()
            .map(|output| output.stdout)
            .map_err(|error| error.kind())
    );
    let mut placed = shell("pwd");
    placed.current_dir("/tmp").chroot("/");
    println!("{placed:#?}");
}

pub fn main() {
    closures();
    groups();
}
