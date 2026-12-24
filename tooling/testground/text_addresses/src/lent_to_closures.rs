//! What an island lends a closure of the program's lies where the island has it: the closure reads
//! the address of a value, of a part of one and of a slice as the island's own code would.

use std::cell::RefCell;

/// Sets the function it is written in aside.
macro_rules! set_aside {
    () => {
        let held = 0_u8;
        let pointer = &raw const held;
        // SAFETY: the pointer is to a local that is alive.
        let _ = unsafe { pointer.read() };
    };
}

fn address<T: ?Sized>(place: &T) -> usize {
    std::ptr::from_ref(place).cast::<()>().addr()
}

pub struct Pair {
    pub near: u8,
    pub far: u64,
}

#[expect(
    clippy::redundant_closure,
    reason = "the fixture hands the library a closure of its own, which calls `see` with what it is lent"
)]
fn each<See: FnMut(&u32)>(numbers: Vec<u32>, mut see: See) {
    set_aside!();
    numbers.iter().for_each(|number| see(number));
}

#[expect(
    clippy::redundant_closure,
    reason = "the fixture hands the library a closure of its own, which calls `see` with what it is lent"
)]
fn each_pair<See: FnMut(&Pair)>(pairs: Vec<Pair>, mut see: See) {
    set_aside!();
    pairs.iter().for_each(|pair| see(pair));
}

#[expect(
    clippy::redundant_closure,
    reason = "the fixture hands the library a closure of its own, which calls `see` with what it is lent"
)]
fn runs<See: FnMut(&[u16])>(numbers: Vec<u16>, mut see: See) {
    set_aside!();
    see(&numbers);
    numbers.chunks(2).for_each(|run| see(run));
}

fn same<Same: Fn(&u32, &u32) -> bool>(compare: Same) -> (bool, bool) {
    set_aside!();
    let held = [7, 7];
    let [first, second] = &held;
    (compare(first, first), compare(first, second))
}

/// How far each lies from the first.
fn offsets(seen: &[usize]) -> Vec<usize> {
    seen.iter()
        .map(|at| at - seen.first().copied().unwrap_or_default())
        .collect()
}

pub fn main() {
    let seen = RefCell::new(Vec::new());
    each(vec![1, 2, 3], |number| {
        seen.borrow_mut().push(address(number));
    });
    println!("numbers {:?}", offsets(&seen.take()));
    each_pair(
        vec![Pair { near: 1, far: 2 }, Pair { near: 3, far: 4 }],
        |pair| {
            seen.borrow_mut()
                .push(address(&pair.far).abs_diff(address(pair)));
            println!("read {} {}", pair.near, pair.far);
        },
    );
    let [first, second] = seen.take().try_into().unwrap_or([0, 1]);
    println!("parts {}", first == second);
    runs(vec![1, 2, 3, 4, 5], |run| {
        seen.borrow_mut().push(address(run));
        println!(
            "run {run:?} {}",
            address(&run[run.len() - 1]) - address(run)
        );
    });
    println!("runs {:?}", offsets(&seen.take()));
    println!(
        "same {:?}",
        same(|left, right| std::ptr::eq(left, right) && *left == *right)
    );
}
