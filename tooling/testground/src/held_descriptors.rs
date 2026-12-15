//! Covers: fixtures::descriptors.
//! `std::os::fd` and `io::pipe`: descriptors owned, lent, numbered and converted; the traits of
//! descriptors through bounds, pointers, objects and the program's own impls; pipes written and
//! read across children; `is_terminal`; `fchown`; `CommandExt`'s `arg0`, `exec`, `uid`, `gid`
//! and `setsid`; a command's arguments and environment read back; and the signals `ChildExt`
//! sends.

use std::fmt::Debug;
use std::fs::File;
use std::io::{self, IsTerminal, PipeReader, PipeWriter, Read, Write};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, IntoRawFd, OwnedFd, RawFd};
use std::os::unix::fs::{MetadataExt, fchown};
use std::os::unix::process::{ChildExt, CommandExt, ExitStatusExt};
use std::process::{ChildStdout, Command, Stdio};
use std::rc::Rc;
use std::sync::Arc;

fn lent<T: AsFd>(value: T) -> RawFd {
    value.as_fd().as_raw_fd()
}

fn numbered<T: AsRawFd + ?Sized>(value: &T) -> RawFd {
    value.as_raw_fd()
}

fn remade<T: IntoRawFd + FromRawFd>(value: T) -> T {
    let raw = value.into_raw_fd();
    // SAFETY: `value` gave `raw` up, and nothing else owns it.
    unsafe { T::from_raw_fd(raw) }
}

fn terminal<T: IsTerminal>(value: &T) -> bool {
    value.is_terminal()
}

fn made<T: FromRawFd>(raw: RawFd) -> T {
    // SAFETY: the caller hands -1, which is refused before anything owns it.
    unsafe { T::from_raw_fd(raw) }
}

fn null() -> File {
    File::open("/dev/null").unwrap()
}

fn pipes() {
    let (mut reader, mut writer) = io::pipe().unwrap();
    writer.write_all(b"through a pipe").unwrap();
    drop(writer);
    let mut text = String::new();
    reader.read_to_string(&mut text).unwrap();
    println!("{text}");

    let (mut reader, writer) = io::pipe().unwrap();
    let copy = writer.try_clone().unwrap();
    println!("{}", copy.as_raw_fd() != writer.as_raw_fd());
    Command::new("echo")
        .arg("first")
        .stdout(writer)
        .status()
        .unwrap();
    Command::new("echo")
        .arg("second")
        .stdout(copy)
        .status()
        .unwrap();
    let mut both = String::new();
    reader.read_to_string(&mut both).unwrap();
    println!("{both:?}");

    let (reader, mut writer) = io::pipe().unwrap();
    let child = Command::new("tr")
        .arg("a-z")
        .arg("A-Z")
        .stdin(reader)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    writer.write_all(b"shouted\n").unwrap();
    drop(writer);
    let output = child.wait_with_output().unwrap();
    println!("{:?}", String::from_utf8_lossy(&output.stdout));

    let (reader, writer) = io::pipe().unwrap();
    (&writer).write_all(b"shared").unwrap();
    drop(writer);
    let mut shared = Vec::new();
    (&reader).read_to_end(&mut shared).unwrap();
    println!("{shared:?}");
}

fn numbers() {
    let file = null();
    let raw = file.as_raw_fd();
    println!("{}", raw == file.as_fd().as_raw_fd());
    let given = file.into_raw_fd();
    println!("{}", given == raw);
    // SAFETY: the file gave `given` up, and nothing else owns it.
    let again = unsafe { File::from_raw_fd(given) };
    // SAFETY: `again` owns the descriptor, and outlives every borrow of it.
    let borrowed = unsafe { BorrowedFd::borrow_raw(again.as_raw_fd()) };
    let copy = borrowed;
    println!(
        "{} {}",
        borrowed.as_raw_fd() == raw,
        copy.clone().as_raw_fd() == raw
    );
    let cloned = borrowed.try_clone_to_owned().unwrap();
    println!("{}", cloned.as_raw_fd() != raw);
    let mut reopened = File::from(cloned);
    let mut nothing = Vec::new();
    println!(
        "{} {nothing:?}",
        reopened.read_to_end(&mut nothing).unwrap()
    );
    let number: RawFd = 7;
    println!("{} {}", number.as_raw_fd(), number.into_raw_fd());
    // SAFETY: a `RawFd` made of a number owns nothing.
    println!("{}", unsafe { RawFd::from_raw_fd(9) });
    println!(
        "{:?} {:?} {:?}",
        io::stdin().as_fd(),
        io::stdout().as_fd(),
        io::stderr().lock().as_fd()
    );
    println!(
        "{} {} {}",
        io::stdin().lock().as_raw_fd(),
        io::stdout().lock().as_raw_fd(),
        io::stderr().as_raw_fd()
    );
}

