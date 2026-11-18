//! A type of the program's that implements the function traits and is a reader or a writer, held
//! inside a range, a cursor, a `Take`, a `Chain`, a `BufReader` and a writer while generic code
//! calls it as a function.

use super::Adder;

/// What adds its step, and reads as an empty reader, which `Read`'s adapters hold.
pub struct Spring {
    pub step: u32,
}

impl std::io::Read for Spring {
    fn read(&mut self, _buffer: &mut [u8]) -> std::io::Result<usize> {
        Ok(0)
    }
}

impl FnOnce<(u32,)> for Spring {
    type Output = u32;

    extern "rust-call" fn call_once(self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.step)
    }
}

impl FnMut<(u32,)> for Spring {
    extern "rust-call" fn call_mut(&mut self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.step)
    }
}

impl Fn<(u32,)> for Spring {
    extern "rust-call" fn call(&self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.step)
    }
}

fn ranged<F: Fn(u32) -> u32>(start: F, end: F) -> std::ops::Range<F> {
    start..end
}

fn applied_range<F: Fn(u32) -> u32>(steps: std::ops::Range<F>) -> u32 {
    (steps.end)((steps.start)(1))
}

fn applied_ends<F: Fn(u32) -> u32>(steps: &std::ops::RangeInclusive<F>) -> u32 {
    (steps.end())((steps.start())(1))
}

fn applied_open<F: Fn(u32) -> u32>(
    from: std::ops::RangeFrom<F>,
    to: std::ops::RangeTo<F>,
    through: std::ops::RangeToInclusive<F>,
) -> u32 {
    (through.end)((to.end)((from.start)(1)))
}

fn cursor_given_back<F: Fn(u32) -> u32>(step: F) -> std::io::Cursor<F> {
    let mut cursor = std::io::Cursor::new(step);
    cursor.set_position(2);
    cursor
}

fn applied_cursor<F: Fn(u32) -> u32>(cursor: &std::io::Cursor<F>) -> u32 {
    (cursor.get_ref())(u32::try_from(cursor.position()).unwrap_or(u32::MAX))
}

fn applied_readers<F: Fn(u32) -> u32>(
    taken: std::io::Take<F>,
    chained: &std::io::Chain<F, F>,
    buffered: &std::io::BufReader<F>,
) -> u32 {
    let (first, second) = chained.get_ref();
    let limit = u32::try_from(taken.limit()).unwrap_or(u32::MAX);
    (buffered.get_ref())(second(first((taken.get_ref())(limit))))
}

/// Inside a range, each end turned, and inside an io adapter that reaches what it holds by its
/// bound: a cursor, a `Take`, a `Chain` and a `BufReader`.
pub fn held_in_ranges_and_readers() {
    use std::io::Read;
    let steps = ranged(Adder { step: 1, calls: 0 }, Adder { step: 2, calls: 0 });
    println!("given back range {} {}", (steps.start)(10), steps.end.step);
    println!(
        "range {}",
        applied_range(Adder { step: 3, calls: 0 }..Adder { step: 4, calls: 0 })
    );
    let inclusive = Adder { step: 5, calls: 0 }..=Adder { step: 6, calls: 0 };
    println!(
        "inclusive {} {}",
        applied_ends(&inclusive),
        inclusive.end().step
    );
    println!(
        "open {}",
        applied_open(
            Adder { step: 7, calls: 0 }..,
            ..Adder { step: 8, calls: 0 },
            ..=Adder { step: 9, calls: 0 }
        )
    );
    let cursor = cursor_given_back(Adder { step: 10, calls: 0 });
    println!(
        "cursor {} {}",
        applied_cursor(&cursor),
        cursor.get_ref().step
    );
    let chained = Spring { step: 1 }.chain(Spring { step: 2 });
    let buffered = std::io::BufReader::new(Spring { step: 3 });
    println!(
        "readers {}",
        applied_readers(Spring { step: 4 }.take(5), &chained, &buffered)
    );
    println!(
        "still readers {} {}",
        chained.get_ref().0.step,
        buffered.get_ref().step
    );
}

