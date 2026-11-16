//! Covers: fixtures::vectored_io.
//! Vectored io: `IoSlice` and `IoSliceMut` made, advanced and read, and the writes and reads of
//! several buffers at once through vectors, slices, cursors, the sink, buffered writers and
//! readers, chains, a crate's own reader and writer, and `io::copy` between them.

use std::io::{
    self, BufRead, BufReader, BufWriter, Cursor, IoSlice, IoSliceMut, LineWriter, Read, Write,
};

/// A writer of the crate's that writes one buffer at a time, as `Write`'s default does.
struct Counting {
    written: Vec<u8>,
    calls: u32,
}

impl Write for Counting {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.calls += 1;
        let taken = buffer.len().min(3);
        self.written.extend_from_slice(&buffer[..taken]);
        Ok(taken)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A reader of the crate's that hands out at most two bytes a call.
struct Trickle {
    left: Vec<u8>,
}

impl Read for Trickle {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let count = buffer.len().min(2).min(self.left.len());
        buffer[..count].copy_from_slice(&self.left[..count]);
        self.left.drain(..count);
        Ok(count)
    }
}

fn slices() {
    let first = [1_u8, 2, 3];
    let second = [4_u8, 5];
    let mut slice = IoSlice::new(&first);
    println!("{slice:?} {:?} {}", &*slice, slice.len());
    slice.advance(1);
    println!("{:?}", &*slice);
    let mut both = [IoSlice::new(&first), IoSlice::new(&second)];
    let mut rest: &mut [IoSlice<'_>] = &mut both;
    IoSlice::advance_slices(&mut rest, 4);
    println!(
        "{:?}",
        rest.iter().map(|part| part.to_vec()).collect::<Vec<_>>()
    );
    let mut buffer = [0_u8; 4];
    let mut mutable = IoSliceMut::new(&mut buffer);
    mutable[0] = 9;
    mutable.advance(2);
    mutable[0] = 7;
    println!("{buffer:?}");
}

fn writes() -> io::Result<()> {
    let parts = [IoSlice::new(b"ab"), IoSlice::new(b""), IoSlice::new(b"cde")];
    let mut vector = Vec::new();
    let wrote = vector.write_vectored(&parts);
    println!("{wrote:?} {vector:?}");
    println!("{}", vector.is_write_vectored());
    let mut cursor = Cursor::new(vec![0_u8; 2]);
    let wrote = cursor.write_vectored(&parts);
    println!("{wrote:?} {:?}", cursor.get_ref());
    let mut fixed = [0_u8; 3];
    let mut slice: &mut [u8] = &mut fixed;
    let wrote = slice.write_vectored(&parts);
    println!("{wrote:?} {fixed:?}");
    println!("{:?}", io::sink().write_vectored(&parts));
    let mut counting = Counting {
        written: Vec::new(),
        calls: 0,
    };
    let wrote = counting.write_vectored(&parts);
    println!(
        "{wrote:?} {} {}",
        counting.calls,
        counting.is_write_vectored()
    );
    let mut all = [IoSlice::new(b"hello "), IoSlice::new(b"world")];
    counting.write_all_vectored(&mut all)?;
    println!(
        "{:?} {}",
        String::from_utf8_lossy(&counting.written),
        counting.calls
    );
    let mut buffered = BufWriter::with_capacity(4, Vec::new());
    let wrote = buffered.write_vectored(&parts);
    println!("{wrote:?} {}", buffered.buffer().len());
    buffered.flush()?;
    println!("{:?}", buffered.get_ref());
    let mut lines = LineWriter::new(Vec::new());
    println!(
        "{:?}",
        lines.write_vectored(&[IoSlice::new(b"one\ntw"), IoSlice::new(b"o")])
    );
    println!("{:?}", lines.get_ref());
    Ok(())
}

fn reads() -> io::Result<()> {
    let mut first = [0_u8; 2];
    let mut second = [0_u8; 3];
    let mut parts = [IoSliceMut::new(&mut first), IoSliceMut::new(&mut second)];
    let mut source: &[u8] = b"abcdefg";
    let read = source.read_vectored(&mut parts);
    println!("{read:?} {}", source.is_read_vectored());
    println!("{first:?} {second:?} {source:?}");
    let mut cursor = Cursor::new(b"xyz".to_vec());
    let mut buffer = [0_u8; 2];
    let mut tail = [0_u8; 2];
    let mut parts = [IoSliceMut::new(&mut buffer), IoSliceMut::new(&mut tail)];
    let read = cursor.read_vectored(&mut parts);
    println!("{read:?} {}", cursor.position());
    let mut trickle = Trickle {
        left: b"vectored".to_vec(),
    };
    let mut one = [0_u8; 3];
    let mut two = [0_u8; 3];
    let mut parts = [IoSliceMut::new(&mut one), IoSliceMut::new(&mut two)];
    let read = trickle.read_vectored(&mut parts);
    println!("{read:?} {one:?}");
    let mut buffered = BufReader::with_capacity(3, &b"buffered input"[..]);
    let mut three = [0_u8; 4];
    let mut four = [0_u8; 20];
    let mut parts = [IoSliceMut::new(&mut three), IoSliceMut::new(&mut four)];
    let read = buffered.read_vectored(&mut parts);
    println!("{read:?} {three:?}");
    println!("{:?}", buffered.fill_buf().map(<[u8]>::to_vec));
    let mut chained = (&b"ab"[..]).chain(&b"cd"[..]);
    let mut out = [0_u8; 3];
    let mut parts = [IoSliceMut::new(&mut out)];
    let read = chained.read_vectored(&mut parts);
    println!("{read:?} {out:?}");
    let mut empty = [0_u8; 1];
    println!(
        "{:?}",
        io::empty().read_vectored(&mut [IoSliceMut::new(&mut empty)])
    );
    Ok(())
}

fn copies() -> io::Result<()> {
    let mut written = Vec::new();
    let copied = io::copy(&mut &b"copied bytes"[..], &mut written);
    println!("{copied:?} {written:?}");
    let mut writer = BufWriter::with_capacity(2, Vec::new());
    let mut trickle = Trickle {
        left: b"through a buffer".to_vec(),
    };
    println!("{:?}", io::copy(&mut trickle, &mut writer));
    println!(
        "{:?}",
        String::from_utf8_lossy(&writer.into_inner().map_err(|error| error.into_error())?)
    );
    let mut counting = Counting {
        written: Vec::new(),
        calls: 0,
    };
    let copied = io::copy(&mut BufReader::new(&b"buffered source"[..]), &mut counting);
    println!("{copied:?} {}", counting.calls);
    let mut deque = std::collections::VecDeque::from(b"deque".to_vec());
    let mut target = Vec::new();
    let copied = io::copy(&mut deque, &mut target);
    println!("{copied:?} {target:?}");
    Ok(())
}

pub fn main() {
    slices();
    println!("{:?}", writes());
    println!("{:?}", reads());
    println!("{:?}", copies());
}

/// Advancing a buffer past its end panics.
pub fn panic_case_advance_past_end() {
    let bytes = [1_u8, 2];
    let mut slice = IoSlice::new(&bytes);
    slice.advance(3);
}

/// Advancing several past all of them panics.
pub fn panic_case_advance_slices_past_end() {
    let bytes = [1_u8, 2];
    let mut both = [IoSlice::new(&bytes)];
    let mut rest: &mut [IoSlice<'_>] = &mut both;
    IoSlice::advance_slices(&mut rest, 5);
}
