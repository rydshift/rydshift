//! An island's children are the host's: one started with a piped input and output, one whose
//! output goes to a file the island holds and whose input is read from one, one ended by a
//! signal, one that ends with a status of its own, one given an environment and a directory, and
//! a program that does not exist. A file duplicated reads where the island left it, the island's
//! process is the program's, and its scheduling priority is the host's.

use std::fs;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::process::ExitStatusExt;
use std::process::{Command, Stdio};

/// Makes a raw pointer, which is what sets the function around it aside.
macro_rules! set_aside {
    () => {
        let _ = std::ptr::null::<u8>().wrapping_add(0);
    };
}

/// What a step gave, or the kind of error it failed with.
fn shown<T: std::fmt::Debug>(result: io::Result<T>) -> String {
    match result {
        Ok(value) => format!("{value:?}"),
        Err(error) => format!("failed: {:?}", error.kind()),
    }
}

/// `echo`'s output and status.
pub fn island_output() -> String {
    set_aside!();
    shown(
        Command::new("echo")
            .args(["from", "a child"])
            .output()
            .map(|output| {
                (
                    output.status.to_string(),
                    String::from_utf8_lossy(&output.stdout).into_owned(),
                    output.stderr.len(),
                )
            }),
    )
}

/// Text through a child that changes its case, written to its input and read from its output.
pub fn island_piped() -> String {
    set_aside!();
    let piped = (|| -> io::Result<_> {
        let mut child = Command::new("tr")
            .args(["a-z", "A-Z"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let mut input = child.stdin.take().ok_or(io::ErrorKind::BrokenPipe)?;
        input.write_all(b"through a pipe\n")?;
        drop(input);
        let mut text = String::new();
        child
            .stdout
            .take()
            .ok_or(io::ErrorKind::BrokenPipe)?
            .read_to_string(&mut text)?;
        Ok((child.wait()?.success(), text))
    })();
    shown(piped)
}

/// A child that reads a file the island opened and writes to another, each from where the island
/// left it.
pub fn island_files(directory: &str) -> String {
    set_aside!();
    let written = (|| -> io::Result<_> {
        fs::create_dir_all(directory)?;
        let input_path = format!("{directory}/input.txt");
        let output_path = format!("{directory}/output.txt");
        fs::write(&input_path, "skipped|read by the child\n")?;
        let mut input = fs::File::open(&input_path)?;
        input.seek(SeekFrom::Start(8))?;
        let mut output = fs::File::create(&output_path)?;
        output.write_all(b"before the child: ")?;
        let status = Command::new("cat")
            .stdin(Stdio::from(input))
            .stdout(Stdio::from(output.try_clone()?))
            .status()?;
        output.write_all(b"after the child\n")?;
        drop(output);
        let text = fs::read_to_string(&output_path)?;
        fs::remove_dir_all(directory)?;
        Ok((status.success(), text))
    })();
    shown(written)
}

/// A child killed before it ends, and what its status says.
pub fn island_killed() -> String {
    set_aside!();
    let killed = (|| -> io::Result<_> {
        let mut child = Command::new("sleep").arg("30").spawn()?;
        let running = child.try_wait()?.is_none();
        child.kill()?;
        let status = child.wait()?;
        let again = child.kill().is_ok();
        Ok((
            running,
            status.to_string(),
            status.code(),
            status.signal(),
            status.success(),
            again,
        ))
    })();
    shown(killed)
}

/// A child that ends with a status of its own.
pub fn island_status() -> String {
    set_aside!();
    let ended = Command::new("sh")
        .args(["-c", "exit 3"])
        .status()
        .map(|status| {
            (
                status.to_string(),
                status.code(),
                status.signal(),
                status.into_raw(),
                status.success(),
            )
        });
    shown(ended)
}

/// A child given only the environment and the directory the command names.
pub fn island_environment() -> String {
    set_aside!();
    let given = Command::new("/bin/sh")
        .args(["-c", "echo \"$GREETING\" \"${HOME:-unset}\"; pwd"])
        .env_clear()
        .env("GREETING", "hello")
        .current_dir("/")
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).into_owned());
    shown(given)
}

/// A program by a path that does not exist, and one by a name no directory holds.
pub fn island_missing() -> String {
    set_aside!();
    format!(
        "{} {}",
        shown(
            Command::new("/nonexistent/rydshift-program")
                .spawn()
                .map(|_| ())
        ),
        shown(
            Command::new("rydshift-program-nowhere")
                .env("PATH", "/nonexistent")
                .spawn()
                .map(|_| ())
        ),
    )
}

/// A duplicate of a file, which shares its offset.
pub fn island_duplicate(directory: &str) -> String {
    set_aside!();
    let shared = (|| -> io::Result<_> {
        fs::create_dir_all(directory)?;
        let path = format!("{directory}/shared.txt");
        fs::write(&path, "first second")?;
        let mut file = fs::File::open(&path)?;
        let mut first = [0_u8; 6];
        file.read_exact(&mut first)?;
        let mut duplicate = file.try_clone()?;
        let mut rest = String::new();
        duplicate.read_to_string(&mut rest)?;
        let position = file.stream_position()?;
        fs::remove_dir_all(directory)?;
        Ok((String::from_utf8_lossy(&first).into_owned(), rest, position))
    })();
    shown(shared)
}

/// A directory of this run's own under the host's temporary one.
pub fn island_scratch(name: &str) -> String {
    set_aside!();
    std::env::temp_dir()
        .join(format!("rydshift-{name}-{}", std::process::id()))
        .to_string_lossy()
        .into_owned()
}

/// The island's process id.
pub fn island_process_id() -> u32 {
    set_aside!();
    std::process::id()
}

unsafe extern "C" {
    fn nice(increment: i32) -> i32;
}

/// The scheduling priority, moved by nothing.
pub fn island_priority() -> i32 {
    set_aside!();
    unsafe { nice(0) }
}

pub fn main() {
    let directory = island_scratch("processes");
    println!("output: {}", island_output());
    println!("piped: {}", island_piped());
    println!("files: {}", island_files(&directory));
    println!("killed: {}", island_killed());
    println!("status: {}", island_status());
    println!("environment: {}", island_environment());
    println!("missing: {}", island_missing());
    println!("duplicate: {}", island_duplicate(&directory));
    println!(
        "same process: {}",
        island_process_id() == std::process::id()
    );
    println!("priority: {}", island_priority());
}
