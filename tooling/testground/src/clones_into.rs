//! Covers: fixtures::cloned_into.
//! `ToOwned::clone_into` of text, of slices of copies and of values that are not `Copy`, of
//! operating-system text, of a path, of a value `Clone` makes, of a value whose `ToOwned` impl is
//! its own and of a `CStr`: what each place holds after,
//! its room, and each clone and drop in order. A tracked `clone_from` or `clone` the library calls,
//! here and in a slice, a cell and a vector, reports the library's line. Each through a type
//! parameter, where an impl's own `clone_into` is the one called; a vector's, an option's, a
//! result's, a `Reverse`'s, a box's, a boxed slice's, an array's, a string's, a hash map's and a
//! `Cow`'s own `clone_from` through one, which copies elements that are `Copy`, and the provided
//! one of a tuple, an `Rc` and a `Pin`, each dropping what it replaces.

use std::borrow::Borrow;
use std::ffi::{CString, OsStr, OsString};
use std::path::{Path, PathBuf};

/// A ticket `Clone` does not make, whose owned form is a stub holding it.
#[derive(Debug)]
struct Ticket(u32);

#[derive(Debug)]
struct Stub {
    ticket: Ticket,
    issued: u32,
}

impl Borrow<Ticket> for Stub {
    fn borrow(&self) -> &Ticket {
        &self.ticket
    }
}

impl ToOwned for Ticket {
    type Owned = Stub;

    fn to_owned(&self) -> Stub {
        println!("to_owned {}", self.0);
        Stub {
            ticket: Ticket(self.0),
            issued: self.0 * 2,
        }
    }
}

impl Drop for Stub {
    fn drop(&mut self) {
        println!("drop stub {} {}", self.ticket.0, self.issued);
    }
}

#[derive(Debug)]
struct Noted(u32);

impl Clone for Noted {
    fn clone(&self) -> Self {
        println!("clone {}", self.0);
        Noted(self.0)
    }

    fn clone_from(&mut self, source: &Self) {
        println!("clone_from {} over {}", source.0, self.0);
        self.0 = source.0;
    }
}

impl Drop for Noted {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

pub fn main() {
    let mut text = String::with_capacity(32);
    text.push_str("before");
    "after".clone_into(&mut text);
    println!("{text} {}", text.capacity());
    let mut small = String::from("ab");
    "longer text".clone_into(&mut small);
    println!("{small} {}", small.capacity());

    let mut numbers = vec![9_u8; 10];
    [1_u8, 2, 3][..].clone_into(&mut numbers);
    println!("{numbers:?} {}", numbers.capacity());
    let mut few = vec![7_u16];
    [1_u16, 2, 3, 4, 5][..].clone_into(&mut few);
    println!("{few:?} {}", few.capacity());

    let mut kept = vec![Noted(10), Noted(11), Noted(12)];
    let shorter = [Noted(1), Noted(2)];
    shorter[..].clone_into(&mut kept);
    println!("{kept:?} {}", kept.capacity());
    let mut grown = vec![Noted(20)];
    let longer = [Noted(3), Noted(4), Noted(5)];
    longer[..].clone_into(&mut grown);
    println!("{grown:?} {}", grown.capacity());

    let mut os = OsString::from("old");
    OsStr::new("new text").clone_into(&mut os);
    println!("{os:?}");
    let mut path = PathBuf::from("/old/path");
    Path::new("relative/new").clone_into(&mut path);
    println!("{}", path.display());

    let mut value = Noted(30);
    Noted(31).clone_into(&mut value);
    println!("{value:?}");
    let mut pair = (1_u32, String::from("a"));
    (2_u32, String::from("b")).clone_into(&mut pair);
    println!("{pair:?}");
    let mut stub = Stub {
        ticket: Ticket(40),
        issued: 0,
    };
    Ticket(41).clone_into(&mut stub);
    println!("{stub:?}");
    let mut owned_text = CString::new("old text").unwrap_or_default();
    c"new".clone_into(&mut owned_text);
    println!("{owned_text:?} {}", owned_text.as_bytes().len());
    generic();
    standard();
    println!("end");
}

/// A badge whose `ToOwned` writes its own `clone_into`.
#[derive(Debug)]
struct Badge(u32);

/// What a badge is owned as: the badge, and how many times it was issued.
#[derive(Debug)]
struct Pass {
    badge: Badge,
    issued: u32,
}

impl Borrow<Badge> for Pass {
    fn borrow(&self) -> &Badge {
        &self.badge
    }
}

impl ToOwned for Badge {
    type Owned = Pass;