fn conversions() {
    let (reader, writer) = io::pipe().unwrap();
    let owned_reader = OwnedFd::from(reader);
    let owned_writer: OwnedFd = writer.into();
    let reader = PipeReader::from(owned_reader);
    let mut writer = PipeWriter::from(owned_writer);
    writer.write_all(b"converted").unwrap();
    drop(writer);
    let mut text = String::new();
    (&reader).read_to_string(&mut text).unwrap();
    println!("{text}");

    let file = File::from(OwnedFd::from(null()));
    println!("{}", file.metadata().unwrap().is_file());
    let input: Stdio = OwnedFd::from(file).into();
    let output = Command::new("cat").stdin(input).output().unwrap();
    println!("{:?}", output.stdout);

    let mut child = Command::new("echo")
        .arg("handed on")
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let owned = OwnedFd::from(stdout);
    let mut again = ChildStdout::from(owned);
    let mut text = String::new();
    again.read_to_string(&mut text).unwrap();
    println!("{text:?} {}", child.wait().unwrap());

    let (reader, writer) = io::pipe().unwrap();
    let status = Command::new("echo")
        .arg("piped")
        .stdout(Stdio::from(writer))
        .status()
        .unwrap();
    let mut piped = String::new();
    PipeReader::from(OwnedFd::from(reader))
        .read_to_string(&mut piped)
        .unwrap();
    println!("{status} {piped:?}");
}

#[derive(Debug)]
struct Logged {
    file: File,
}

impl AsFd for Logged {
    fn as_fd(&self) -> BorrowedFd<'_> {
        println!("lent");
        self.file.as_fd()
    }
}

impl AsRawFd for Logged {
    fn as_raw_fd(&self) -> RawFd {
        println!("numbered");
        self.file.as_raw_fd()
    }
}

impl FromRawFd for Logged {
    unsafe fn from_raw_fd(fd: RawFd) -> Self {
        println!("made");
        Logged {
            // SAFETY: the caller hands a descriptor nothing else owns.
            file: unsafe { File::from_raw_fd(fd) },
        }
    }
}

impl IntoRawFd for Logged {
    fn into_raw_fd(self) -> RawFd {
        println!("given up");
        self.file.into_raw_fd()
    }
}

trait Handle: AsFd + Debug {}

impl Handle for File {}

#[expect(
    clippy::needless_borrows_for_generic_args,
    reason = "`AsFd` is reached through a `&mut` of a reference, which the fixture lends"
)]
fn bounds() {
    let file = null();
    let raw = file.as_raw_fd();
    println!("{} {}", lent(&file) == raw, lent(&mut &file) == raw);
    let boxed = Box::new(file);
    println!("{} {}", lent(&boxed) == raw, numbered(&boxed) == raw);
    let shared = Rc::new(*boxed);
    println!(
        "{} {}",
        lent(Rc::clone(&shared)) == raw,
        numbered(&shared) == raw
    );
    let file = Rc::into_inner(shared).unwrap();
    let atomic = Arc::new(file);
    println!(
        "{} {}",
        lent(Arc::clone(&atomic)) == raw,
        numbered(&*atomic) == raw
    );
    let file = Arc::into_inner(atomic).unwrap();
    let again = remade(file);
    println!("{}", again.as_raw_fd() == raw);
    let owned = remade(OwnedFd::from(again));
    println!("{}", owned.as_raw_fd() == raw);
    println!(
        "{} {} {} {}",
        terminal(&owned),
        terminal(&owned.as_fd()),
        terminal(&io::stdout()),
        terminal(&io::stderr().lock())
    );
    println!("{}", numbered(&5));

    let logged = Logged { file: null() };
    let raw = numbered(&logged);
    println!("{}", lent(&logged) == raw);
    let again = remade(logged);
    println!("{}", again.as_raw_fd() == raw);
    let object: &dyn AsFd = &again;
    println!("{}", object.as_fd().as_raw_fd() == raw);
}

fn objects() {
    let file = null();
    let raw = file.as_raw_fd();
    let lenders: Vec<Box<dyn AsFd>> =
        vec![Box::new(io::stdout()), Box::new(file.try_clone().unwrap())];
    for lender in &lenders {
        println!("{}", lender.as_fd().as_raw_fd() > 0);
    }
    let numbers: [&dyn AsRawFd; 2] = [&io::stderr(), &5];
    println!("{} {}", numbers[0].as_raw_fd(), numbers[1].as_raw_fd());
    let terminals: Vec<Box<dyn IsTerminal>> =
        vec![Box::new(file.try_clone().unwrap()), Box::new(io::stdout())];
    for asked in &terminals {
        println!("{}", asked.is_terminal());
    }
    let handle: Box<dyn Handle> = Box::new(file);
    println!(
        "{} {}",
        handle.as_fd().as_raw_fd() == raw,
        lent(&*handle) == raw
    );
    let given: Box<dyn IntoRawFd> = Box::new(OwnedFd::from(null()));
    drop(given);
}

