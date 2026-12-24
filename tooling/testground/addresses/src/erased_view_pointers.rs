//! Covers: fixtures_addresses::erased_views.
//! Pointers to slices and to text: each has the address of its first element or byte, which a
//! pointer erased to `*const ()` keeps, by `cast` and by `as`, in generic code too; text lent to
//! change lies where it does shared; pointers to slices and to text compare, order and hash by
//! that address and then their length; and a reference to the unit, a local or a field of one,
//! lies where its place does. No address is printed: only what must hold of them.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::ptr;

struct Holder {
    count: u32,
    nothing: (),
}

fn hashed<Value: Hash>(value: Value) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn erased_slice(values: &[u32]) -> (usize, usize, usize) {
    let pointer: *const [u32] = values;
    let cast = pointer.cast::<()>();
    let erased = pointer as *const ();
    (pointer.addr(), cast.addr(), erased.addr())
}

fn erased_text(text: &str) -> (usize, usize, usize) {
    let pointer: *const str = text;
    (
        pointer.addr(),
        pointer.cast::<()>().addr(),
        (pointer as *const ()).addr(),
    )
}

fn changed_text(text: &mut str) -> usize {
    ptr::from_mut(text).addr()
}

fn generic_erased<Element>(values: &[Element]) -> (usize, usize) {
    let pointer = ptr::from_ref(values);
    (pointer.addr(), pointer.cast::<()>().addr())
}

#[expect(
    ambiguous_wide_pointer_comparisons,
    reason = "the fixture compares wide pointers by their address and then their length"
)]
#[expect(
    clippy::eq_op,
    reason = "a pointer to text compared with itself is equal by address and length"
)]
fn compared(values: &[u32], text: &str) {
    let head: *const [u32] = &values[..1];
    let tail: *const [u32] = &values[1..];
    let whole: *const [u32] = values;
    let words: *const str = text;
    let rest: *const str = &text[1..];
    println!(
        "slices {} {} {} {} {}",
        head < tail,
        head == whole,
        head.addr() == whole.addr(),
        hashed(head) == hashed(head),
        hashed(head) == hashed(whole)
    );
    println!(
        "text {} {} {} {}",
        words < rest,
        words == words,
        rest.addr() - words.addr(),
        hashed(words) == hashed(rest)
    );
}

fn units() {
    let unit = ();
    let holder = Holder {
        count: 3,
        nothing: (),
    };
    let shown = format!("{:p}", &unit);
    println!(
        "units {} {} {} {}",
        shown.starts_with("0x"),
        ptr::eq(&unit, &unit),
        ptr::from_ref(&holder.nothing).addr() == ptr::from_ref(&holder).addr() + 4,
        holder.count
    );
}

pub fn main() {
    let values = vec![1_u32, 2, 3, 4];
    let mut text = String::from("text");
    let (start, cast, erased) = erased_slice(&values[1..]);
    let (whole, _, _) = erased_slice(&values);
    println!(
        "erased slice {} {} {}",
        start == cast,
        start == erased,
        start - whole
    );
    let (lying, cast, erased) = erased_text(&text[1..]);
    let (first, _, _) = erased_text(&text);
    let changed = changed_text(text.as_mut_str());
    println!(
        "erased text {} {} {} {}",
        lying == cast,
        lying == erased,
        lying - first,
        changed == first
    );
    let (generic, generic_cast) = generic_erased(&values[2..]);
    println!("generic {} {}", generic == generic_cast, generic - whole);
    compared(&values, &text);
    units();
}