    fn to_owned(&self) -> Pass {
        Pass {
            badge: Badge(self.0),
            issued: 1,
        }
    }

    fn clone_into(&self, target: &mut Pass) {
        println!("badge clone_into {} over {}", self.0, target.badge.0);
        target.badge = Badge(self.0);
        target.issued += 1;
    }
}

/// A value that is `Copy` with a `clone` of its own, which copying does not call.
#[derive(Debug, Copy)]
struct Loud(u32);

#[expect(
    clippy::non_canonical_clone_impl,
    reason = "the case holds a clone that says it ran, which a copy must not call"
)]
impl Clone for Loud {
    fn clone(&self) -> Self {
        println!("loud clone {}", self.0);
        Loud(self.0)
    }
}

fn cloned_into<Borrowed: ToOwned + ?Sized>(value: &Borrowed, target: &mut Borrowed::Owned) {
    value.clone_into(target);
}

fn refilled<Value: Clone>(target: &mut Value, source: &Value) {
    target.clone_from(source);
}

fn generic() {
    let mut text = String::with_capacity(16);
    cloned_into("generic", &mut text);
    let mut kept = vec![Noted(50), Noted(51), Noted(52)];
    cloned_into(&[Noted(53)][..], &mut kept);
    let mut copies = vec![Loud(1)];
    cloned_into(&[Loud(2), Loud(3)][..], &mut copies);
    println!("generic {text} {} {kept:?} {copies:?}", text.capacity());
    let mut stub = Stub {
        ticket: Ticket(54),
        issued: 0,
    };
    cloned_into(&Ticket(55), &mut stub);
    let mut pass = Pass {
        badge: Badge(56),
        issued: 0,
    };
    cloned_into(&Badge(57), &mut pass);
    println!("{stub:?} {pass:?}");
    let mut longer = vec![Noted(57), Noted(58)];
    refilled(&mut longer, &vec![Noted(59)]);
    let mut shorter = vec![Noted(60)];
    refilled(&mut shorter, &vec![Noted(61), Noted(62)]);
    let mut loud = vec![Loud(4)];
    refilled(&mut loud, &vec![Loud(5), Loud(6)]);
    println!("vectors {longer:?} {shorter:?} {loud:?}");
}

fn standard() {
    let mut both = Some(Noted(1));
    both.clone_from(&Some(Noted(2)));
    refilled(&mut both, &Some(Noted(3)));
    let mut emptied = Some(Noted(4));
    refilled(&mut emptied, &None);
    let mut filled = None;
    refilled(&mut filled, &Some(Noted(5)));
    let mut result: Result<Noted, Noted> = Ok(Noted(6));
    refilled(&mut result, &Ok(Noted(7)));
    refilled(&mut result, &Err(Noted(8)));
    println!("{both:?} {emptied:?} {filled:?} {result:?}");
    let mut reverse = std::cmp::Reverse(Noted(10));
    refilled(&mut reverse, &std::cmp::Reverse(Noted(11)));
    let mut boxed = Box::new(Noted(12));
    refilled(&mut boxed, &Box::new(Noted(13)));
    let mut slice: Box<[Noted]> = Box::new([Noted(14)]);
    refilled(&mut slice, &(Box::new([Noted(15)]) as Box<[Noted]>));
    refilled(
        &mut slice,
        &(Box::new([Noted(16), Noted(17)]) as Box<[Noted]>),
    );
    let mut array = [Noted(18)];
    refilled(&mut array, &[Noted(19)]);
    let mut copies = [Loud(7)];
    refilled(&mut copies, &[Loud(8)]);
    println!("{reverse:?} {boxed:?} {slice:?} {array:?} {copies:?}");
    let mut text = String::with_capacity(40);
    refilled(&mut text, &String::from("after"));
    let mut map = std::collections::HashMap::from([(1_u8, Noted(20))]);
    refilled(
        &mut map,
        &std::collections::HashMap::from([(2_u8, Noted(21))]),
    );
    let mut owned: std::borrow::Cow<'_, [Noted]> = std::borrow::Cow::Owned(vec![Noted(22)]);
    refilled(
        &mut owned,
        &std::borrow::Cow::Owned(vec![Noted(23), Noted(24)]),
    );
    println!("{text} {} {map:?} {owned:?}", text.capacity());
    let mut pair = (Noted(25), 1_u8);
    refilled(&mut pair, &(Noted(26), 2));
    let shared = std::rc::Rc::new(Noted(27));
    let mut counted = std::rc::Rc::new(Noted(28));
    refilled(&mut counted, &shared);
    let mut pinned = Box::pin(Noted(29));
    refilled(&mut pinned, &Box::pin(Noted(30)));
    println!(
        "{pair:?} {counted:?} {} {pinned:?}",
        std::rc::Rc::strong_count(&shared)
    );
}

