//! Covers: fixtures::uninit_slots.
//! `MaybeUninit` as a slot: written, read, changed through a borrow, taken out, dropped in place
//! and forgotten, of values with and without a destructor, alone, in an array filled an element at
//! a time, in a struct, and in a vector's spare room.

use std::mem::{self, MaybeUninit};

struct Noisy(u8);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Point {
    across: i32,
    down: i32,
}

struct Stack<Item, const ROOM: usize> {
    slots: [MaybeUninit<Item>; ROOM],
    len: usize,
}

impl<Item, const ROOM: usize> Stack<Item, ROOM> {
    const fn new() -> Self {
        Stack {
            slots: [const { MaybeUninit::uninit() }; ROOM],
            len: 0,
        }
    }

    fn push(&mut self, item: Item) -> Option<&mut Item> {
        let slot = self.slots.get_mut(self.len)?;
        self.len += 1;
        Some(slot.write(item))
    }

    fn pop(&mut self) -> Option<Item> {
        self.len = self.len.checked_sub(1)?;
        // SAFETY: each slot below the length was written, and the length no longer counts this one.
        Some(unsafe { self.slots[self.len].assume_init_read() })
    }
}

impl<Item, const ROOM: usize> Drop for Stack<Item, ROOM> {
    fn drop(&mut self) {
        for slot in &mut self.slots[..self.len] {
            // SAFETY: each slot below the length was written.
            unsafe { slot.assume_init_drop() };
        }
    }
}

fn filled<Item: Default>() -> Item {
    let mut slot = MaybeUninit::uninit();
    slot.write(Item::default());
    // SAFETY: it was written.
    unsafe { slot.assume_init() }
}

pub fn main() {
    let mut slot = MaybeUninit::<Point>::uninit();
    let written = slot.write(Point { across: 1, down: 2 });
    written.down += 5;
    // SAFETY: it was written.
    unsafe {
        slot.assume_init_mut().across = 9;
        println!("{:?}", slot.assume_init_ref());
        println!("{:?} {:?}", slot.assume_init_read(), slot.assume_init());
    }
    println!(
        "{:?} {} {:?}",
        filled::<Point>(),
        filled::<u64>(),
        filled::<String>()
    );

    // A write over a value drops nothing.
    let mut noisy = MaybeUninit::new(Noisy(1));
    noisy.write(Noisy(2));
    // SAFETY: it was written.
    let taken = unsafe { noisy.assume_init() };
    println!("taken {}", taken.0);
    drop(taken);
    let _forgotten = MaybeUninit::new(Noisy(3));

    let mut words: [MaybeUninit<String>; 3] = [const { MaybeUninit::uninit() }; 3];
    for (index, word) in words.iter_mut().enumerate() {
        word.write("w".repeat(index + 1));
    }
    let words = words.map(|word| {
        // SAFETY: each was written.
        unsafe { word.assume_init() }
    });
    println!("{words:?}");

    let mut stack = Stack::<Noisy, 3>::new();
    for number in 10..14 {
        match stack.push(Noisy(number)) {
            Some(pushed) => pushed.0 += 10,
            None => println!("full"),
        }
    }
    println!("popped {}", stack.pop().map_or(0, |popped| popped.0));
    drop(stack);

    let mut numbers: Vec<u16> = Vec::with_capacity(4);
    for (index, room) in (1_u16..).zip(numbers.spare_capacity_mut().iter_mut().take(3)) {
        room.write(index * 100);
    }
    // SAFETY: the first three were written.
    unsafe { numbers.set_len(3) };
    println!("{numbers:?}");

    let zeroed: (u8, bool, [i16; 2], Option<char>) = (0, false, [0; 2], None);
    // SAFETY: every field is valid as zeros, but the option, which is not read.
    let made = unsafe { MaybeUninit::<(u8, bool, [i16; 2])>::zeroed().assume_init() };
    println!("{}", made == (zeroed.0, zeroed.1, zeroed.2));
    println!("{}", mem::size_of::<MaybeUninit<Point>>());
}
