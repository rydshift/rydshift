//! Covers: fixtures_islands::island_generic_handles.
//! Values of types generic over what they hold that stay in the island, since they hold raw
//! pointers: each instance is laid out and dropped as its own. Translated code holds each by a
//! handle, moves it into a vector and out, lends it, and lets go of it where Rust drops it, so its
//! destructor runs then; one of an instance that is `Copy` is copied, each copy its own.

/// A value of any type behind a raw pointer, with a label.
pub struct Slot<T> {
    value: *mut T,
    label: &'static str,
}

impl<T: std::fmt::Debug> Slot<T> {
    fn new(label: &'static str, value: T) -> Self {
        Slot {
            value: Box::into_raw(Box::new(value)),
            label,
        }
    }

    fn shown(&self) -> String {
        // SAFETY: `value` is the box `new` made, which only `drop` frees.
        format!("{} = {:?}", self.label, unsafe { &*self.value })
    }
}

impl<T> Drop for Slot<T> {
    fn drop(&mut self) {
        println!("drop {}", self.label);
        // SAFETY: as in `shown`, and nothing reads the box after this.
        drop(unsafe { Box::from_raw(self.value) });
    }
}

pub fn number(label: &'static str, value: i64) -> Slot<i64> {
    Slot::new(label, value)
}

pub fn text(label: &'static str, value: &str) -> Slot<String> {
    Slot::new(label, value.to_owned())
}

pub fn shown_number(slot: &Slot<i64>) -> String {
    slot.shown()
}

pub fn shown_text(slot: &Slot<String>) -> String {
    slot.shown()
}

/// Where a value is, which is `Copy` where what it points at is.
#[derive(Clone, Copy)]
pub struct Pointer<T> {
    at: *const T,
}

pub fn pointer(slot: &Slot<i64>) -> Pointer<i64> {
    Pointer { at: slot.value }
}

pub fn pointed(pointer: Pointer<i64>) -> i64 {
    // SAFETY: the slot the pointer was made of outlives it, in `main`.
    unsafe { *pointer.at }
}

fn kept<T>(slots: Vec<T>) -> Vec<T> {
    slots
}

pub fn main() {
    let first = number("first", 1);
    let second = number("second", 2);
    let named = text("named", "island");
    println!("{} {}", shown_number(&first), shown_text(&named));
    let mut slots = kept(vec![first, second]);
    let last = slots.pop();
    println!("{}", last.as_ref().map_or_else(String::new, shown_number));
    drop(last);
    println!("dropped last");
    if let Some(kept_first) = slots.first() {
        let at = pointer(kept_first);
        let copy = at;
        println!("{} {}", pointed(at), pointed(copy));
    }
    drop(named);
    println!("end");
}
