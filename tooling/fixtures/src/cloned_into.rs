//! `ToOwned::clone_into`, as the impl it reaches writes it: text and a slice of copies written over
//! the string and the vector lent, which keep their room where it is enough and grow as pushing
//! grows them where it is not; a slice of values that are not `Copy`, which cuts the vector to its
//! length, clones over what the vector holds, then clones onto it; operating-system text and a
//! path; a value `Clone` makes, cloned from; and a value whose `ToOwned` impl is its own, and a
//! `CStr`, whose owned value is made and written over the place. A tracked `clone_from` or `clone`
//! the library calls, here and in a slice, a cell and a vector, reports the library's line. Each
//! again through a type parameter, where an impl's own `clone_into` is the one called. A vector's
//! `clone_from` through a type parameter, which is the `clone_into` of the source's elements, and
//! of elements that are `Copy` copies them without their `clone`. The standard library's own
//! `clone_from` of an option, a result, a `Reverse`, a box, a boxed slice, an array, a string, a
//! hash map and set and a `Cow`, directly and through a type parameter, and the provided one of a
//! tuple, an `Rc` and a `Pin`, each dropping what it replaces.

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
    vectors();
    standard();
    println!("end");
}

/// A badge whose `ToOwned` impl writes over the place itself.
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

/// `clone_into` of what generic code only knows is `ToOwned`, which is the impl's.
fn cloned_into<Borrowed: ToOwned + ?Sized>(value: &Borrowed, target: &mut Borrowed::Owned) {
    value.clone_into(target);
}

/// Each impl `clone_into` reaches, through a type parameter.
fn generic() {
    let mut text = String::with_capacity(32);
    text.push_str("before");
    cloned_into("generic", &mut text);
    println!("{text} {}", text.capacity());
    let mut numbers = vec![9_u8; 2];
    cloned_into(&[1_u8, 2, 3][..], &mut numbers);
    println!("{numbers:?} {}", numbers.capacity());
    let mut kept = vec![Noted(50), Noted(51), Noted(52)];
    cloned_into(&[Noted(5), Noted(6)][..], &mut kept);
    println!("{kept:?}");
    let mut os = OsString::from("old");
    cloned_into(OsStr::new("generic os"), &mut os);
    println!("{os:?}");
    let mut path = PathBuf::from("/old");
    cloned_into(Path::new("generic/path"), &mut path);
    println!("{}", path.display());
    let mut value = Noted(60);
    cloned_into(&Noted(61), &mut value);
    println!("{value:?}");
    let mut stub = Stub {
        ticket: Ticket(70),
        issued: 0,
    };
    cloned_into(&Ticket(71), &mut stub);
    println!("{stub:?}");
    let mut pass = Pass {
        badge: Badge(70),
        issued: 0,
    };
    cloned_into(&Badge(72), &mut pass);
    println!("{pass:?}");
    let mut owned_text = CString::new("old").unwrap_or_default();
    cloned_into(c"generic", &mut owned_text);
    println!("{owned_text:?}");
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

/// A value that is `Copy` with a `clone` of its own, which copying does not call.
#[derive(Debug, Copy)]
struct Loud(u32);

#[expect(
    clippy::non_canonical_clone_impl,
    reason = "the fixture holds a clone that says it ran, which a copy must not call"
)]
impl Clone for Loud {
    fn clone(&self) -> Self {
        println!("loud clone {}", self.0);
        Loud(self.0)
    }
}

fn refilled<Value: Clone>(target: &mut Value, source: &Value) {
    target.clone_from(source);
}

