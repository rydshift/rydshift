//! Covers: fixtures_addresses::boxed_round_trips.
//! A box given up by `Box::into_raw` and taken back by `Box::from_raw`: of a number, a struct, a
//! trait object, a slice, text, `()` and a closure, written through the pointer between, and of a
//! value generic code boxes, each read where it lies before and after; and a trait object's taken
//! back as a struct that only wraps it, and as one that wraps that, lying where the object does.
//! A pointer to a trait object, to bytes or to text made one to a struct that ends in it: beside a
//! marker, an empty struct, `()` and an empty array, which take no bytes; with a destructor of its
//! own, which runs before the object's, at the struct's level and one below it; and over bytes and
//! text, borrowed and boxed, read, written in place, and lying where their first byte does.

use std::fmt::Debug;
use std::marker::PhantomData;
use std::ptr;

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

trait Shape: Debug {
    fn area(&self) -> i32;
}

impl Shape for Point {
    fn area(&self) -> i32 {
        self.x.wrapping_mul(self.y)
    }
}

impl Drop for Point {
    fn drop(&mut self) {
        println!("drop {} {}", self.x, self.y);
    }
}

/// A trait object that ends the value: a pointer to one is a pointer to its object.
struct Outlined(dyn Shape);

/// What wraps one again.
struct Framed(Outlined);

impl Outlined {
    fn boxed(shape: Box<dyn Shape>) -> Box<Outlined> {
        // SAFETY: an `Outlined` is its trait object, with the same vtable.
        unsafe { Box::from_raw(Box::into_raw(shape) as *mut Outlined) }
    }

    fn area(&self) -> i32 {
        self.0.area()
    }
}

/// A struct that takes no bytes.
#[derive(Debug)]
struct Nothing;

/// A trait object beside fields that take no bytes, which lie where it does.
struct Tagged<Marker> {
    marker: PhantomData<Marker>,
    nothing: Nothing,
    unit: (),
    none: [i32; 0],
    shown: dyn Shape,
}

/// A trait object that ends a struct with a destructor of its own.
struct Announced(dyn Shape);

impl Drop for Announced {
    fn drop(&mut self) {
        println!("announced drop {}", self.0.area());
    }
}

/// What wraps one again, without a destructor of its own.
struct Heralded(Announced);

/// Bytes that end a struct: a pointer to them is a pointer to it, whose length is theirs.
struct Letters([u8]);

impl Letters {
    fn new(bytes: &[u8]) -> &Letters {
        // SAFETY: a `Letters` is its bytes, so a pointer to them is a pointer to it.
        unsafe { &*(ptr::from_ref(bytes) as *const Letters) }
    }
}

/// Bytes wrapped twice, the outer struct with a destructor of its own.
struct Counted(Letters);

impl Drop for Counted {
    fn drop(&mut self) {
        println!("counted drop {:?}", &self.0.0);
    }
}

/// Text that ends a struct.
struct Name(str);

impl Name {
    fn new(text: &str) -> &Name {
        // SAFETY: a `Name` is its text, so a pointer to it is a pointer to the struct.
        unsafe { &*(ptr::from_ref(text) as *const Name) }
    }
}

/// A box generic code makes, given up as a raw pointer and taken back, read where it lies each way.
fn round<Held: Debug>(held: Held) -> (bool, Box<Held>) {
    let boxed = Box::new(held);
    let before = ptr::from_ref(&*boxed).addr();
    let raw = Box::into_raw(boxed);
    let same = raw.addr() == before;
    // SAFETY: `raw` is what `into_raw` gave, taken back once.
    let back = unsafe { Box::from_raw(raw) };
    (same && ptr::from_ref(&*back).addr() == before, back)
}

