//! Covers: fixtures_generic_addresses::generic_places, fixtures_generic_addresses::generic_guards,
//! fixtures_generic_addresses::generic_ranges.
//! Where generic code's pointers point: a field of a generic struct behind `&self` made into a
//! trait object, `self` erased to `*const ()` in a trait's provided method, and the pieces of a
//! slice of a type parameter split apart, each where the value lies. What a bound's `DerefMut`
//! lends to change, a guard, a box and a reference, is written through, and a range a bound's
//! `Index` gives and text a `Deref` gives lie in the row and the buffer they are of.

use std::borrow::Cow;
use std::cell::RefCell;
use std::fmt::Debug;
use std::ops::{Deref, DerefMut, Index, Range};
use std::ptr;

fn set<Target: DerefMut<Target = i32>>(target: &mut Target, value: i32) {
    **target = value;
}

fn reached_at<Held: ?Sized>(place: &Held) -> usize {
    ptr::from_ref(place).cast::<()>().addr()
}

/// How far `part` of `row` starts from `whole` of it.
fn apart<Row: Index<Range<usize>>>(row: &Row, part: Range<usize>, whole: Range<usize>) -> usize {
    reached_at(&row[part]).wrapping_sub(reached_at(&row[whole]))
}

/// Whether what `holder` dereferences to lies in one place however often it is asked.
fn steady<Holder: Deref>(holder: &Holder) -> bool {
    reached_at(&**holder) == reached_at(holder.deref())
}

struct Labelled<T> {
    label: u8,
    value: T,
}

#[derive(Clone, Copy, Debug)]
struct Pair {
    left: u32,
    right: u16,
}

trait Located {
    fn value_at(&self) -> usize;
}

impl<T: Debug> Located for Labelled<T> {
    fn value_at(&self) -> usize {
        let object: &dyn Debug = &self.value;
        ptr::from_ref(object).cast::<()>().addr()
    }
}

trait Erased {
    fn erased(&self) -> *const () {
        ptr::from_ref(self).cast()
    }
}

impl Erased for u64 {}
impl Erased for Pair {}
impl<T> Erased for Labelled<T> {}

fn split_apart<T>(items: &[T], at: usize) -> usize {
    let (head, tail) = items.split_at(at);
    tail.as_ptr().addr().wrapping_sub(head.as_ptr().addr())
}

pub fn main() {
    let number = Labelled {
        label: 1,
        value: 9u32,
    };
    let pair = Labelled {
        label: 2,
        value: Pair { left: 1, right: 2 },
    };
    println!(
        "fields {} {} {}",
        number.value_at() == ptr::from_ref(&number.value).addr(),
        pair.value_at() == ptr::from_ref(&pair.value).addr(),
        number.label + pair.label
    );
    let wide = 11u64;
    let record = Pair { left: 3, right: 4 };
    println!(
        "provided {} {} {} {}",
        wide.erased() == ptr::from_ref(&wide).cast(),
        record.erased() == ptr::from_ref(&record).cast(),
        pair.erased() == ptr::from_ref(&pair).cast(),
        record.left + u32::from(record.right)
    );
    let words = [1u16, 2, 3];
    let pairs = [record; 4];
    println!(
        "splits {} {}",
        split_apart(&words, 2),
        split_apart(&pairs, 3) == 3 * size_of::<Pair>()
    );
    let cell = RefCell::new(6);
    set(&mut cell.borrow_mut(), 8);
    let mut boxed = Box::new(4);
    set(&mut boxed, 5);
    let mut referred = 6;
    set(&mut &mut referred, 7);
    println!("lent {} {boxed} {referred}", cell.into_inner());
    let owned: Cow<str> = Cow::Owned(String::from("owned"));
    println!(
        "reached {} {} {} {}",
        apart(&vec![1u32, 2, 3], 1..2, 0..3),
        apart(&[1u16, 2, 3], 2..3, 0..3),
        steady(&owned),
        steady(&String::from("string"))
    );
}
