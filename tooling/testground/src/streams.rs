//! Covers: fixtures::standard_streams.
//! The standard streams: what a write to standard output takes of a line, of a tail past its
//! buffer, and of what `write_fmt` writes piece by piece; a lock of it; and standard input, the
//! runner's three lines, read a line at a time, by its lines, through its lock and to its end.

use std::io::{self, BufRead, Read, Write};

#[expect(
    clippy::write_literal,
    reason = "the fixture writes a literal through a format string, as the standard streams format it"
)]
#[expect(
    clippy::print_with_newline,
    reason = "the fixture prints a line through `print!`, as a stream writes what it is handed"
)]
fn output() -> io::Result<()> {
    let mut out = io::stdout();
    let line = out.write(b"a whole line\nand the start of another")?;
    out.flush()?;
    println!();
    println!("{line}");
    let long = vec![b'x'; 1500];
    let taken = out.write(&long)?;
    out.write_all(b"\n")?;
    println!("{taken}");
    let mut locked = out.lock();
    writeln!(locked, "{} {:>5}|", "locked", 42)?;
    locked.write_fmt(format_args!("pieces {} {}\n", 1, 'b'))?;
    drop(locked);
    print!("no newline yet");
    print!(", then one\n");
    eprintln!("to standard error");
    io::stderr().write_all(b"raw error\n")?;
    Ok(())
}

fn input() -> io::Result<()> {
    let mut line = String::new();
    let read = io::stdin().read_line(&mut line)?;
    println!("{read} {line:?}");
    let mut locked = io::stdin().lock();
    println!("{:?}", locked.fill_buf().map(<[u8]>::len));
    let mut next = Vec::new();
    let until = locked.read_until(b'\n', &mut next)?;
    println!("{until} {:?}", String::from_utf8_lossy(&next));
    drop(locked);
    let lines: Vec<String> = io::stdin().lines().collect::<Result<_, _>>()?;
    println!("{lines:?}");
    let mut rest = Vec::new();
    println!(
        "{:?}",
        io::stdin()
            .lock()
            .read_to_end(&mut rest)
            .map(|count| (count, rest.len()))
    );
    let mut after = String::new();
    println!("{:?} {after:?}", io::stdin().read_line(&mut after));
    Ok(())
}

pub fn main() {
    println!("{:?}", output());
    println!("{:?}", input());
}
