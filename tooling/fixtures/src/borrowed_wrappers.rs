//! Generic code lent a box, a box of a box or a `ManuallyDrop` of its type parameter, which writes,
//! swaps, replaces and takes what the wrapper holds and lends it on, of a struct, a number and a
//! value with a destructor; and a branch a literal condition never takes.

use std::mem::ManuallyDrop;

#[derive(Debug, Default, Clone)]
struct Held(u32);

#[derive(Debug)]
struct Loud(u8);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

#[expect(
    clippy::derivable_impls,
    reason = "the value is made by an impl of the program's"
)]
impl Default for Loud {
    fn default() -> Self {
        Loud(0)
    }
}

fn reset<T: Default>(slot: &mut Box<T>) {
    **slot = T::default();
}

#[expect(clippy::replace_box, reason = "a box is given another box whole")]
fn whole<T>(slot: &mut Box<T>, value: T) {
    *slot = Box::new(value);
}

fn through<T: Default>(slot: &mut Box<T>) {
    reset(slot);
}

fn lent<T>(slot: &mut Box<T>) -> &mut Box<T> {
    slot
}

fn inner<T>(slot: &mut Box<T>) -> &mut T {
    slot
}

fn emptied<T: Default>(slot: &mut Box<T>) -> T {
    std::mem::take(&mut **slot)
}

fn exchanged<T>(left: &mut Box<T>, right: &mut Box<T>) {
    std::mem::swap(left, right);
    std::mem::swap(&mut **left, &mut **right);
    std::mem::swap(left, right);
}

#[expect(clippy::redundant_allocation, reason = "a box of a box is borrowed")]
fn nested<T: Default>(slot: &mut Box<Box<T>>, value: T) -> T {
    let old = std::mem::replace(&mut ***slot, value);
    if cfg!(any()) {
        ***slot = T::default();
    }
    old
}

fn kept<T: Clone>(slot: &mut ManuallyDrop<T>) -> T {
    let held: &mut T = slot;
    held.clone()
}

fn replaced<T>(slot: &mut ManuallyDrop<T>, value: T) -> T {
    std::mem::replace(&mut **slot, value)
}

fn stored<T>(slot: &mut ManuallyDrop<T>, value: T) {
    **slot = value;
}

fn freed<T>(slot: &mut ManuallyDrop<T>) {
    // SAFETY: each caller frees its slot once and reads it no more.
    unsafe { ManuallyDrop::drop(slot) }
}

#[expect(clippy::replace_box, reason = "a box is given another box whole")]
fn structs() {
    let mut held = Box::new(Held(4));
    reset(&mut held);
    println!("{held:?}");
    whole(&mut held, Held(7));
    println!("{held:?}");
    through(&mut held);
    println!("{held:?}");
    lent(&mut held).0 = 9;
    println!("{held:?}");
    *lent(&mut held) = Box::new(Held(11));
    println!("{held:?}");
    inner(&mut held).0 += 1;
    println!("{held:?}");
    let mut slot = ManuallyDrop::new(Held(3));
    println!("{:?}", kept(&mut slot));
    println!("{:?} {:?}", replaced(&mut slot, Held(8)), *slot);
}

fn numbers() {
    let mut number = Box::new(5_u32);
    reset(&mut number);
    println!("{number}");
    whole(&mut number, 6);
    *inner(&mut number) += 1;
    **lent(&mut number) += 1;
    println!("{number}");
    let mut far = Box::new(Box::new(3_u8));
    println!("{} {far}", nested(&mut far, 4));
    let (mut left, mut right) = (Box::new(1_u8), Box::new(2_u8));
    exchanged(&mut left, &mut right);
    println!("{left} {right} {}", emptied(&mut left));
    let mut count = ManuallyDrop::new(3_u32);
    println!("{} {}", kept(&mut count), replaced(&mut count, 4));
    stored(&mut count, 5);
    println!("{}", *count);
}

fn dropped() {
    let mut loud = ManuallyDrop::new(Loud(1));
    stored(&mut loud, Loud(2));
    println!("stored {}", loud.0);
    freed(&mut loud);
    let mut deep = Box::new(Box::new(Loud(3)));
    println!("{:?} {deep:?}", nested(&mut deep, Loud(4)));
    let (mut one, mut two) = (Box::new(Loud(5)), Box::new(Loud(6)));
    exchanged(&mut one, &mut two);
    println!("{one:?} {two:?}");
    println!("{:?}", emptied(&mut one));
    reset(&mut two);
    whole(&mut two, Loud(9));
    println!("end");
}

pub fn main() {
    structs();
    numbers();
    dropped();
}