fn vectors() {
    let mut longer = vec![Noted(1), Noted(2), Noted(3)];
    refilled(&mut longer, &vec![Noted(7)]);
    println!("longer {longer:?}");
    let mut shorter = vec![Noted(4)];
    refilled(&mut shorter, &vec![Noted(8), Noted(9)]);
    println!("shorter {shorter:?}");
    let mut copies = vec![Loud(1), Loud(2)];
    refilled(&mut copies, &vec![Loud(5), Loud(6), Loud(7)]);
    println!("copies {copies:?}");
    let mut nested = vec![vec![Noted(10)], vec![Noted(11)]];
    refilled(&mut nested, &vec![vec![Noted(12), Noted(13)]]);
    println!("nested {nested:?}");
    let mut owned_copies = vec![Loud(1)];
    cloned_into(&[Loud(3), Loud(4)][..], &mut owned_copies);
    println!("owned copies {owned_copies:?}");
}

fn standard() {
    let mut both = Some(Noted(1));
    both.clone_from(&Some(Noted(2)));
    refilled(&mut both, &Some(Noted(3)));
    let mut emptied = Some(Noted(4));
    refilled(&mut emptied, &None);
    let mut filled = None;
    refilled(&mut filled, &Some(Noted(5)));
    println!("options {both:?} {emptied:?} {filled:?}");
    let mut result: Result<Noted, Noted> = Ok(Noted(6));
    refilled(&mut result, &Ok(Noted(7)));
    refilled(&mut result, &Err(Noted(8)));
    result.clone_from(&Err(Noted(9)));
    println!("result {result:?}");
    let mut reverse = std::cmp::Reverse(Noted(10));
    refilled(&mut reverse, &std::cmp::Reverse(Noted(11)));
    let mut boxed = Box::new(Noted(12));
    refilled(&mut boxed, &Box::new(Noted(13)));
    println!("reverse and box {reverse:?} {boxed:?}");
    let mut slice: Box<[Noted]> = Box::new([Noted(14)]);
    refilled(&mut slice, &(Box::new([Noted(15)]) as Box<[Noted]>));
    refilled(
        &mut slice,
        &(Box::new([Noted(16), Noted(17)]) as Box<[Noted]>),
    );
    let mut array = [Noted(18), Noted(19)];
    refilled(&mut array, &[Noted(20), Noted(21)]);
    let mut copies = [Loud(1), Loud(2)];
    refilled(&mut copies, &[Loud(3), Loud(4)]);
    println!("slices {slice:?} {array:?} {copies:?}");
    let mut text = String::with_capacity(40);
    text.push_str("before");
    refilled(&mut text, &String::from("after"));
    let mut direct = String::with_capacity(30);
    direct.clone_from(&String::from("direct"));
    println!(
        "text {text} {} {direct} {}",
        text.capacity(),
        direct.capacity()
    );
    let mut map = std::collections::HashMap::from([(1_u8, Noted(22))]);
    refilled(
        &mut map,
        &std::collections::HashMap::from([(2_u8, Noted(23))]),
    );
    println!("map {map:?}");
    let mut owned: std::borrow::Cow<'_, [Noted]> = std::borrow::Cow::Owned(vec![Noted(24)]);
    refilled(
        &mut owned,
        &std::borrow::Cow::Owned(vec![Noted(25), Noted(26)]),
    );
    let borrowed = [Noted(27)];
    refilled(&mut owned, &std::borrow::Cow::Borrowed(&borrowed[..]));
    println!("cow {owned:?}");
    let mut pair = (Noted(28), 1_u8);
    refilled(&mut pair, &(Noted(29), 2));
    let shared = std::rc::Rc::new(Noted(30));
    let mut counted = std::rc::Rc::new(Noted(31));
    refilled(&mut counted, &shared);
    println!(
        "provided {pair:?} {counted:?} {}",
        std::rc::Rc::strong_count(&shared)
    );
    let mut pinned = Box::pin(Noted(32));
    refilled(&mut pinned, &Box::pin(Noted(33)));
    println!("pinned {pinned:?}");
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

pub fn panic_case_generic_vector_reaches_clone_from() {
    let mut values = vec![Tripped(1)];
    refilled(&mut values, &vec![Tripped(2)]);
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

pub fn panic_case_generic_clone_into_of_a_slice_reaches_clone_from() {
    let mut values = vec![Tripped(1)];
    cloned_into(&[Tripped(2)][..], &mut values);
}
