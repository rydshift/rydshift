//! Writers and readers held by value in a struct generic over them, which lends each to its trait by
//! the place it is in: borrows of a string, of bytes, of a slice and of a cursor, borrows of those
//! borrows, writers and readers owned, boxed as trait objects and wrapped in the standard
//! library's own, and each handed on by a function generic over it too.

use std::collections::VecDeque;
use std::fmt;
use std::io::{self, BufRead, BufReader, BufWriter, Read, Seek, SeekFrom};

struct Text<W>(W);

impl<W: fmt::Write> Text<W> {
    fn put(&mut self, text: &str) -> fmt::Result {
        self.0.write_str(text)?;
        self.0.write_char('!')?;
        self.0.write_fmt(format_args!("{:>3}", 7))
    }
}

struct Bytes<W>(W);

impl<W: io::Write> Bytes<W> {
    fn put(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.write_all(bytes)?;
        self.0.write_fmt(format_args!("{:>3}", 7))?;
        let count = self.0.write(bytes)?;
        self.0.flush()?;
        Ok(count)
    }
}

struct Source<R>(R);

impl<R: Read> Source<R> {
    fn take_two(&mut self) -> io::Result<[u8; 2]> {
        let mut taken = [0; 2];
        self.0.read_exact(&mut taken)?;
        Ok(taken)
    }
    fn rest(&mut self) -> io::Result<String> {
        let mut text = String::new();
        self.0.read_to_string(&mut text)?;
        Ok(text)
    }
}

impl<R: BufRead> Source<R> {
    fn line(&mut self) -> io::Result<String> {
        let mut text = String::new();
        self.0.read_line(&mut text)?;
        Ok(text)
    }
}

impl<R: Seek> Source<R> {
    fn back(&mut self) -> io::Result<u64> {
        self.0.seek(SeekFrom::Start(1))
    }
}

#[derive(Default)]
struct Own(Vec<String>);

impl fmt::Write for Own {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.0.push(text.to_owned());
        Ok(())
    }
}

struct Shown(u8);

impl fmt::Display for Shown {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "<")?;
        let mut held = formatter;
        Text(&mut held).put("in")?;
        write!(held, "{}>", self.0)
    }
}

fn relay<W: fmt::Write>(writer: &mut W) -> fmt::Result {
    Text(writer).put("relayed")
}

fn relay_bytes<W: io::Write>(writer: &mut W) -> io::Result<usize> {
    Bytes(writer).put(b"relayed")
}

fn relay_source<R: BufRead>(reader: &mut R) -> io::Result<([u8; 2], String)> {
    let mut source = Source(reader);
    Ok((source.take_two()?, source.line()?))
}

pub fn main() {
    let mut text = String::from("a");
    println!("{:?}", Text(&mut text).put("one"));
    let mut lent = &mut text;
    println!("{:?}", Text(&mut lent).put("two"));
    println!("{:?}", relay(&mut lent));
    let mut twice = &mut lent;
    println!("{:?}", Text(&mut twice).put("three"));
    println!("{:?} {text}", relay(&mut text));
    let mut own = Own::default();
    println!("{:?}", Text(&mut own).put("one"));
    let mut lent = &mut own;
    println!("{:?}", Text(&mut lent).put("two"));
    println!("{:?} {:?}", relay(&mut lent), own.0);
    println!("{}", Shown(4));

    let mut bytes = Vec::new();
    println!("{:?}", Bytes(&mut bytes).put(b"one").ok());
    let mut lent = &mut bytes;
    println!("{:?}", Bytes(&mut lent).put(b"two").ok());
    println!("{:?}", relay_bytes(&mut lent).ok());
    println!(
        "{:?} {:?}",
        relay_bytes(&mut bytes).ok(),
        String::from_utf8_lossy(&bytes)
    );
    let mut array = [0_u8; 24];
    let mut view = &mut array[..];
    println!("{:?}", Bytes(&mut view).put(b"one").ok());
    let mut lent = &mut view;
    println!("{:?}", Bytes(&mut lent).put(b"two").ok());
    println!(
        "{:?} left {}",
        relay_bytes(&mut view).map_err(|error| error.kind()),
        view.len()
    );
    println!("{array:?}");
    let mut cursor = io::Cursor::new(Vec::new());
    println!("{:?}", Bytes(&mut cursor).put(b"one").ok());
    let mut lent = &mut cursor;
    println!(
        "{:?} {:?}",
        relay_bytes(&mut lent).ok(),
        cursor.into_inner()
    );

    let mut data = &b"abcdef\nghij\nkl"[..];
    let mut source = Source(&mut data);
    println!("{:?}", source.take_two().ok());
    println!("{:?}", source.line().ok());
    let mut lent = &mut data;
    println!("{:?}", relay_source(&mut lent).ok());
    println!("{:?}", Source(&mut lent).rest().ok());
    println!("{}", data.len());
    let mut cursor = io::Cursor::new(b"abcdef\nghij".to_vec());
    let mut lent = &mut cursor;
    let mut source = Source(&mut lent);
    println!(
        "{:?} {:?} {:?}",
        source.take_two().ok(),
        source.back().ok(),
        source.line().ok()
    );
    println!("{:?}", relay_source(&mut cursor).ok());

    let mut owned = Bytes(Vec::new());
    println!("{:?} {:?}", owned.put(b"own").ok(), owned.0);
    let mut owned = Bytes(VecDeque::new());
    println!("{:?} {:?}", owned.put(b"own").ok(), owned.0);
    let mut owned = Bytes(BufWriter::new(Vec::new()));
    println!("{:?} {:?}", owned.put(b"own").ok(), owned.0.get_ref());
    let mut owned: Bytes<Box<dyn io::Write>> = Bytes(Box::new(io::sink()));
    println!("{:?}", owned.put(b"own").ok());
    let mut text = Text(String::from("own"));
    println!("{:?} {}", text.put("ed"), text.0);
    let mut inner = String::new();
    {
        let mut within = Doubled(&mut inner);
        let mut held: Text<&mut dyn fmt::Write> = Text(&mut within);
        println!("{:?}", held.put("dyn"));
    }
    println!("{inner}");
    let mut data = &b"abcdef\nghij\nkl"[..];
    println!(
        "{:?}",
        BufReader::with_capacity(4, &mut data)
            .lines()
            .map_while(Result::ok)
            .collect::<Vec<_>>()
    );
    let mut data = &b"abcdef\nghij\nkl"[..];
    let mut lent = &mut data;
    println!(
        "{:?} {:?}",
        Source((&mut lent).take(5)).rest().ok(),
        data.len()
    );
    let mut deque = VecDeque::from(b"deque\nrest".to_vec());
    println!(
        "{:?} {:?}",
        Source(&mut deque).line().ok(),
        Source(deque).rest().ok()
    );
    let mut dynamic: Box<dyn BufRead> = Box::new(io::Cursor::new(b"boxed\nrest".to_vec()));
    println!(
        "{:?} {:?}",
        Source(&mut dynamic).line().ok(),
        Source(dynamic).rest().ok()
    );
}

struct Doubled<'a>(&'a mut String);

impl fmt::Write for Doubled<'_> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        Text(&mut *self.0).put(text)
    }
}
