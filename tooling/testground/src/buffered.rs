//! Covers: fixtures::buffered_io.
//! `BufReader`, `BufWriter` and `LineWriter`: what each reads ahead or holds back, when it reaches
//! the reader or writer it wraps, what it hints, flushes as it drops and gives back, and the errors
//! of a writer given back.

use std::io::{
    self, BufRead, BufReader, BufWriter, Cursor, LineWriter, Read, Seek, SeekFrom, Write,
};

struct Chunked {
    data: Vec<u8>,
    position: usize,
    reads: usize,
}

impl Read for Chunked {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.reads += 1;
        let count = buffer.len().min(3).min(self.data.len() - self.position);
        buffer[..count].copy_from_slice(&self.data[self.position..self.position + count]);
        self.position += count;
        Ok(count)
    }
}

struct Recorder {
    writes: Vec<String>,
}

impl Write for Recorder {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.writes
            .push(String::from_utf8_lossy(buffer).into_owned());
        Ok(buffer.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        self.writes.push("<flush>".to_owned());
        Ok(())
    }
}

fn readers() -> io::Result<()> {
    let mut reader = BufReader::with_capacity(
        4,
        Chunked {
            data: b"alpha\nbeta\ngamma".to_vec(),
            position: 0,
            reads: 0,
        },
    );
    let mut line = String::new();
    reader.read_line(&mut line)?;
    println!("{line:?} {} {:?}", reader.capacity(), reader.buffer());
    let mut rest = Vec::new();
    reader.read_to_end(&mut rest)?;
    println!(
        "{:?} reads {}",
        String::from_utf8_lossy(&rest),
        reader.get_ref().reads
    );
    let reader = BufReader::new(Cursor::new(b"one\ntwo\nthree".to_vec()));
    let lines: Vec<String> = reader.lines().collect::<Result<_, _>>()?;
    println!("{lines:?}");
    let mut reader = BufReader::new(Cursor::new(b"0123456789".to_vec()));
    let mut two = [0u8; 2];
    reader.read_exact(&mut two)?;
    println!("{two:?} {:?}", reader.fill_buf()?);
    reader.consume(3);
    println!("{:?}", reader.buffer());
    println!("{}", reader.stream_position()?);
    reader.seek(SeekFrom::Start(1))?;
    reader.read_exact(&mut two)?;
    println!("{two:?}");
    reader.seek_relative(2)?;
    reader.read_exact(&mut two)?;
    println!("{two:?}");
    let inner = reader.into_inner();
    println!("{}", inner.position());
    Ok(())
}

fn writers() -> io::Result<()> {
    let mut writer = BufWriter::with_capacity(5, Recorder { writes: Vec::new() });
    writer.write_all(b"ab")?;
    writer.write_all(b"cd")?;
    println!("{:?} {:?}", writer.buffer(), writer.get_ref().writes);
    writer.write_all(b"efghij")?;
    println!("{:?} {:?}", writer.buffer(), writer.get_ref().writes);
    writer.flush()?;
    println!("{:?} {}", writer.get_ref().writes, writer.capacity());
    writer.write_all(b"xy")?;
    let recorder = writer.into_inner().map_err(|error| error.into_error())?;
    println!("{:?}", recorder.writes);
    let mut lines = LineWriter::new(Recorder { writes: Vec::new() });
    lines.write_all(b"partial")?;
    lines.write_all(b" line\nnext")?;
    println!("{:?}", lines.get_ref().writes);
    write!(lines, " {}\nmore\nend", 5)?;
    println!("{:?}", lines.get_ref().writes);
    lines.flush()?;
    println!("{:?}", lines.get_ref().writes);
    let mut dropped = BufWriter::new(Vec::new());
    dropped.write_all(b"held")?;
    let (inner, buffered) = dropped.into_parts();
    println!("{inner:?} {buffered:?}");
    let mut buffered = BufWriter::new(Cursor::new(Vec::new()));
    buffered.write_all(b"hello")?;
    buffered.seek(SeekFrom::Start(1))?;
    buffered.write_all(b"E")?;
    println!(
        "{:?}",
        buffered
            .into_inner()
            .map_err(|error| error.into_error())?
            .into_inner()
    );
    println!("{:?}", BufWriter::new(Vec::<u8>::new()));
    Ok(())
}

