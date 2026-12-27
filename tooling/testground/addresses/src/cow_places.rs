//! A `Cow` a conversion makes of an array, borrowed whole or a range of it, and one generic code
//! makes of what it is handed, borrow the place they were made of: what each lends lies where the
//! array's elements, or the value, do, read here, by an impl of a trait for every `Cow`, and by
//! generic code and generic methods that reach that impl through a bound, beside another bound,
//! beside the standard library's views of it, and given back inside other types: behind shared
//! references, inside holders of the standard library's, in a struct with a destructor and in one
//! that holds itself, behind a `&mut`, in slices, behind a raw pointer, in an enum that holds
//! itself at its arguments swapped, in guards, ranges, iterators, entries, a cursor and a reader's
//! adapter, wrappers, a function, and beside a trait object generic over it; and handed to generic
//! code by the caller the same ways, behind a `&mut` it writes through, in slices, a cell, an option
//! and a struct, given back by a trait object's methods, in a nest that holds itself one option
//! deeper through each reference, and as a thread's key; read by a closure that shares them while
//! the call runs, lent by `&mut` in a vector and to a trait object's method, given back in a struct
//! whose item is a projection that holds itself, and by the function a trait object holds; shared
//! in a map, a set, an entry and an iterator; lent by `&mut` to a trait object a nest that holds
//! itself holds; forced as a lazy cell's value, which sees the line that forces it; and in a cell
//! and a lock borrowed through the bound while a closure borrows the caller's.

use std::borrow::{Borrow, Cow};
use std::cell::Cell;
use std::fmt::Debug;
use std::ops::Deref;
use std::ptr;

mod given_back;
mod handed;

fn address<Held: ?Sized>(place: &Held) -> usize {
    ptr::from_ref(place).cast::<()>().addr()
}

/// How far from `first` what `cow` lends lies.
#[expect(
    clippy::ptr_arg,
    reason = "the helper reads what a `Cow` lends through the `Cow`"
)]
fn offset(cow: &Cow<'_, [u32]>, first: usize) -> usize {
    address(&**cow) - first
}

/// A `Cow` that borrows `value`, of any type that has an owned form.
fn borrowed<Borrowed: ?Sized + ToOwned>(value: &Borrowed) -> Cow<'_, Borrowed> {
    Cow::Borrowed(value)
}

/// Where what a value lends lies, read by an impl for every `Cow`.
trait Lent {
    fn lent_address(&self) -> usize;
}

impl<Borrowed: ?Sized + ToOwned> Lent for Cow<'_, Borrowed> {
    fn lent_address(&self) -> usize {
        address(&**self)
    }
}

/// Where what `lending` lends lies, read through the bound.
fn lent_through<Lending: Lent + ?Sized>(lending: &Lending) -> usize {
    lending.lent_address()
}

/// `lending` given back, as generic code over the bound holds it.
fn passed<Lending: Lent>(lending: Lending) -> Lending {
    lending
}

/// Where what `lending` lends lies and how it is written, by two bounds of one parameter.
fn lent_shown<Lending: Lent + Debug + ?Sized>(lending: &Lending) -> (usize, String) {
    (lending.lent_address(), format!("{lending:?}"))
}

/// What reads where a value lends lies by methods generic over the bound.
trait Reader {
    fn read_through<Lending: Lent + ?Sized>(&self, lending: &Lending) -> usize;
    fn handed_back<Lending: Lent>(&self, lending: Lending) -> Lending;
}

struct Probe;

impl Reader for Probe {
    fn read_through<Lending: Lent + ?Sized>(&self, lending: &Lending) -> usize {
        lending.lent_address()
    }

    fn handed_back<Lending: Lent>(&self, lending: Lending) -> Lending {
        lending
    }
}

/// Where what `lending` lends lies, read by the impl for every `Cow` and by the standard library's
/// `Deref`, `AsRef` and `Borrow` of it.
fn lent_viewed<Lending>(lending: &Lending) -> [usize; 4]
where
    Lending: Lent + Deref<Target = [u32]> + AsRef<[u32]> + Borrow<[u32]> + ?Sized,
{
    [
        lending.lent_address(),
        address(&**lending),
        address(AsRef::<[u32]>::as_ref(lending)),
        address(Borrow::<[u32]>::borrow(lending)),
    ]
}

