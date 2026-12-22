//! Where generic code's pointers point: a field of a generic struct behind `&self` made into a
//! trait object, `self` erased to `*const ()` in a trait's provided method, as `tracing` does, and
//! the pieces of a slice of a type parameter split apart, as `winnow` measures them. Each lies
//! where the value does, for integers held by value as for records.

use std::fmt::Debug;
use std::ptr;

/// Shows what it holds through `Debug`.
struct Shown<T>(T);

/// A record the slices hold.
#[derive(Clone, Copy, Debug)]
struct Pair {
    left: u32,
    right: u16,
}

trait Recorded {
    /// Where what it shows lies, by the address of the trait object made of it.
    fn shown_at(&self) -> usize;
}

impl<T: Debug> Recorded for Shown<T> {
    fn shown_at(&self) -> usize {
        let object: &dyn Debug = &self.0;
        ptr::from_ref(object).cast::<()>().addr()
    }
}

trait Erased {
    /// The value, erased of its type.
    fn erased(&self) -> *const () {
        ptr::from_ref(self).cast()
    }
}

impl Erased for u32 {}
impl Erased for Pair {}
impl<T> Erased for Shown<T> {}

/// How far the second piece of `items` split at `at` starts past the first, in bytes.
fn split_apart<T>(items: &[T], at: usize) -> usize {
    let (head, tail) = items.split_at(at);
    tail.as_ptr().addr().wrapping_sub(head.as_ptr().addr())
}

fn fields() {
    let number = Shown(41u64);
    let pair = Shown(Pair { left: 1, right: 2 });
    println!(
        "fields {} {}",
        number.shown_at() == ptr::from_ref(&number.0).addr(),
        pair.shown_at() == ptr::from_ref(&pair.0).addr()
    );
}

fn provided() {
    let number = 7u32;
    let pair = Pair { left: 3, right: 4 };
    let shown = Shown(5u16);
    println!(
        "provided {} {} {} {}",
        number.erased() == ptr::from_ref(&number).cast(),
        pair.erased() == ptr::from_ref(&pair).cast(),
        shown.erased() == ptr::from_ref(&shown).cast(),
        pair.left + u32::from(pair.right)
    );
}

fn splits() {
    let bytes = [1u8, 2, 3, 4];
    let pairs = [Pair { left: 5, right: 6 }; 3];
    println!(
        "splits {} {} {}",
        split_apart(&bytes, 1),
        split_apart(&pairs, 2) == 2 * size_of::<Pair>(),
        split_apart(&pairs, 0)
    );
}

pub fn main() {
    fields();
    provided();
    splits();
}
