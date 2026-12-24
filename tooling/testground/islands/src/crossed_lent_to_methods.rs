//! Covers: fixtures_islands::island_lent_to_methods.
//! Generic island functions that lend a method of the program's a value to change which crosses
//! as bytes: the elements of a slice, as `Read::read` is lent a buffer, buffers of vectored io,
//! whose views the method may move, a vector it grows, text, a number, a record, an array, and
//! one that holds values of the program's. What the method left is there as it returns, its
//! capacity too, and where it panics. Buffers of vectored io are handed to a writer too.

use std::io::{self, BufRead, Read, Write};

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &raw const value;
        // SAFETY: the pointer is to a local that is alive.
        let _ = unsafe { pointer.read() };
    };
}

/// A reader of the program's that gives at most three bytes at a time, and fails once empty.
pub struct Drip {
    left: Vec<u8>,
    reads: u32,
}

impl Read for Drip {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.reads += 1;
        if self.left.is_empty() && self.reads > 6 {
            return Err(io::Error::other("the drip ran dry"));
        }
        let count = buffer.len().min(self.left.len()).min(3);
        for (place, byte) in buffer.iter_mut().zip(self.left.drain(..count)) {
            *place = byte;
        }
        Ok(count)
    }
}

/// Reads four bytes, then the rest of the source.
pub fn headed<Source: Read>(mut source: Source) -> io::Result<(u32, Vec<u8>)> {
    set_aside!();
    let mut head = [0_u8; 4];
    source.read_exact(&mut head)?;
    let mut rest = Vec::with_capacity(2);
    source.read_to_end(&mut rest)?;
    Ok((u32::from_be_bytes(head), rest))
}

/// Reads lines until an empty one.
pub fn lines<Source: BufRead>(source: &mut Source) -> io::Result<Vec<String>> {
    set_aside!();
    let mut lines = Vec::new();
    loop {
        let mut line = String::new();
        if source.read_line(&mut line)? == 0 || line.trim_end().is_empty() {
            return Ok(lines);
        }
        lines.push(line.trim_end().to_owned());
    }
}

/// Copies everything one of the program's readers gives to one of its writers.
pub fn poured<Source: Read, Target: Write>(
    source: &mut Source,
    target: &mut Target,
) -> io::Result<u64> {
    set_aside!();
    let copied = io::copy(source, target)?;
    writeln!(target, "!")?;
    Ok(copied)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reading {
    pub at: u64,
    pub label: String,
    pub samples: [i16; 3],
}

/// What the program fills in.
pub trait Filler {
    type Mark: std::fmt::Debug;

    fn number(&mut self, number: &mut u32);
    fn text(&mut self, text: &mut str);
    fn reading(&mut self, reading: &mut Reading);
    fn samples(&mut self, samples: &mut [f64; 2], flag: &mut bool) -> bool;
    fn readings(&mut self, readings: &mut [Reading]);
    fn grown(&mut self, bytes: &mut Vec<u8>);
    fn maybe(&mut self, value: &mut Option<String>);
    fn marks(&mut self, marks: &mut Vec<Self::Mark>);
    fn fails(&mut self, number: &mut u32);
}

#[derive(Debug)]
pub struct Marked(u8);

impl Drop for Marked {
    fn drop(&mut self) {
        println!("unmarked {}", self.0);
    }
}

pub struct Pen(u8);

impl Filler for Pen {
    type Mark = Marked;

    fn number(&mut self, number: &mut u32) {
        *number = *number * 2 + 1;
    }

    fn text(&mut self, text: &mut str) {
        text.make_ascii_uppercase();
    }

    fn reading(&mut self, reading: &mut Reading) {
        reading.at += 1;
        reading.label.push('!');
        reading.samples[2] = -7;
    }

    fn samples(&mut self, samples: &mut [f64; 2], flag: &mut bool) -> bool {
        samples.swap(0, 1);
        std::mem::replace(flag, samples[0] > 1.0)
    }

    fn readings(&mut self, readings: &mut [Reading]) {
        readings.reverse();
        for reading in readings {
            self.reading(reading);
        }
    }

    fn grown(&mut self, bytes: &mut Vec<u8>) {
        bytes.reserve_exact(40);
        bytes.extend_from_slice(b"grown");
    }

    fn maybe(&mut self, value: &mut Option<String>) {
        *value = match value.take() {
            Some(text) if text.len() > 3 => None,
            Some(text) => Some(text.repeat(2)),
            None => Some(String::from("some")),
        };
    }

    fn marks(&mut self, marks: &mut Vec<Marked>) {
        self.0 += 1;
        marks.push(Marked(self.0));
        if marks.len() > 2 {
            marks.remove(0);
        }
    }

    fn fails(&mut self, number: &mut u32) {
        *number = 77;
        panic!("the pen broke at {number}");
    }
}

pub fn filled<Fill: Filler>(filler: &mut Fill) -> String {
    set_aside!();
    let mut number = 4;
    filler.number(&mut number);
    let mut text = String::from("loud é");
    filler.text(&mut text[..4]);
    let mut reading = Reading::default();
    filler.reading(&mut reading);
    let (mut samples, mut flag) = ([0.5, 1.5], false);
    let before = filler.samples(&mut samples, &mut flag);
    let mut readings = vec![reading.clone(), Reading::default(), reading.clone()];
    filler.readings(&mut readings[1..]);
    let mut bytes = Vec::with_capacity(3);
    bytes.push(b'>');
    filler.grown(&mut bytes);
    let mut maybe = None;
    let mut steps = Vec::new();
    for _ in 0..3 {
        filler.maybe(&mut maybe);
        steps.push(format!("{maybe:?}"));
    }
    let mut marks = Vec::new();
    for _ in 0..4 {
        filler.marks(&mut marks);
    }
    format!(
        "{number} {text} {reading:?} {before} {flag} {samples:?} {readings:?} {} {} {steps:?} {marks:?}",
        String::from_utf8_lossy(&bytes),
        bytes.capacity(),
    )
}

/// Says what its number is as it is dropped.
struct Watched(u32);

impl Drop for Watched {
    fn drop(&mut self) {
        println!("the number was {}", self.0);
    }
}

pub fn failing<Fill: Filler>(filler: &mut Fill) {
    set_aside!();
    let mut watched = Watched(1);
    filler.fails(&mut watched.0);
}

/// A reader of the program's that reads into every buffer it is handed, then moves the first past
/// a byte and turns the buffers around.
pub struct Spread(u8);

impl Read for Spread {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.read_vectored(&mut [io::IoSliceMut::new(buffer)])
    }

    fn read_vectored(&mut self, buffers: &mut [io::IoSliceMut<'_>]) -> io::Result<usize> {
        let mut count = 0;
        for buffer in buffers.iter_mut() {
            for byte in buffer.iter_mut() {
                self.0 += 1;
                *byte = self.0;
                count += 1;
            }
        }
        if let Some(first) = buffers.first_mut() {
            let past = first.len().min(1);
            first.advance(past);
        }
        buffers.reverse();
        Ok(count)
    }
}

/// Reads a source by one vectored read into two buffers: what it read, the buffers, and what each
/// element views once it returns.
#[expect(
    clippy::type_complexity,
    reason = "the island function takes this signature as written, which is what crosses"
)]
pub fn spread<Source: Read>(
    source: &mut Source,
) -> io::Result<(usize, Vec<u8>, Vec<u8>, Vec<Vec<u8>>)> {
    set_aside!();
    let mut first = [0_u8; 3];
    let mut second = [0_u8; 2];
    let (count, views) = {
        let mut buffers = [
            io::IoSliceMut::new(&mut first),
            io::IoSliceMut::new(&mut second),
        ];
        let count = source.read_vectored(&mut buffers)?;
        let views = buffers.iter().map(|buffer| buffer.to_vec()).collect();
        (count, views)
    };
    Ok((count, first.to_vec(), second.to_vec(), views))
}

