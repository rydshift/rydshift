//! A reference written through a `&mut` of it views another place, and what it viewed stays as
//! it was: a borrow of a struct, of an array, of a slice, and a mutable borrow of a slice.

#[derive(Debug)]
struct Node {
    value: u8,
}

fn pick<'a>(slot: &mut &'a Node, other: &'a Node) {
    *slot = other;
}

fn advance(input: &mut &[u8]) -> u8 {
    let first = input[0];
    *input = &input[1..];
    first
}

fn shrink(output: &mut &mut [u8]) {
    let taken = std::mem::take(output);
    taken[0] = 9;
    *output = &mut taken[1..];
}

pub fn main() {
    let first = Node { value: 1 };
    let second = Node { value: 2 };
    let mut slot = &first;
    pick(&mut slot, &second);
    println!("{slot:?} {first:?} {second:?} {}", slot.value);
    let arrays = [[1u8, 2], [3, 4]];
    let mut chosen: &[u8; 2] = &arrays[0];
    let place = &mut chosen;
    *place = &arrays[1];
    println!("{chosen:?} {arrays:?}");
    let bytes = [5u8, 6, 7];
    let mut input: &[u8] = &bytes;
    let taken = advance(&mut input);
    println!("{taken} {input:?} {bytes:?}");
    let mut storage = [0u8; 3];
    let mut output: &mut [u8] = &mut storage;
    shrink(&mut output);
    shrink(&mut output);
    println!("{}", output.len());
    println!("{storage:?}");
}
