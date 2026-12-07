//! Covers: fixtures_islands::island_writers.
//! The island's writer, its sequence writer and their error handed to the program's method as a
//! serializer's are: the sequence's error fixed through the writer's, and the error read by a
//! method answering a borrow of it and by `Error::source`; an `io::Error` holding the crate's
//! failure as its payload beside them; and a sequence of the island's own values handed to the
//! program's method as `collect_seq` takes one, stepped, partitioned and walked.

use std::error::Error;
use std::fmt;

use crate::aside::set_aside;

pub trait Named: Error {
    fn name(&self) -> &str;
}

pub trait Writer {
    type Error: Named;
    type Sequence: SequenceWriter<Error = Self::Error>;
    fn begin(self) -> Result<Self::Sequence, Self::Error>;
}

pub trait SequenceWriter {
    type Error: Named;
    fn element(&mut self, value: u32) -> Result<(), Self::Error>;
    fn end(self) -> Result<String, Self::Error>;
}

pub trait Written {
    fn write_to<Writing: Writer>(&self, writer: Writing) -> Result<String, Writing::Error>;
}

struct Numbers(Vec<u32>);

impl Written for Numbers {
    fn write_to<Writing: Writer>(&self, writer: Writing) -> Result<String, Writing::Error> {
        let mut sequence = writer.begin()?;
        for number in &self.0 {
            if let Err(failure) = sequence.element(*number) {
                println!(
                    "{} {:?}",
                    failure.name(),
                    failure.source().map(ToString::to_string)
                );
                return Err(failure);
            }
        }
        sequence.end()
    }
}

#[derive(Debug)]
struct Failure(String, Option<Cause>);

#[derive(Debug)]
struct Cause(u32);

impl fmt::Display for Cause {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "cause {}", self.0)
    }
}

impl Error for Cause {}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for Failure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.1.as_ref().map(|cause| cause as &(dyn Error + 'static))
    }
}

impl Named for Failure {
    fn name(&self) -> &str {
        &self.0
    }
}

struct Text;

struct TextSequence(Vec<String>);

impl Writer for Text {
    type Error = Failure;
    type Sequence = TextSequence;

    fn begin(self) -> Result<TextSequence, Failure> {
        Ok(TextSequence(Vec::new()))
    }
}

impl SequenceWriter for TextSequence {
    type Error = Failure;

    fn element(&mut self, value: u32) -> Result<(), Failure> {
        if value == 13 {
            return Err(Failure("unlucky".to_owned(), Some(Cause(value))));
        }
        self.0.push(value.to_string());
        Ok(())
    }

    fn end(self) -> Result<String, Failure> {
        Ok(self.0.join(", "))
    }
}

fn written<Writing: Written>(value: &Writing) -> String {
    set_aside!();
    match value.write_to(Text) {
        Ok(text) => text,
        Err(failure) => format!("failed: {failure}"),
    }
}

pub trait Labelled {
    fn label(&self) -> String;
}

pub trait Sequencer {
    fn sequence<Items: IntoIterator>(&mut self, items: Items) -> String
    where
        Items::Item: Labelled;
}

struct Lister;

impl Sequencer for Lister {
    fn sequence<Items: IntoIterator>(&mut self, items: Items) -> String
    where
        Items::Item: Labelled,
    {
        let mut items = items.into_iter();
        let hint = items.size_hint();
        let first = items.next().map(|item| item.label());
        let (long, short): (Vec<Items::Item>, Vec<Items::Item>) = items
            .by_ref()
            .take(2)
            .partition(|item| item.label().len() > 2);
        println!("{} {} {:?} {first:?}", long.len(), short.len(), hint);
        let mut rest = Vec::new();
        items.for_each(|item| rest.push(item.label()));
        rest.join(" ")
    }
}

struct Word(&'static str);

impl Labelled for Word {
    fn label(&self) -> String {
        self.0.to_owned()
    }
}

impl Drop for Word {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn sequenced<Sequencing: Sequencer>(sequencer: &mut Sequencing) -> String {
    set_aside!();
    sequencer.sequence(vec![
        Word("one"),
        Word("to"),
        Word("three"),
        Word("four"),
        Word("v"),
    ])
}

fn counted(count: u32) -> std::io::Result<u32> {
    set_aside!();
    if count == 0 {
        return Err(std::io::Error::other(Failure("none".to_owned(), None)));
    }
    Ok(count)
}

pub fn main() {
    let error = counted(0).unwrap_err();
    println!(
        "{error} {}",
        error
            .get_ref()
            .is_some_and(|payload| payload.is::<Failure>())
    );
    println!("{:?}", counted(2).ok());
    println!("{}", written(&Numbers(vec![1, 2])));
    println!("{}", written(&Numbers(vec![13])));
    println!("{}", sequenced(&mut Lister));
}
