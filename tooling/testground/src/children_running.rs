//! Covers: fixtures::running_children.
//! `std::process`: children that run beside the program, started by `spawn`: what it writes to
//! their input and reads of their output as they run, one child's output another's input, files
//! and the program's own standard streams given to them, `try_wait`, `kill` and `wait`, what
//! drops with a `Child`, and what every type of them shows.

use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, IoSlice, IoSliceMut, Read, Seek, SeekFrom, Write};
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use std::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command, Output, Stdio};

fn shell(script: &str) -> Command {
    let mut command = Command::new("sh");
    command.arg("-c").arg(script);
    command
}

fn piped(script: &str) -> Child {
    shell(script)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

/// What the child answers each line it is sent, asked while it runs.
fn conversation() {
    let mut child = piped("while read line; do echo \"<$line>\"; done; echo over >&2; exit 4");
    println!("{}", child.id() > 0);
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut input = child.stdin.take().unwrap();
    for word in ["one", "two words", "three"] {
        writeln!(input, "{word}").unwrap();
        println!("{:?}", lines.next().unwrap().unwrap());
    }
    println!("{:?}", child.try_wait().unwrap());
    drop(input);
    println!("{}", lines.next().is_none());
    let mut error = String::new();
    child
        .stderr
        .as_mut()
        .unwrap()
        .read_to_string(&mut error)
        .unwrap();
    let status = child.wait().unwrap();
    println!("{error:?} {status} {:?}", child.try_wait().unwrap());
    println!(
        "{} {:?}",
        child.wait().unwrap() == status,
        child.kill().is_ok()
    );
}

/// The reads and writes of a pipe, each by its own method.
fn reads_and_writes() {
    let mut child = piped("cat");
    {
        // A shared borrow of the input writes as well.
        let input = child.stdin.as_ref().unwrap();
        let mut shared = input;
        shared.write_all(b"shared ").unwrap();
        println!("{:?}", shared.flush());
    }
    let input = child.stdin.as_mut().unwrap();
    println!("{}", input.is_write_vectored());
    let written = input
        .write_vectored(&[
            IoSlice::new(b"first "),
            IoSlice::new(b""),
            IoSlice::new(b"second"),
        ])
        .unwrap();
    println!("{written} {}", input.write(b"").unwrap());
    drop(child.stdin.take());
    let mut output = child.stdout.take().unwrap();
    let mut exact = [0; 7];
    output.read_exact(&mut exact).unwrap();
    println!(
        "{:?} {}",
        String::from_utf8_lossy(&exact),
        output.is_read_vectored()
    );
    println!("{}", output.read(&mut []).unwrap());
    let (mut left, mut right) = ([0; 4], [0; 4]);
    let count = output
        .read_vectored(&mut [IoSliceMut::new(&mut left), IoSliceMut::new(&mut right)])
        .unwrap();
    println!("{count} {left:?} {right:?}");
    let mut rest = Vec::new();
    println!("{} {rest:?}", output.read_to_end(&mut rest).unwrap());
    println!("{:?} {}", rest, output.read(&mut left).unwrap());
    let mut short = Vec::new();
    println!(
        "{}",
        child
            .stderr
            .as_mut()
            .unwrap()
            .read_to_end(&mut short)
            .unwrap()
    );
    println!("{}", child.wait().unwrap());
}

/// More than a pipe holds, through a child and back.
fn large() {
    let mut child = piped("wc -c");
    let mut input = child.stdin.take().unwrap();
    for _ in 0..50 {
        input.write_all(&[b'x'; 10_000]).unwrap();
    }
    drop(input);
    let Output { status, stdout, .. } = child.wait_with_output().unwrap();
    println!("{status} {:?}", String::from_utf8(stdout).unwrap().trim());

    let child =
        piped("i=0; while [ $i -lt 4000 ]; do echo out $i; echo err $i >&2; i=$((i+1)); done");
    let output = child.wait_with_output().unwrap();
    println!("{} {}", output.stdout.len(), output.stderr.len());
    println!(
        "{} {}",
        output.stdout.ends_with(b"out 3999\n"),
        output.stderr.ends_with(b"err 3999\n")
    );
}

/// What `wait_with_output` gives where only some streams, or none, are left in the child.
fn finished() {
    let child = shell("echo out; exit 2")
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    println!("{:?}", child.wait_with_output().unwrap());
    let child = shell("echo err >&2")
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    println!("{:?}", child.wait_with_output().unwrap());
    let child = shell("exit 1").spawn().unwrap();
    println!("{:?}", child.wait_with_output().unwrap());
    let mut child = piped("cat; echo done >&2");
    let mut kept = child.stdout.take().unwrap();
    child.stdin.as_mut().unwrap().write_all(b"kept").unwrap();
    println!("{:?}", child.wait_with_output().unwrap());
    println!("{}", io::read_to_string(&mut kept).unwrap());
}

/// A child's fields moved out one by one, the rest dropped where it ends.
#[expect(
    clippy::zombie_processes,
    reason = "a child whose fields are moved out can no longer be waited for"
)]
fn taken_apart() {
    let child = piped("cat; cat >/dev/null");
    let mut input: ChildStdin = child.stdin.unwrap();
    let mut output: ChildStdout = child.stdout.unwrap();
    input.write_all(b"moved").unwrap();
    drop(input);
    let mut text = String::new();
    output.read_to_string(&mut text).unwrap();
    println!("{text}");

    let Child { stdin, stderr, .. } = piped("echo seen >&2");
    println!("{}", stdin.is_some());
    let error: Option<ChildStderr> = stderr;
    println!("{:?}", io::read_to_string(error.unwrap()).unwrap());

    let mut child = piped("exit 0");
    if let Child {
        stdin: Some(input), ..
    } = &mut child
    {
        println!("{}", input.flush().is_ok());
    }
    child.stdout = None;
    println!("{:?} {}", child.stdout.is_none(), child.wait().unwrap());
}

