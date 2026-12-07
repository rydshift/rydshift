//! A trait whose associated type is bound by another trait at an equality naming the first's own
//! associated type, as serde's `Serializer::SerializeSeq: SerializeSeq<Error = Self::Error>`:
//! generic code reads the second's associated type as the first's, through the bound alone. A
//! supertrait fixed at an equality is read the same way, and the record of each trait is
//! written with the projections the equalities leave open alone.

use std::fmt::Debug;

/// What fails, named.
trait Failing: Debug {
    fn reason(&self) -> String;
}

/// Writes a sequence, as a serializer does.
trait Writer {
    type Error: Failing;
    type Sequence: SequenceWriter<Error = Self::Error>;

    fn begin(self, length: usize) -> Result<Self::Sequence, Self::Error>;
}

/// Writes each element of a sequence.
trait SequenceWriter {
    type Error: Failing;

    fn element(&mut self, value: u32) -> Result<(), Self::Error>;
    fn end(self) -> Result<String, Self::Error>;
}

/// A source of a sequence whose items are its own counts.
trait Counting: Iterator<Item = Self::Count> {
    type Count: Debug + Copy;

    fn first_count(&mut self) -> Option<Self::Count> {
        self.next()
    }
}

#[derive(Debug)]
struct Refused(&'static str, u32);

impl Failing for Refused {
    fn reason(&self) -> String {
        format!("{} at {}", self.0, self.1)
    }
}

struct Text;

struct TextSequence(Vec<String>);

impl Writer for Text {
    type Error = Refused;
    type Sequence = TextSequence;

    fn begin(self, length: usize) -> Result<TextSequence, Refused> {
        if length > 3 {
            return Err(Refused(
                "too long",
                u32::try_from(length).unwrap_or(u32::MAX),
            ));
        }
        Ok(TextSequence(Vec::with_capacity(length)))
    }
}

impl SequenceWriter for TextSequence {
    type Error = Refused;

    fn element(&mut self, value: u32) -> Result<(), Refused> {
        if value == 13 {
            return Err(Refused("unlucky", value));
        }
        self.0.push(value.to_string());
        Ok(())
    }

    fn end(self) -> Result<String, Refused> {
        Ok(self.0.join(" "))
    }
}

/// Writes every number, the sequence's error read as the writer's.
fn written<Writing: Writer>(writer: Writing, numbers: &[u32]) -> Result<String, Writing::Error> {
    let mut sequence = writer.begin(numbers.len())?;
    for number in numbers {
        sequence.element(*number)?;
    }
    sequence.end()
}

/// The failure's reason, read through the writer's error, or what was written.
fn described<Writing: Writer>(writer: Writing, numbers: &[u32]) -> String {
    match written(writer, numbers) {
        Ok(text) => text,
        Err(failure) => format!("{failure:?}: {}", failure.reason()),
    }
}

struct Countdown(u8);

impl Iterator for Countdown {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }
}

impl Counting for Countdown {
    type Count = u8;
}

/// The first count and the rest as the iterator gives them, its items read as its counts.
fn counts<Source: Counting>(mut source: Source) -> (Option<Source::Count>, Vec<Source::Count>) {
    let first = source.first_count();
    let rest: Vec<Source::Count> = source.collect();
    (first, rest)
}

pub fn main() {
    println!("{}", described(Text, &[1, 2, 3]));
    println!("{}", described(Text, &[4, 13]));
    println!("{}", described(Text, &[1, 2, 3, 4]));
    println!("{:?}", counts(Countdown(4)));
    println!("{:?}", counts(Countdown(0)));
}