fn owners() {
    let path = std::env::temp_dir().join(format!("rydshift-descriptors-{}", std::process::id()));
    let file = File::create(&path).unwrap();
    println!("{:?}", fchown(&file, None, None));
    println!("{:?}", fchown(file.as_fd(), None, None));
    let metadata = file.metadata().unwrap();
    println!(
        "{:?}",
        fchown(&file, Some(metadata.uid()), Some(metadata.gid()))
    );
    let output = Command::new("id")
        .arg("-u")
        .uid(metadata.uid())
        .gid(metadata.gid())
        .output()
        .unwrap();
    println!(
        "{}",
        String::from_utf8_lossy(&output.stdout).trim() == metadata.uid().to_string()
    );
    drop(file);
    std::fs::remove_file(&path).unwrap();
}

fn commands() {
    let mut command = Command::new("sh");
    command
        .arg0("renamed")
        .arg("-c")
        .arg("echo $0 $B")
        .env("B", "2")
        .env_remove("A")
        .current_dir("/");
    println!("{:?}", command.get_args().collect::<Vec<_>>());
    let mut args = command.get_args();
    println!("{args:?} {}", args.len());
    args.next();
    println!("{args:?} {:?}", args.size_hint());
    println!("{:?}", command.get_envs().collect::<Vec<_>>());
    let mut envs = command.get_envs();
    println!("{envs:?} {}", envs.len());
    envs.next();
    println!("{envs:?}");
    println!("{command:?}");
    println!("{command:#?}");
    let output = command.output().unwrap();
    println!("{:?}", String::from_utf8_lossy(&output.stdout));

    let session = Command::new("sh")
        .arg("-c")
        .arg("kill -0 -$$ 2>/dev/null && echo leader || echo member")
        .setsid(true)
        .output()
        .unwrap();
    println!("{:?}", String::from_utf8_lossy(&session.stdout));
    let member = Command::new("sh")
        .arg("-c")
        .arg("kill -0 -$$ 2>/dev/null && echo leader || echo member")
        .output()
        .unwrap();
    println!("{:?}", String::from_utf8_lossy(&member.stdout));

    let failed = Command::new("rydshift-no-such-program").exec();
    println!("{:?} {:?}", failed.kind(), failed.raw_os_error());
}

fn signals() {
    let mut child = Command::new("sleep").arg("10").spawn().unwrap();
    child.send_signal(15).unwrap();
    let status = child.wait().unwrap();
    println!("{status} {:?}", status.signal());
    println!("{:?}", child.send_signal(9));
    println!("{:?}", child.send_process_group_signal(9));

    let mut leader = Command::new("sleep")
        .arg("10")
        .setsid(true)
        .spawn()
        .unwrap();
    leader.send_process_group_signal(15).unwrap();
    println!("{}", leader.wait().unwrap());
    let mut group = Command::new("sh")
        .arg("-c")
        .arg("sleep 10; echo late")
        .setsid(true)
        .spawn()
        .unwrap();
    group.kill_process_group().unwrap();
    println!("{}", group.wait().unwrap());

    let mut lone = Command::new("sleep").arg("10").spawn().unwrap();
    println!(
        "{:?}",
        lone.send_process_group_signal(15)
            .map_err(|error| error.raw_os_error())
    );
    lone.kill().unwrap();
    println!("{}", lone.wait().unwrap());
}

pub fn main() {
    pipes();
    numbers();
    conversions();
    bounds();
    objects();
    owners();
    commands();
    signals();
}

pub fn panic_case_file_from_minus_one() {
    // SAFETY: -1 is refused before anything owns it.
    let _file = unsafe { File::from_raw_fd(-1) };
}

pub fn panic_case_owned_from_minus_one() {
    // SAFETY: -1 is refused before anything owns it.
    let _owned = unsafe { OwnedFd::from_raw_fd(-1) };
}

pub fn panic_case_pipe_from_minus_one() {
    // SAFETY: -1 is refused before anything owns it.
    let _writer = unsafe { PipeWriter::from_raw_fd(-1) };
}

pub fn panic_case_stdio_from_minus_one() {
    // SAFETY: -1 is refused before anything owns it.
    let _stdio = unsafe { Stdio::from_raw_fd(-1) };
}

pub fn panic_case_borrowed_minus_one() {
    // SAFETY: -1 is refused before anything borrows it.
    let _borrowed = unsafe { BorrowedFd::borrow_raw(-1) };
}

pub fn panic_case_bound_minus_one() {
    let _owned: OwnedFd = made(-1);
}

pub fn panic_case_program_impl_minus_one() {
    let _logged: Logged = made(-1);
}
