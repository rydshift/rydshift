//! `io::Write` of a mutable slice of bytes: each write fills its front and leaves the slice to
//! what it did not fill, `write_all` failing once it is full, through generic code too.

use std::io::Write;

fn fill<W: Write>(out: &mut W) -> usize {
    out.write(b"abc").unwrap_or(0)
}

pub fn main() {
    let mut storage = [0u8; 5];
    let mut slice: &mut [u8] = &mut storage;
    println!("{}", fill(&mut slice));
    println!("{}", slice.len());
    println!(
        "{:?}",
        slice.write_all(b"xyz").map_err(|error| error.kind())
    );
    println!("{} {:?}", slice.len(), slice.write(b"more").ok());
    println!("{storage:?}");
    let mut buffer = [0u8; 4];
    let mut cursor: &mut [u8] = &mut buffer;
    let written = write!(cursor, "{}", 12);
    println!("{written:?} {} {:?}", cursor.len(), buffer);
    let mut vector = vec![7u8; 3];
    let mut window: &mut [u8] = &mut vector[1..];
    println!("{:?} {:?}", window.flush().ok(), fill(&mut window));
    println!("{vector:?}");
}