/// One child's output as another's input, running at once.
fn connected() {
    let mut first = shell("printf 'b\\na\\nc\\n'")
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut second = Command::new("sort")
        .stdin(first.stdout.take().unwrap())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let third = shell("tr a-z A-Z")
        .stdin(Stdio::from(second.stdout.take().unwrap()))
        .output()
        .unwrap();
    println!("{:?}", String::from_utf8(third.stdout).unwrap());
    println!("{} {}", first.wait().unwrap(), second.wait().unwrap());

    // The input of one child is where another writes its errors.
    let mut reader = Command::new("cat")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let input = reader.stdin.take().unwrap();
    let wrote = shell("echo failure >&2").stderr(input).status().unwrap();
    println!("{wrote} {:?}", reader.wait_with_output().unwrap());

    let mut writer = shell("echo noise >&2; echo sound")
        .stderr(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let heard = Command::new("cat")
        .stdin(writer.stderr.take().unwrap())
        .output()
        .unwrap();
    println!("{:?} {}", heard.stdout, writer.wait().unwrap());
}

fn scratch() -> PathBuf {
    let base = std::env::temp_dir().join(format!("rydshift-children-{}", std::process::id()));
    std::fs::create_dir_all(&base).unwrap();
    base
}

/// Files as a child's streams: at the program's offset, which the child moves, and at the end of
/// one opened to append.
fn files() {
    let base = scratch();
    let path = base.join("log");
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(&path)
        .unwrap();
    file.write_all(b"program\n").unwrap();
    let status = shell("echo child")
        .stdout(file.try_clone().unwrap())
        .status()
        .unwrap();
    println!("{status} {}", file.stream_position().unwrap());
    file.write_all(b"again\n").unwrap();
    println!("{:?}", std::fs::read_to_string(&path).unwrap());

    // The child reads from where a seek left the file, and leaves it where it stopped.
    file.seek(SeekFrom::Start(8)).unwrap();
    let read = Command::new("head")
        .args(["-c", "5"])
        .stdin(file.try_clone().unwrap())
        .output()
        .unwrap();
    println!("{:?}", String::from_utf8(read.stdout).unwrap());
    file.seek(SeekFrom::Start(2)).unwrap();
    let read = Command::new("cat")
        .stdin(file.try_clone().unwrap())
        .output()
        .unwrap();
    println!(
        "{:?} {}",
        String::from_utf8(read.stdout).unwrap(),
        file.stream_position().unwrap()
    );

    // A write back at the start, where the child writes next.
    file.seek(SeekFrom::Start(0)).unwrap();
    let mut child = shell("printf PRO")
        .stdout(Stdio::from(file.try_clone().unwrap()))
        .spawn()
        .unwrap();
    println!(
        "{} {}",
        child.wait().unwrap(),
        file.stream_position().unwrap()
    );
    let mut rest = String::new();
    file.read_to_string(&mut rest).unwrap();
    println!("{rest:?}");
    drop(file);

    let append = OpenOptions::new().append(true).open(&path).unwrap();
    let both = append.try_clone().unwrap();
    let status = shell("echo out; echo err >&2")
        .stdout(append)
        .stderr(both)
        .status()
        .unwrap();
    println!("{status} {:?}", std::fs::read_to_string(&path).unwrap());

    let written = File::create(base.join("made")).unwrap();
    let mut command = shell("echo run");
    command.stdout(written);
    println!(
        "{} {}",
        command.status().unwrap(),
        command.status().unwrap()
    );
    drop(command);
    println!("{:?}", std::fs::read_to_string(base.join("made")).unwrap());

    // A file opened only to write cannot be read by the child it is given to.
    let refused = Command::new("cat")
        .stdin(File::create(base.join("made")).unwrap())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    println!("{}", refused.success());
    std::fs::remove_dir_all(&base).unwrap();
}

/// The program's own standard streams given by name, each in another's place.
fn standard_streams() {
    println!("before");
    println!(
        "{}",
        shell("echo to stdout")
            .stdout(io::stdout())
            .status()
            .unwrap()
    );
    println!(
        "{}",
        shell("echo through stderr >&2")
            .stderr(io::stdout())
            .status()
            .unwrap()
    );
    println!(
        "{}",
        shell("echo not here")
            .stdout(io::stderr())
            .status()
            .unwrap()
    );
}

/// What makes a `Stdio` by a `From` of the program's own.
enum Sent {
    Nowhere,
    To(File),
}

impl From<Sent> for Stdio {
    fn from(sent: Sent) -> Self {
        match sent {
            Sent::Nowhere => Self::null(),
            Sent::To(file) => file.into(),
        }
    }
}

fn given<Stream: Into<Stdio>>(stream: Stream) -> bool {
    shell("echo converted")
        .stdout(stream)
        .status()
        .unwrap()
        .success()
}

fn conversions() {
    let base = scratch();
    let path = base.join("sent");
    println!(
        "{} {}",
        given(Sent::Nowhere),
        given(Sent::To(File::create(&path).unwrap()))
    );
    println!("{:?}", std::fs::read_to_string(&path).unwrap());
    println!(
        "{} {}",
        given(Stdio::null()),
        given(File::create(&path).unwrap())
    );
    std::fs::remove_dir_all(&base).unwrap();
}

/// A child ended by a signal, and one that closed its input before it was written to.
fn ended() {
    let mut child = Command::new("sleep").arg("30").spawn().unwrap();
    println!("{:?}", child.try_wait().unwrap());
    child.kill().unwrap();
    let status = child.wait().unwrap();
    println!("{status} {:?} {}", status.signal(), child.kill().is_ok());

    let mut child = shell("exit 0").stdin(Stdio::piped()).spawn().unwrap();
    let mut input = child.stdin.take().unwrap();
    println!("{}", child.wait().unwrap());
    let error = input.write_all(b"too late").unwrap_err();
    println!("{error} {:?} {:?}", error.kind(), error.raw_os_error());

    let refused = Command::new("rydshift-no-such-program")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn();
    println!("{:?}", refused.map(|child| child.id()).unwrap_err());
    println!("{:?}", Command::new("a\0b").spawn().map(|child| child.id()));

    // The environment and the directory of a child that runs beside.
    let child = shell("echo $NAME; pwd")
        .env("NAME", "value")
        .current_dir("/")
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    println!("{:?}", child.wait_with_output().unwrap());
}

fn shown() {
    let mut child = piped("exit 0");
    println!("{child:?}");
    println!("{:?} {:?} {:?}", child.stdin, child.stdout, child.stderr);
    drop(child.stdin.take());
    println!("{child:#?}");
    println!("{}", child.wait().unwrap());
    println!("{:?}", Stdio::from(io::stdout()));
    let mut command = Command::new("true");
    command
        .stdin(Stdio::null())
        .stdout(io::stdout())
        .stderr(io::stderr());
    println!("{command:#?}");
}

pub fn main() {
    conversation();
    reads_and_writes();
    large();
    finished();
    taken_apart();
    connected();
    files();
    standard_streams();
    conversions();
    ended();
    shown();
}

struct Panicking;

impl From<Panicking> for Stdio {
    #[track_caller]
    fn from(_panicking: Panicking) -> Self {
        panic!("made of nothing")
    }
}

pub fn panic_case_stdin() {
    Command::new("true").stdin(Panicking);
}

pub fn panic_case_stdout() {
    Command::new("true").stdout(Panicking);
}

pub fn panic_case_stderr() {
    Command::new("true").stderr(Panicking);
}