/// What writes, reads and adds its step, which an io adapter writes or reads through.
pub struct Pipe {
    pub step: u32,
    pub held: Vec<u8>,
}

impl std::io::Write for Pipe {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.held.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl std::io::Read for Pipe {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        let count = buffer.len().min(self.held.len());
        for (slot, byte) in buffer.iter_mut().zip(self.held.drain(..count)) {
            *slot = byte;
        }
        Ok(count)
    }
}

impl std::io::BufRead for Pipe {
    fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
        Ok(&self.held)
    }

    fn consume(&mut self, amount: usize) {
        let count = amount.min(self.held.len());
        self.held.drain(..count);
    }
}

impl FnOnce<(u32,)> for Pipe {
    type Output = u32;

    extern "rust-call" fn call_once(self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.step)
    }
}

impl FnMut<(u32,)> for Pipe {
    extern "rust-call" fn call_mut(&mut self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.step)
    }
}

impl Fn<(u32,)> for Pipe {
    extern "rust-call" fn call(&self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.step)
    }
}

fn applied_writer<F: Fn(u32) -> u32 + std::io::Write>(writer: &mut std::io::BufWriter<F>) -> u32 {
    use std::io::Write;
    let wrote = writer.write_all(b"hi").is_ok();
    let flushed = writer.flush().is_ok();
    (writer.get_ref())(u32::from(wrote && flushed))
}

fn written_line<F: Fn(u32) -> u32 + std::io::Write>(writer: std::io::LineWriter<F>) -> u32 {
    use std::io::Write;
    let mut writer = writer;
    let wrote = writer.write_all(b"line\n").is_ok();
    (writer.get_ref())(u32::from(wrote))
}

fn buffered<F: Fn(u32) -> u32 + std::io::Write>(sink: F) -> std::io::BufWriter<F> {
    std::io::BufWriter::new(sink)
}

fn counted_bytes<F: Fn(u32) -> u32 + std::io::Read>(bytes: std::io::Bytes<F>) -> usize {
    bytes.filter_map(Result::ok).count()
}

#[expect(
    clippy::lines_filter_map_ok,
    reason = "the fixture counts the lines that read, past any that fail"
)]
fn counted_lines<F: Fn(u32) -> u32 + std::io::BufRead>(lines: std::io::Lines<F>) -> usize {
    lines.filter_map(Result::ok).count()
}

fn counted_pieces<F: Fn(u32) -> u32 + std::io::BufRead>(pieces: std::io::Split<F>) -> usize {
    pieces.filter_map(Result::ok).count()
}

/// Inside an io adapter that writes or reads through what it holds: what it writes or reads
/// reaches the value while generic code calls it as a function.
pub fn held_in_writers() {
    use std::io::{BufRead, Read};
    let mut writer = std::io::BufWriter::new(Pipe {
        step: 1,
        held: Vec::new(),
    });
    println!("writer {}", applied_writer(&mut writer));
    println!("written {:?}", writer.get_ref().held);
    let lined = std::io::LineWriter::new(Pipe {
        step: 2,
        held: Vec::new(),
    });
    println!("line {}", written_line(lined));
    let given = buffered(Pipe {
        step: 3,
        held: Vec::new(),
    });
    println!("given back {}", given.get_ref().step);
    let bytes = Pipe {
        step: 4,
        held: b"abc".to_vec(),
    }
    .bytes();
    println!("bytes {}", counted_bytes(bytes));
    let lines = Pipe {
        step: 5,
        held: b"a\nb\n".to_vec(),
    }
    .lines();
    println!("lines {}", counted_lines(lines));
    let pieces = Pipe {
        step: 6,
        held: b"a,b,c".to_vec(),
    }
    .split(b',');
    println!("pieces {}", counted_pieces(pieces));
}
