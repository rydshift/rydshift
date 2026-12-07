//! The island's own values handed to the program's method as a serializer hands its own: a
//! writer whose sequence writer's error is the writer's, an associated type its trait fixes
//! through the writer's, and that error, which the program reads by a method that answers a
//! borrow of it and by `Error::source`, which answers a borrow of what it holds. An `io::Error`
//! crossing beside them holds a failure of the crate's as its payload, which an island value's
//! type, standing for the island's, never is. A sequence of the island's own values is handed to
//! the program's method as a serializer's `collect_seq` takes one, which steps it, reads its
//! hint, and partitions it and walks the rest by the iterator's defaults.

use std::error::Error;
use std::fmt;

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &raw const value;
        // SAFETY: the pointer is to a local that is alive.
        let _ = unsafe { pointer.read() };
    };
}

/// What the program reads of a failure of the island's.
pub trait Named: Error {
    fn name(&self) -> &str;
}

/// Writes a sequence, as a serializer does.
pub trait Writer {
    type Error: Named;
    type Sequence: SequenceWriter<Error = Self::Error>;
    fn begin(self, length: usize) -> Result<Self::Sequence, Self::Error>;
}

/// Writes each element of a sequence, as a serializer's sequence does.
pub trait SequenceWriter {
    type Error: Named;
    fn element(&mut self, value: u32) -> Result<(), Self::Error>;
    fn end(self) -> Result<String, Self::Error>;
}

/// What the program writes itself to a writer with.
pub trait Written {
    fn write_to<Writing: Writer>(&self, writer: Writing) -> Result<String, Writing::Error>;
}

/// The program's value, which writes each of its numbers, reading a failure as it comes.
pub struct Numbers(pub Vec<u32>);

impl Written for Numbers {
    fn write_to<Writing: Writer>(&self, writer: Writing) -> Result<String, Writing::Error> {
        let mut sequence = writer.begin(self.0.len())?;
        for number in &self.0 {
            if let Err(failure) = sequence.element(*number) {
                println!(
                    "the program reads {}, caused by {:?}",
                    failure.name(),
                    failure.source().map(ToString::to_string)
                );
                return Err(failure);
            }
        }
        sequence.end()
    }
}

/// What the island's writer fails with, and what caused it.
#[derive(Debug)]
pub struct Failure {
    name: String,
    cause: Option<Cause>,
}

/// What caused a failure.
#[derive(Debug)]
pub struct Cause(u32);

impl fmt::Display for Cause {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "the number {}", self.0)
    }
}

impl Error for Cause {}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.name)
    }
}

impl Error for Failure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.cause
            .as_ref()
            .map(|cause| cause as &(dyn Error + 'static))
    }
}

impl Named for Failure {
    fn name(&self) -> &str {
        &self.name
    }
}

/// The island's writer, into text.
struct Text;

/// The island's sequence writer, which refuses thirteen.
struct TextSequence {
    written: Vec<String>,
    room: usize,
}

impl Writer for Text {
    type Error = Failure;
    type Sequence = TextSequence;

    fn begin(self, length: usize) -> Result<TextSequence, Failure> {
        if length > 4 {
            return Err(Failure {
                name: format!("{length} is too long"),
                cause: None,
            });
        }
        Ok(TextSequence {
            written: Vec::new(),
            room: length,
        })
    }
}

impl SequenceWriter for TextSequence {
    type Error = Failure;

    fn element(&mut self, value: u32) -> Result<(), Failure> {
        if value == 13 {
            return Err(Failure {
                name: "unlucky".to_owned(),
                cause: Some(Cause(value)),
            });
        }
        self.written.push(value.to_string());
        Ok(())
    }

    fn end(self) -> Result<String, Failure> {
        Ok(format!("[{}] of {}", self.written.join(", "), self.room))
    }
}

/// Writes the program's value with the island's writer, and gives what it wrote or the name
/// of what it failed with.
fn written<Writing: Written>(value: &Writing) -> String {
    set_aside!();
    match value.write_to(Text) {
        Ok(text) => text,
        Err(failure) => format!("failed: {failure}"),
    }
}

/// What the program reads of an element of the island's sequence.
pub trait Labelled {
    fn label(&self) -> String;
}

/// What the program writes a sequence of the island's with, as a serializer's `collect_seq`.
pub trait Sequencer {
    fn sequence<Items: IntoIterator>(&mut self, items: Items) -> String
    where
        Items::Item: Labelled;
}

/// The labels of `items`, joined.
fn labels<Item: Labelled>(items: &[Item]) -> String {
    items
        .iter()
        .map(Labelled::label)
        .collect::<Vec<_>>()
        .join("+")
}

/// The program's sequencer, which steps the sequence, then partitions three and walks the rest.
pub struct Lister;

impl Sequencer for Lister {
    fn sequence<Items: IntoIterator>(&mut self, items: Items) -> String
    where
        Items::Item: Labelled,
    {
        let mut items = items.into_iter();
        let (lower, _) = items.size_hint();
        let first = items.next().map(|item| item.label());
        let (long, short): (Vec<Items::Item>, Vec<Items::Item>) = items
            .by_ref()
            .take(3)
            .partition(|item| item.label().len() > 3);
        println!("partitioned {} and {}", labels(&long), labels(&short));
        let mut rest = Vec::new();
        items.for_each(|item| rest.push(item.label()));
        format!("{lower} hinted, first {first:?}, rest {rest:?}")
    }
}

/// A word of the island's, which says when the island drops it.
struct Word(&'static str);

impl Labelled for Word {
    fn label(&self) -> String {
        self.0.to_owned()
    }
}

impl Drop for Word {
    fn drop(&mut self) {
        println!("the island drops {}", self.0);
    }
}

/// Hands the program's sequencer the island's words.
fn sequenced<Sequencing: Sequencer>(sequencer: &mut Sequencing) -> String {
    set_aside!();
    let words = ["alpha", "be", "gamma", "do", "epsilon", "zeta"];
    sequencer.sequence(words.into_iter().map(Word).collect::<Vec<_>>())
}

/// An `io::Error` holding the crate's failure, or the count asked for.
fn counted(count: u32) -> std::io::Result<u32> {
    set_aside!();
    if count == 0 {
        return Err(std::io::Error::other(Failure {
            name: "nothing to count".to_owned(),
            cause: Some(Cause(count)),
        }));
    }
    Ok(count)
}

pub fn main() {
    for count in [0, 3] {
        match counted(count) {
            Ok(count) => println!("counted {count}"),
            Err(error) => println!(
                "{error} {:?}",
                error
                    .get_ref()
                    .and_then(|payload| payload.downcast_ref::<Failure>())
                    .map(Named::name)
            ),
        }
    }
    println!("{}", written(&Numbers(vec![1, 2, 3])));
    println!("{}", written(&Numbers(vec![4, 13, 5])));
    println!("{}", written(&Numbers(vec![1, 2, 3, 4, 5])));
    println!("{}", sequenced(&mut Lister));
}