/// A writer of the program's that keeps each buffer of a vectored write apart.
pub struct Gathered(Vec<Vec<u8>>);

impl Write for Gathered {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.0.push(buffer.to_vec());
        Ok(buffer.len())
    }

    fn write_vectored(&mut self, buffers: &[io::IoSlice<'_>]) -> io::Result<usize> {
        let mut count = 0;
        for buffer in buffers {
            self.0.push(buffer.to_vec());
            count += buffer.len();
        }
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Writes two buffers to a writer by one vectored write: what it wrote.
pub fn gathered<Target: Write>(target: &mut Target) -> io::Result<usize> {
    set_aside!();
    let first = *b"gat";
    let second = *b"hered";
    target.write_vectored(&[io::IoSlice::new(&first), io::IoSlice::new(&second)])
}

pub fn main() {
    let drip = |text: &str| Drip {
        left: text.as_bytes().to_vec(),
        reads: 0,
    };
    match headed(drip("\0\0\u{1}\u{2}body")) {
        Ok((head, rest)) => println!("{head} {rest:?}"),
        Err(error) => println!("{error}"),
    }
    match headed(drip("abc")) {
        Ok((head, rest)) => println!("{head} {rest:?}"),
        Err(error) => println!("{:?} {error}", error.kind()),
    }
    match headed(&b"\0\0\0\x09slice"[..]) {
        Ok((head, rest)) => println!("{head} {rest:?}"),
        Err(error) => println!("{error}"),
    }
    let mut source = io::Cursor::new("one\ntwo\r\n\nafter");
    println!("{:?} {}", lines(&mut source).ok(), source.position());
    let mut target = Vec::new();
    println!("{:?}", poured(&mut drip("poured out"), &mut target).ok());
    println!("{}", String::from_utf8_lossy(&target));
    println!("{}", filled(&mut Pen(0)));
    println!("{:?}", spread(&mut Spread(0)).ok());
    println!("{:?}", spread(&mut &b"vectored"[..]).ok());
    println!("{:?}", spread(&mut drip("ab")).ok());
    let mut kept = Gathered(Vec::new());
    println!("{:?} {:?}", gathered(&mut kept).ok(), kept.0);
    let mut bytes = Vec::new();
    println!("{:?} {:?}", gathered(&mut bytes).ok(), bytes);
}

pub fn panic_case_after_a_number_is_changed() {
    failing(&mut Pen(0));
}
