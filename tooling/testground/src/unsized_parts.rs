//! Covers: fixtures::unsized_arguments.
//! A type generic over a value that need not be sized, at a slice and at text: an enum of two
//! references to one, made by a closure that gives a part of a shared slice or of a mutable one,
//! matched, reached through `Deref` and formatted.

use std::ops::Deref;

/// A reference with either of two lifetimes, to a value that need not be sized.
#[derive(Debug)]
enum Either<'input, 'scratch, Held: ?Sized> {
    Borrowed(&'input Held),
    Copied(&'scratch Held),
}

impl<Held: ?Sized> Deref for Either<'_, '_, Held> {
    type Target = Held;

    fn deref(&self) -> &Held {
        match self {
            Either::Borrowed(held) | Either::Copied(held) => held,
        }
    }
}

/// `input` as `made` reads it, copied to `scratch` in reverse where it starts with `!`.
fn read_either<'input, 'scratch, Held: ?Sized>(
    input: &'input [u8],
    scratch: &'scratch mut Vec<u8>,
    made: impl Fn(&[u8]) -> Option<&Held>,
) -> Option<Either<'input, 'scratch, Held>> {
    if input.first() != Some(&b'!') {
        return made(input).map(Either::Borrowed);
    }
    scratch.extend_from_slice(input);
    let copied = &mut scratch[1..];
    copied.reverse();
    made(copied).map(Either::Copied)
}

fn read_bytes<'input, 'scratch>(
    input: &'input [u8],
    scratch: &'scratch mut Vec<u8>,
) -> Option<Either<'input, 'scratch, [u8]>> {
    read_either(input, scratch, |bytes| Some(bytes))
}

pub fn main() {
    for input in [b"wide", b"!low"] {
        println!("{:?}", read_bytes(input, &mut Vec::new()));
        let mut scratch = Vec::new();
        let length = read_bytes(input, &mut scratch).map(|read| read.len());
        let text = read_either(input, &mut scratch, |bytes| std::str::from_utf8(bytes).ok());
        println!("{length:?} {text:?}");
    }
}
