//! A deque of bytes is an `io::Write`: each write pushes its bytes onto the back.

use std::collections::VecDeque;
use std::io::Write;

fn fill<W: Write>(out: &mut W) -> usize {
    out.write(b"abc").unwrap_or(0)
}

pub fn main() {
    let mut deque: VecDeque<u8> = VecDeque::from(*b"x");
    println!("{}", fill(&mut deque));
    println!("{:?}", deque.into_iter().collect::<Vec<_>>());
}
