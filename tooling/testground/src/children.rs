//! Covers: fixtures::child_processes.
//! `std::process`: children run to their end by `status` and `output`, their arguments,
//! environment, directory and streams; the wait status each ends with, read and shown; what a
//! finished child's `Output` holds; and the error each refusal gives.

use std::collections::BTreeMap;
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use std::process::{Command, ExitStatus, Output, Stdio};

fn shell(script: &str) -> Command {
    let mut command = Command::new("sh");
    command.arg("-c").arg(script);
    command
}

fn outputs() {
    let output = shell("echo out; echo err >&2; exit 3").output().unwrap();
    println!("{} {:?}", output.status, output.status);
    println!(
        "{:?} {} {:?}",
        output.status.code(),
        output.status.success(),
        output.status.signal()
    );
    println!(
        "{:?} {:?}",
        output.stdout,
        String::from_utf8_lossy(&output.stderr)
    );
    println!("{} {}", output.stdout.len(), output.stdout.capacity());
    println!("{output:?}");

    let bytes = shell("printf 'a\\377b'").output().unwrap();
    println!("{bytes:?}");
    let silent = shell("echo hidden; echo shown >&2")
        .stdout(Stdio::null())
        .output()
        .unwrap();
    println!("{:?} {:?}", silent.stdout, silent.stderr);
    let empty = Command::new("cat").stdin(Stdio::piped()).output().unwrap();
    println!("{:?} {}", empty.stdout, empty.status.success());
    let long = shell("i=0; while [ $i -lt 3000 ]; do echo line $i; i=$((i+1)); done")
        .output()
        .unwrap();
    println!("{} {:?}", long.stdout.len(), long.stdout.last());

    let copy = output.clone();
    println!("{} {}", copy == output, copy.stdout.capacity());
    let Output { status, stdout, .. } = copy;
    println!("{status} {stdout:?}");
    let made = Output {
        stdout: vec![104, 105],
        ..output.clone()
    };
    println!("{made:?} {}", made == output);
    let built = Output {
        stderr: Vec::new(),
        status: ExitStatus::default(),
        stdout: b"x".to_vec(),
    };
    println!("{built:?}");
}

fn statuses() {
    println!("before");
    let status = shell("echo inherited").status().unwrap();
    println!("{status} {}", status.success());
    let failed = Command::new("false").status().unwrap();
    println!("{failed} {:?} {}", failed.code(), failed.into_raw());
    let killed = shell("kill -TERM $$").status().unwrap();
    println!(
        "{killed} {:?} {:?} {}",
        killed.code(),
        killed.signal(),
        killed.core_dumped()
    );

    for raw in [0, 256, 0x8b, 0x137f, 0xffff, 0x7f, -1] {
        let status = ExitStatus::from_raw(raw);
        println!(
            "{status} | {status:?} | {:?} {:?} {:?} {} {}",
            status.code(),
            status.signal(),
            status.stopped_signal(),
            status.continued(),
            status.core_dumped()
        );
    }
    println!("{:?}", ExitStatus::default());
}

fn environments() {
    let printed = "printf '%s|%s|%s\\n' \"${ONLY-unset}\" \"${HOME-unset}\" \"${SECOND-unset}\"";
    let cleared = shell(printed)
        .env_clear()
        .env("ONLY", "1")
        .output()
        .unwrap();
    print!("{}", String::from_utf8_lossy(&cleared.stdout));
    let removed = shell(printed).env_remove("HOME").output().unwrap();
    print!("{}", String::from_utf8_lossy(&removed.stdout));
    let mut pairs = BTreeMap::new();
    pairs.insert("ONLY", String::from("from a map"));
    pairs.insert("SECOND", String::from("2"));
    let mapped = shell(printed).envs(&pairs).output().unwrap();
    print!("{}", String::from_utf8_lossy(&mapped.stdout));
    let listed = shell(printed)
        .envs(vec![("SECOND", "listed")])
        .output()
        .unwrap();
    print!("{}", String::from_utf8_lossy(&listed.stdout));

    let mut command = shell("pwd");
    command.current_dir("/");
    let directory = command.output().unwrap();
    print!("{}", String::from_utf8_lossy(&directory.stdout));
    println!(
        "{:?} {:?} {}",
        command.get_program(),
        command.get_current_dir(),
        command.get_env_clear()
    );

    let searched = Command::new("sh")
        .env("PATH", "/nonexistent")
        .arg("-c")
        .arg("true")
        .status()
        .map_err(|error| error.kind());
    println!("{searched:?}");
    let defaulted = Command::new("sh")
        .env_remove("PATH")
        .args(["-c", "echo found"])
        .output()
        .unwrap();
    print!("{}", String::from_utf8_lossy(&defaulted.stdout));
}

fn arguments() {
    let echoed = Command::new("echo")
        .args(vec!["a", "b c"])
        .args([PathBuf::from("/d")])
        .arg(String::from("e"))
        .output()
        .unwrap();
    print!("{}", String::from_utf8_lossy(&echoed.stdout));

    let mut command = Command::new("echo");
    command
        .arg("a b")
        .env("K", "v")
        .env_remove("GONE")
        .current_dir("/tmp")
        .stdout(Stdio::piped());
    println!("{command:?}");
    println!("{command:#?}");
    let mut cleared = Command::new("ls");
    cleared.env_clear().env("A", "1");
    println!("{cleared:?}");
    println!("{:?} {:?}", Stdio::inherit(), Stdio::null());
}

fn refusals() {
    let missing = Command::new("rydshift-no-such-program")
        .status()
        .unwrap_err();
    println!(
        "{} {:?} {:?}",
        missing,
        missing.kind(),
        missing.raw_os_error()
    );
    let nul = Command::new("echo").arg("a\0b").output().unwrap_err();
    println!("{nul} {:?}", nul.kind());
    let program = Command::new("ec\0ho").status().unwrap_err();
    println!("{program}");
    let named = Command::new("ec\0ho");
    println!("{:?}", named.get_program());
    let key = Command::new("echo").env("A\0B", "1").status().unwrap_err();
    println!("{key}");
    let directory = Command::new("true")
        .current_dir("/rydshift/no/such/directory")
        .status()
        .unwrap_err();
    println!("{:?} {:?}", directory.kind(), directory.raw_os_error());
    let refused = Command::new("/etc/passwd").status().unwrap_err();
    println!("{:?}", refused.kind());
}

pub fn main() {
    outputs();
    statuses();
    environments();
    arguments();
    refusals();
}