/// Where what `slot` held lends lies, once it holds `next`, or nothing where that is none.
fn refilled<Lending: Lent>(slot: &mut Option<Lending>, next: Option<Lending>) -> Option<usize> {
    let before = slot.as_ref().map(Lent::lent_address);
    *slot = next;
    before
}

/// `lending` given back beside how often this was called, which `calls` counts.
fn counted<Lending: Lent>(calls: &Cell<u32>, lending: Lending) -> (Lending, u32) {
    calls.set(calls.get() + 1);
    (lending, calls.get())
}

/// Each way a value the caller lends to change holds a `Cow`, and the bound's method as a function.
fn lent_to_change(array: &[u32; 3]) {
    let first = address(&array[0]);
    let mut slot = Some(Cow::from(&array[1..]));
    let before = refilled(&mut slot, Some(Cow::from(&array[2..])));
    println!(
        "{:?} {:?} {slot:?}",
        before.map(|at| at - first),
        slot.as_ref().map(|cow| address(&**cow) - first),
    );
    println!(
        "{:?} {slot:?}",
        refilled(&mut slot, None).map(|at| at - first)
    );
    let row = [Cow::from(&array[..]), Cow::from(&array[1..])];
    println!(
        "{:?} {:?}",
        row.iter()
            .map(Lent::lent_address)
            .map(|at| at - first)
            .collect::<Vec<_>>(),
        row.iter()
            .map(lent_through)
            .map(|at| at - first)
            .collect::<Vec<_>>(),
    );
    let given = row.map(passed);
    println!(
        "{:?} {given:?}",
        given
            .iter()
            .map(|cow| address(&**cow) - first)
            .collect::<Vec<_>>(),
    );
    let calls = Cell::new(0);
    let (back, call) = counted(&calls, Cow::from(&array[1..]));
    println!("{} {call} {}", address(&*back) - first, calls.get());
}

/// How far from the array's first element a `Cow` of a range of it lends, read by a reader
/// generic code is handed.
fn read_via<Reading: Reader>(reader: &Reading, array: &[u32; 3]) -> usize {
    let lent: Cow<'_, [u32]> = Cow::from(&array[1..]);
    reader.read_through(&lent) - address(&array[0])
}
pub fn main() {
    let array = [1u32, 2, 3];
    let first = address(&array[0]);
    let whole: Cow<'_, [u32]> = Cow::from(&array);
    let ranged: Cow<'_, [u32]> = Cow::from(&array[1..]);
    let into: Cow<'_, [u32]> = (&array).into();
    let coerced: Cow<'_, [u32]> = Cow::Borrowed(&array);
    println!(
        "{} {} {} {}",
        address(&*whole) == first,
        address(&*ranged) - first,
        address(&*into) == first,
        address(&*coerced) == first,
    );
    println!("{whole:?} {ranged:?} {into:?} {coerced:?}");
    let number = 7u32;
    let value = borrowed(&number);
    let tail = borrowed(&array[2..]);
    println!(
        "{} {} {value:?} {tail:?}",
        address(&*value) == address(&number),
        address(&*tail) - first,
    );
    println!(
        "{} {} {} {}",
        whole.lent_address() == first,
        ranged.lent_address() - first,
        coerced.lent_address() == first,
        value.lent_address() == address(&number),
    );
    println!(
        "{} {} {}",
        lent_through(&whole) == first,
        lent_through(&ranged) - first,
        lent_through(&value) == address(&number),
    );
    let (shown_at, shown) = lent_shown(&ranged);
    println!("{} {shown}", shown_at - first);
    let back = Probe.handed_back(Cow::from(&array[..2]));
    println!(
        "{} {} {} {back:?}",
        Probe.read_through(&ranged) - first,
        read_via(&Probe, &array),
        address(&*back) == first,
    );
    let [lent, dereferenced, viewed, borrowed_at] = lent_viewed(&ranged);
    println!(
        "{} {} {} {}",
        lent - first,
        dereferenced - first,
        viewed - first,
        borrowed_at - first,
    );
    lent_to_change(&array);
    given_back::cases(&array);
    handed::cases(&array, ranged);
}
