//! Covers: fixtures_generic_addresses::generic_places.
//! Where generic code's pointers point: a field of a generic struct behind `&self` made into a
//! trait object, `self` erased to `*const ()` in a trait's provided method, and the pieces of a
//! slice of a type parameter split apart, each where the value lies.

use std::fmt::Debug;
use std::ptr;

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
}