pub fn main() {
    let boxed = Box::new(7_u32);
    let before = ptr::from_ref(&*boxed).addr();
    let raw = Box::into_raw(boxed);
    // SAFETY: `raw` points at the box's value, which nothing else holds.
    unsafe { *raw = (*raw).wrapping_add(1) };
    // SAFETY: `raw` is what `into_raw` gave, taken back once.
    let back = unsafe { Box::from_raw(raw) };
    println!("number {} {back}", raw.addr() == before);
    let point = Box::new(Point { x: 2, y: 3 });
    let at = ptr::from_ref(&*point).addr();
    let raw = Box::into_raw(point);
    // SAFETY: `raw` points at the box's value, which nothing else holds.
    unsafe { (*raw).x = 5 };
    // SAFETY: `raw` is what `into_raw` gave, taken back once.
    let back = unsafe { Box::from_raw(raw) };
    println!(
        "point {} {} {back:?}",
        raw.addr() == at,
        ptr::from_ref(&*back).addr() == at
    );
    drop(back);
    let shape: Box<dyn Shape> = Box::new(Point { x: 4, y: 4 });
    let raw = Box::into_raw(shape);
    // SAFETY: `raw` is what `into_raw` gave, taken back once.
    let back = unsafe { Box::from_raw(raw) };
    println!("shape {}", back.area());
    let slice: Box<[u32]> = vec![1, 2, 3].into_boxed_slice();
    let first = slice.as_ptr().addr();
    let raw = Box::into_raw(slice);
    // SAFETY: `raw` is what `into_raw` gave, taken back once.
    let back = unsafe { Box::from_raw(raw) };
    println!("slice {} {back:?}", back.as_ptr().addr() == first);
    let text: Box<str> = Box::from("text");
    let raw = Box::into_raw(text);
    // SAFETY: `raw` is what `into_raw` gave, taken back once.
    let back = unsafe { Box::from_raw(raw) };
    println!("text {back}");
    let unit = Box::new(());
    let raw = Box::into_raw(unit);
    // SAFETY: `raw` is what `into_raw` gave, taken back once.
    let back = unsafe { Box::from_raw(raw) };
    println!(
        "unit {back:?} {}",
        raw.addr() == ptr::from_ref(&*back).addr()
    );
    let add = 3_i32;
    let call: Box<dyn Fn(i32) -> i32> = Box::new(move |value: i32| value.wrapping_add(add));
    let raw = Box::into_raw(call);
    // SAFETY: `raw` is what `into_raw` gave, taken back once.
    let back = unsafe { Box::from_raw(raw) };
    println!("closure {}", back(4));
    let shape: Box<dyn Shape> = Box::new(Point { x: 3, y: 5 });
    let at = ptr::from_ref(&*shape).addr();
    let outlined = Outlined::boxed(shape);
    println!(
        "outlined {} {}",
        outlined.area(),
        ptr::from_ref(&*outlined).addr() == at
    );
    drop(outlined);
    let shape: Box<dyn Shape> = Box::new(Point { x: 6, y: 1 });
    // SAFETY: a `Framed` is the `Outlined` it holds, which is its trait object.
    let framed = unsafe { Box::from_raw(Box::into_raw(shape) as *mut Framed) };
    println!("framed {:?} {}", &framed.0.0, framed.0.area());
    drop(framed);
    let shape: Box<dyn Shape> = Box::new(Point { x: 2, y: 7 });
    let at = ptr::from_ref(&*shape).addr();
    // SAFETY: every field of a `Tagged` before its object takes no bytes, so it is its object.
    let tagged = unsafe { &*(ptr::from_ref(&*shape) as *const Tagged<u8>) };
    println!(
        "tagged {:?} {:?} {:?} {} {} {}",
        tagged.nothing,
        tagged.unit,
        tagged.none,
        tagged.marker == PhantomData,
        tagged.shown.area(),
        ptr::from_ref(tagged).addr() == at
    );
    // SAFETY: as above, for the box of the object.
    let tagged = unsafe { Box::from_raw(Box::into_raw(shape) as *mut Tagged<u8>) };
    println!(
        "boxed tagged {:?} {} {}",
        &tagged.shown,
        tagged.shown.area(),
        ptr::from_ref(&*tagged).addr() == at
    );
    drop(tagged);
    let shape: Box<dyn Shape> = Box::new(Point { x: 8, y: 2 });
    let at = ptr::from_ref(&*shape).addr();
    // SAFETY: an `Announced` is its trait object, with the same vtable.
    let announced = unsafe { Box::from_raw(Box::into_raw(shape) as *mut Announced) };
    println!(
        "announced {} {}",
        announced.0.area(),
        ptr::from_ref(&*announced).addr() == at
    );
    drop(announced);
    let shape: Box<dyn Shape> = Box::new(Point { x: 9, y: 3 });
    // SAFETY: a `Heralded` is the `Announced` it holds, which is its trait object.
    let heralded = unsafe { Box::from_raw(Box::into_raw(shape) as *mut Heralded) };
    println!("heralded {:?}", &heralded.0.0);
    drop(heralded);
    let bytes = vec![104_u8, 105, 33];
    let letters = Letters::new(&bytes);
    println!(
        "letters {:?} {} {} {}",
        &letters.0,
        letters.0.len(),
        ptr::from_ref(letters).addr() == bytes.as_ptr().addr(),
        ptr::from_ref(&letters.0).addr() == bytes.as_ptr().addr()
    );
    let tail = Letters::new(bytes.get(1..).unwrap_or_default());
    println!(
        "tail letters {:?} {}",
        &tail.0,
        ptr::from_ref(tail)
            .addr()
            .wrapping_sub(ptr::from_ref(letters).addr())
    );
    let mut held = vec![5_u8, 6, 7];
    let first = held.as_ptr().addr();
    let raw = ptr::from_mut(held.as_mut_slice()) as *mut Letters;
    // SAFETY: `raw` points at `held`'s bytes, which nothing else borrows while it is written.
    let written = unsafe { &mut *raw };
    if let Some(byte) = written.0.get_mut(1) {
        *byte = 60;
    }
    written.0.reverse();
    println!(
        "written {} {}",
        written.0.len(),
        ptr::from_mut(written).addr() == first
    );
    println!("held {held:?}");
    let boxed: Box<[u8]> = vec![1, 2, 3].into_boxed_slice();
    let first = boxed.as_ptr().addr();
    // SAFETY: a `Letters` is its bytes, and the box's allocation is theirs.
    let mut letters = unsafe { Box::from_raw(Box::into_raw(boxed) as *mut Letters) };
    if let Some(byte) = letters.0.first_mut() {
        *byte = 9;
    }
    println!(
        "boxed letters {:?} {} {}",
        &letters.0,
        letters.0.len(),
        ptr::from_ref(&*letters).addr() == first
    );
    drop(letters);
    let boxed: Box<[u8]> = vec![4, 5].into_boxed_slice();
    let first = boxed.as_ptr().addr();
    // SAFETY: a `Counted` is the `Letters` it holds, which is its bytes.
    let mut counted = unsafe { Box::from_raw(Box::into_raw(boxed) as *mut Counted) };
    counted.0.0.fill(7);
    println!(
        "counted {} {}",
        counted.0.0.len(),
        ptr::from_ref(&*counted).addr() == first
    );
    drop(counted);
    let text = "ada";
    let name = Name::new(text);
    println!(
        "name {} {} {}",
        &name.0,
        name.0.len(),
        ptr::from_ref(name).addr() == text.as_ptr().addr()
    );
    let boxed: Box<str> = Box::from("grace");
    let first = boxed.as_ptr().addr();
    // SAFETY: a `Name` is its text, and the box's allocation is its.
    let mut owned = unsafe { Box::from_raw(Box::into_raw(boxed) as *mut Name) };
    owned.0.make_ascii_uppercase();
    println!(
        "owned name {} {}",
        &owned.0,
        ptr::from_ref(&*owned).addr() == first
    );
    let (same, back) = round(Point { x: 1, y: 1 });
    println!("generic point {same} {back:?}");
    let (same, back) = round(3_u8);
    println!("generic number {same} {back}");
    let (same, back) = round(String::from("owned"));
    println!("generic string {same} {back}");
}
