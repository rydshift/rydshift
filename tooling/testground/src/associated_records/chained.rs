//! A trait whose associated type is bound by another trait at an equality naming the first's own
//! associated type, read as the first's through the bound, and a supertrait fixed at an equality.

use std::fmt::Debug;

trait Writer {
    type Error: Debug;
    type Sequence: SequenceWriter<Error = Self::Error>;

    fn begin(self) -> Self::Sequence;
}

trait SequenceWriter {
    type Error: Debug;

    fn element(&mut self, value: u32) -> Result<(), Self::Error>;
}

trait Counting: Iterator<Item = Self::Count> {
    type Count: Debug;
}

struct Text;

struct TextSequence(u32);

impl Writer for Text {
    type Error = String;
    type Sequence = TextSequence;

    fn begin(self) -> TextSequence {
        TextSequence(0)
    }
}

impl SequenceWriter for TextSequence {
    type Error = String;

    fn element(&mut self, value: u32) -> Result<(), String> {
        if value == 13 {
            return Err(format!("unlucky after {}", self.0));
        }
        self.0 = self.0.saturating_add(value);
        Ok(())
    }
}

fn written<Writing: Writer>(writer: Writing, numbers: &[u32]) -> Result<(), Writing::Error> {
    let mut sequence = writer.begin();
    for number in numbers {
        sequence.element(*number)?;
    }
    Ok(())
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

fn counts<Source: Counting>(source: Source) -> Vec<Source::Count> {
    source.collect()
}

pub(super) fn chained_equalities() {
    println!("{:?} {:?}", written(Text, &[1, 2]), written(Text, &[5, 13]));
    println!("{:?}", counts(Countdown(3)));
}