#[derive(Debug)]
struct Failing {
    accepted: usize,
}

impl Write for Failing {
    #[expect(
        clippy::io_other_error,
        reason = "the fixture makes its error by `io::Error::new`"
    )]
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        if self.accepted == 0 {
            return Err(io::Error::new(io::ErrorKind::Other, "full"));
        }
        let count = buffer.len().min(self.accepted);
        self.accepted -= count;
        Ok(count)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[derive(Debug)]
struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

#[derive(Debug)]
struct Noted {
    bytes: Vec<u8>,
    _loud: Loud,
}

impl Write for Noted {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        println!("noted {:?}", String::from_utf8_lossy(buffer));
        self.bytes.extend_from_slice(buffer);
        Ok(buffer.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn converted(writer: BufWriter<Failing>) -> io::Result<Failing> {
    Ok(writer.into_inner()?)
}

fn dropping() {
    {
        let mut writer = BufWriter::new(Noted {
            bytes: Vec::new(),
            _loud: Loud("noted"),
        });
        writer.write_all(b"flushed as it drops").unwrap();
        println!("before the drop");
    }
    {
        let mut lines = LineWriter::new(Noted {
            bytes: Vec::new(),
            _loud: Loud("lines"),
        });
        lines.write_all(b"one\ntw").unwrap();
        println!("{:?}", lines);
    }
    let mut writer = BufWriter::with_capacity(8, Failing { accepted: 3 });
    writer.write_all(b"abcdef").unwrap();
    let error = writer.into_inner().unwrap_err();
    println!("{error} | {:?}", error.error().kind());
    println!("{:?}", error.into_inner().buffer());
    let mut writer = BufWriter::with_capacity(8, Failing { accepted: 0 });
    writer.write_all(b"abc").unwrap();
    let failed = converted(writer).map(|_| ()).unwrap_err();
    println!("{failed} {:?}", failed.kind());
    let mut writer = BufWriter::new(Vec::new());
    writer.write_all(b"xyz").unwrap();
    writer.get_mut().push(b'!');
    println!("{:?}", writer);
    println!("{:?}", writer.into_inner().unwrap());
    let mut reader = BufReader::with_capacity(3, &b"abcdefgh"[..]);
    let mut one = [0u8; 1];
    reader.read_exact(&mut one).unwrap();
    println!("{:?} {:?}", reader, reader.buffer());
    let mut rest = Vec::new();
    (&mut reader).take(100).read_to_end(&mut rest).unwrap();
    println!("{:?} {}", String::from_utf8_lossy(&rest), rest.capacity());
    let mut reader = BufReader::with_capacity(4, &b"0123456789"[..]);
    reader.read_exact(&mut one).unwrap();
    let mut taken = Vec::new();
    reader.take(5).read_to_end(&mut taken).unwrap();
    println!("{taken:?} {}", taken.capacity());
}

pub fn main() {
    readers().unwrap();
    writers().unwrap();
    dropping();
}

/// A stream that reports itself at its start whatever it has read.
struct Lying {
    reads: usize,
}

impl Read for Lying {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.reads += 1;
        buffer.fill(b'x');
        Ok(buffer.len())
    }
}

impl Seek for Lying {
    fn seek(&mut self, _: SeekFrom) -> io::Result<u64> {
        Ok(0)
    }
}

pub fn panic_case_stream_position_before_buffer() {
    let mut reader = BufReader::with_capacity(4, Lying { reads: 0 });
    let mut one = [0u8; 1];
    reader.read_exact(&mut one).unwrap();
    println!("{}", reader.get_ref().reads);
    let position = reader.stream_position();
    println!("{position:?}");
}

/// A writer that panics in its first write.
struct Panicking;

impl Write for Panicking {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        panic!("the writer panicked");
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub fn panic_case_writer_panics_in_flush() {
    let mut writer = BufWriter::new(Panicking);
    writer.write_all(b"held").unwrap();
    println!("{:?}", writer.buffer());
    writer.flush().unwrap();
}