/// A value whose own `clone_from` tracks its caller, and panics where it is called from.
#[derive(Debug)]
struct Tripped(u32);

impl Clone for Tripped {
    fn clone(&self) -> Self {
        Tripped(self.0)
    }

    #[track_caller]
    fn clone_from(&mut self, source: &Self) {
        panic!("clone_from {} over {}", source.0, self.0);
    }
}

/// A value whose `clone` tracks its caller and panics, and whose `clone_from` is the provided one.
#[derive(Debug)]
struct Traced(u32);

impl Clone for Traced {
    #[track_caller]
    fn clone(&self) -> Self {
        panic!("clone {}", self.0);
    }
}

pub fn panic_case_clone_into_reaches_clone_from() {
    let mut value = Tripped(1);
    Tripped(2).clone_into(&mut value);
}

pub fn panic_case_provided_clone_from_reaches_clone() {
    let mut value = Traced(1);
    value.clone_from(&Traced(2));
}

pub fn panic_case_clone_into_reaches_provided_clone_from() {
    let mut value = Traced(1);
    Traced(2).clone_into(&mut value);
}

pub fn panic_case_clone_from_slice_reaches_clone_from() {
    let mut values = [Tripped(1)];
    values.clone_from_slice(&[Tripped(2)]);
}

pub fn panic_case_clone_from_slice_reaches_clone() {
    let mut values = [Traced(1)];
    values.clone_from_slice(&[Traced(2)]);
}

pub fn panic_case_fill_reaches_clone_from() {
    let mut values = [Tripped(1), Tripped(2)];
    values.fill(Tripped(3));
}

pub fn panic_case_ref_cell_reaches_clone_from() {
    let mut cell = std::cell::RefCell::new(Tripped(1));
    cell.clone_from(&std::cell::RefCell::new(Tripped(2)));
}

pub fn panic_case_vector_reaches_clone_from() {
    let mut values = vec![Tripped(1)];
    values.clone_from(&vec![Tripped(2)]);
}

pub fn panic_case_generic_clone_into_reaches_clone_from() {
    let mut value = Tripped(1);
    cloned_into(&Tripped(2), &mut value);
}

pub fn panic_case_generic_vector_reaches_clone_from() {
    let mut values = vec![Tripped(1)];
    refilled(&mut values, &vec![Tripped(2)]);
}

pub fn panic_case_generic_option_reaches_clone_from() {
    let mut value = Some(Tripped(1));
    refilled(&mut value, &Some(Tripped(2)));
}

pub fn panic_case_generic_result_reaches_clone_from() {
    let mut value: Result<u8, Tripped> = Err(Tripped(1));
    refilled(&mut value, &Err(Tripped(2)));
}

pub fn panic_case_generic_reverse_reaches_clone_from() {
    let mut value = std::cmp::Reverse(Tripped(1));
    refilled(&mut value, &std::cmp::Reverse(Tripped(2)));
}

pub fn panic_case_generic_box_reaches_clone_from() {
    let mut value = Box::new(Tripped(1));
    refilled(&mut value, &Box::new(Tripped(2)));
}

pub fn panic_case_generic_boxed_slice_reaches_clone_from() {
    let mut values: Box<[Tripped]> = Box::new([Tripped(1)]);
    refilled(&mut values, &(Box::new([Tripped(2)]) as Box<[Tripped]>));
}

pub fn panic_case_generic_array_reaches_clone_from() {
    let mut values = [Tripped(1)];
    refilled(&mut values, &[Tripped(2)]);
}
