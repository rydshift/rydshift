//! A stream of tokens as `winnow` writes one: a slice of a type parameter that takes its next
//! piece with `split_at` and its next token with `split_first` through `&mut self`, its last token
//! with `split_last`, and the offset of one piece from another measured by where each starts,
//! directly and through a checkpoint that wraps the slice. The token an end gives lies where it
//! does in the slice.

use std::fmt::Debug;
use std::ptr;

trait Stream: Clone + Debug {
    type Token;
    type Slice;
    type Checkpoint: Offset + Clone + Debug;

    fn eof_offset(&self) -> usize;
    fn next_token(&mut self) -> Option<Self::Token>;
    fn last_token(&mut self) -> Option<Self::Token>;
    fn next_slice(&mut self, offset: usize) -> Self::Slice;
    fn checkpoint(&self) -> Self::Checkpoint;
    fn reset(&mut self, checkpoint: &Self::Checkpoint);
}

trait Offset<Start = Self> {
    /// How many elements `self` starts past where `start` does.
    fn offset_from(&self, start: &Start) -> usize;
}

/// Where a stream was, which it can go back to.
#[derive(Clone, Copy, Debug)]
struct Checkpoint<T>(T);

impl<'i, T: Clone + Debug> Stream for &'i [T] {
    type Token = T;
    type Slice = &'i [T];
    type Checkpoint = Checkpoint<&'i [T]>;

    fn eof_offset(&self) -> usize {
        self.len()
    }

    fn next_token(&mut self) -> Option<T> {
        let (token, next) = self.split_first()?;
        *self = next;
        Some(token.clone())
    }

    fn last_token(&mut self) -> Option<T> {
        let (token, before) = self.split_last()?;
        *self = before;
        Some(token.clone())
    }

    fn next_slice(&mut self, offset: usize) -> Self::Slice {
        let (slice, next) = self.split_at(offset);
        *self = next;
        slice
    }

    fn checkpoint(&self) -> Self::Checkpoint {
        Checkpoint(*self)
    }

    fn reset(&mut self, checkpoint: &Self::Checkpoint) {
        *self = checkpoint.0;
    }
}

impl<T> Offset for &[T] {
    fn offset_from(&self, start: &Self) -> usize {
        let fst = (*start).as_ptr();
        let snd = (*self).as_ptr();
        (snd as usize - fst as usize) / size_of::<T>()
    }
}

impl<'a, T: Clone + Debug> Offset<Checkpoint<&'a [T]>> for &'a [T] {
    fn offset_from(&self, other: &Checkpoint<&'a [T]>) -> usize {
        self.checkpoint().offset_from(other)
    }
}

impl<I: Offset> Offset for Checkpoint<I> {
    fn offset_from(&self, start: &Self) -> usize {
        self.0.offset_from(&start.0)
    }
}

/// A record the slices hold.
#[derive(Clone, Copy, Debug)]
struct Pair {
    left: u32,
    right: u16,
}

/// The pieces `input` gives `first` and then `second` elements long, and where each lies.
fn pieces<T: Clone + Debug>(mut input: &[T], first: usize, second: usize) -> String {
    let start = input;
    let begin = input.checkpoint();
    let head = input.next_slice(first);
    let middle = input.checkpoint();
    let body = input.next_slice(second);
    let offsets = (
        head.offset_from(&start),
        body.offset_from(&start),
        input.offset_from(&start),
        input.offset_from(&begin),
        middle.offset_from(&begin),
    );
    input.reset(&middle);
    format!(
        "{head:?} {body:?} {offsets:?} {} {}",
        input.eof_offset(),
        input.offset_from(&start)
    )
}

/// The tokens `input` gives from each end, and where what is left and each end lie.
fn tokens<T: Clone + Debug>(mut input: &[T]) -> String {
    let start = input;
    let first = input.next_token();
    let last = input.last_token();
    let left = (input.offset_from(&start), input.eof_offset());
    let ends =
        start
            .split_first()
            .zip(start.split_last())
            .map(|((head, after), (tail, before))| {
                (
                    ptr::from_ref(head).addr() == start.as_ptr().addr(),
                    after.offset_from(&start),
                    ptr::from_ref(tail)
                        .addr()
                        .wrapping_sub(start.as_ptr().addr())
                        / size_of::<T>(),
                    before.offset_from(&start),
                )
            });
    format!("{first:?} {last:?} {left:?} {ends:?}")
}

pub fn main() {
    let bytes = [1u8, 2, 3, 4, 5, 6];
    let pairs = [
        Pair { left: 7, right: 8 },
        Pair { left: 9, right: 10 },
        Pair {
            left: 11,
            right: 12,
        },
        Pair {
            left: 13,
            right: 14,
        },
    ];
    println!("{}", pieces(&bytes, 2, 3));
    println!("{}", pieces(&pairs, 1, 2));
    println!("{}", pieces(&bytes[1..], 0, 4));
    println!("{}", tokens(&bytes));
    println!("{}", tokens(&pairs[1..]));
    println!("{}", tokens(&bytes[2..3]));
    println!("{}", tokens(&bytes[6..]));
    println!(
        "{}",
        pairs
            .iter()
            .map(|pair| pair.left + u32::from(pair.right))
            .sum::<u32>()
    );
}
