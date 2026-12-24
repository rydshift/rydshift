//! A dependency that owns a type whose `NonNull` makes every value stay in an island. A
//! generic method of a trait's impl for such a type, which no export can take, and what holds
//! such a value in a public field, and an impl of a trait for text that gives such a value
//! borrowing the text, are reached from the island of the crate that names them. So is a list
//! only this crate can build, generic over what it holds, as syn's `Punctuated` is, lent with
//! such values in it. Types whose size only a pointer to them knows, ending in bytes as winnow's
//! `BStr` does or in a trait object, are shown, lent, changed through a trait's impl for a
//! reference to them, and given and dropped in their boxes, and in an `Rc` or an `Arc` the island
//! makes or the program makes of a box, a weak reference to one dropped before the island saw it
//! among it. A failure that boxes what stays in
//! the island, generic over how it is shown by a marker alone, as clap's `Error` is, is shown
//! through generic code that calls the style's own function with a reference to it. Text is
//! compared with a list by an impl no export can take, beside the standard library's impls of the
//! same trait for the same type. Values that cross themselves are ordered by an impl only an
//! island runs.

use std::cmp::Ordering;
use std::marker::PhantomData;
use std::ptr::NonNull;
use std::rc::{self, Rc};
use std::sync::{self, Arc};

/// Reads through a raw pointer, which keeps the function around it in the island.
macro_rules! set_aside {
    () => {
        let rank = 0_u8;
        let pointer = &raw const rank;
        // SAFETY: `pointer` points at `rank`, which outlives the read.
        let _ = unsafe { pointer.read() };
    };
}

pub struct IslandValue {
    pointer: NonNull<u8>,
    label: String,
}

impl IslandValue {
    pub fn new(label: &str) -> Self {
        println!("creating {label}");
        Self {
            pointer: NonNull::dangling(),
            label: label.to_owned(),
        }
    }

    pub fn label(&self) -> &str {
        debug_assert!(self.pointer == NonNull::dangling());
        &self.label
    }

    pub fn rename(&mut self, label: &str) {
        println!("renaming {} to {label}", self.label);
        self.label = label.to_owned();
    }
}

/// A value whose fields are public, and whose `NonNull` keeps it in the island: the crates
/// that link it read, build and match its fields in their own code set aside for the island.
pub struct Marked {
    pub pointer: NonNull<u8>,
    pub label: String,
    pub count: u32,
}

impl Drop for IslandValue {
    fn drop(&mut self) {
        println!("dropping {}", self.label);
    }
}

/// Numbers kept behind a raw pointer.
pub struct Bag {
    numbers: *mut Vec<u32>,
}

impl Bag {
    pub fn new() -> Bag {
        Bag {
            numbers: Box::into_raw(Box::default()),
        }
    }

    pub fn total(&self) -> u32 {
        // SAFETY: `numbers` is the box `new` made, which only `drop` frees.
        unsafe { (*self.numbers).iter().sum() }
    }
}

impl Default for Bag {
    fn default() -> Bag {
        Bag::new()
    }
}

/// Generic over what it extends from: the crate that extends a bag instantiates it in its own
/// island.
impl Extend<u32> for Bag {
    fn extend<Numbers: IntoIterator<Item = u32>>(&mut self, numbers: Numbers) {
        // SAFETY: as in `total`, and only this borrow reaches the numbers.
        unsafe { (*self.numbers).extend(numbers) };
    }
}

impl Drop for Bag {
    fn drop(&mut self) {
        // SAFETY: as in `total`, and nothing reaches the box after this.
        let numbers = unsafe { Box::from_raw(self.numbers) };
        println!("dropping a bag of {}", numbers.len());
    }
}

/// Generic code that reaches a bag's `extend` through the trait, wherever it fills one.
pub fn fill<Target: Extend<u32>>(into: &mut Target, upto: u32) {
    into.extend(1..=upto);
}

/// Holds a bag in a public field, so its values stay in the island with the bag's.
pub struct Sack {
    pub label: String,
    pub bag: Bag,
}

/// The letters of a text, read through a raw pointer to it: its values stay in the island, and
/// borrow the text.
pub struct Letters<'text> {
    rest: &'text str,
    start: *const u8,
}

impl Iterator for Letters<'_> {
    type Item = char;

    fn next(&mut self) -> Option<char> {
        debug_assert!(!self.start.is_null());
        let letter = self.rest.chars().next()?;
        self.rest = self.rest.get(letter.len_utf8()..)?;
        Some(letter)
    }
}

/// What has letters.
pub trait Lettered {
    fn letters(&self) -> Letters<'_>;
}

/// Gives what borrows the text it is lent, which no export can: the crate that reaches it calls
/// it from its own island.
impl Lettered for str {
    fn letters(&self) -> Letters<'_> {
        Letters {
            rest: self,
            start: self.as_ptr(),
        }
    }
}

/// Generic code that reaches the impl for text through the trait.
pub fn first_letter<Text: Lettered + ?Sized>(text: &Text) -> Option<char> {
    text.letters().next()
}

/// Values and what follows each, the last perhaps followed by nothing, as syn's `Punctuated`
/// holds them: only this crate can build one, and it is generic over both.
pub struct Listed<Value, Separator> {
    inner: Vec<(Value, Separator)>,
    last: Option<Box<Value>>,
}

impl<Value, Separator> Listed<Value, Separator> {
    pub fn new() -> Self {
        Listed {
            inner: Vec::new(),
            last: None,
        }
    }

    /// Ends the list with `value`, after what ended it before and `separator`.
    pub fn push(&mut self, value: Value, separator: Separator) {
        if let Some(last) = self.last.take() {
            self.inner.push((*last, separator));
        }
        self.last = Some(Box::new(value));
    }

    /// Each value, in order.
    pub fn values(&self) -> impl Iterator<Item = &Value> {
        self.inner
            .iter()
            .map(|(value, _)| value)
            .chain(self.last.as_deref())
    }

    /// Each separator, in order.
    pub fn separators(&self) -> impl Iterator<Item = &Separator> {
        self.inner.iter().map(|(_, separator)| separator)
    }
}

/// A value ordered by an impl only an island runs.
#[derive(Clone, Copy, Debug)]
pub struct Ranked<T> {
    pub rank: T,
}

impl<T: Ord + Copy> Ord for Ranked<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        let rank = self.rank;
        let pointer = &raw const rank;
        // SAFETY: `pointer` points at `rank`, which outlives the read.
        unsafe { pointer.read() }.cmp(&other.rank)
    }
}

impl<T: Ord + Copy> PartialOrd for Ranked<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T: Ord + Copy> PartialEq for Ranked<T> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl<T: Ord + Copy> Eq for Ranked<T> {}

/// Whether the text is as long as the list, read through a raw pointer. Generic over what the list
/// holds, so no export can take it.
impl<Value, Separator> PartialEq<Listed<Value, Separator>> for &str {
    fn eq(&self, listed: &Listed<Value, Separator>) -> bool {
        let length = self.len();
        let pointer = &raw const length;
        // SAFETY: `pointer` points at `length`, which outlives the read.
        unsafe { pointer.read() == listed.values().count() }
    }
}

impl<Value, Separator> Default for Listed<Value, Separator> {
    fn default() -> Self {
        Self::new()
    }
}

/// Bytes that end the value, as winnow's `BStr` is: only a pointer to one knows its length.
#[repr(transparent)]
pub struct Spelled([u8]);

impl Spelled {
    pub fn new(bytes: &[u8]) -> &Spelled {
        set_aside!();
        // SAFETY: `Spelled` is `repr(transparent)` over the slice, so a pointer to one is a
        // pointer to the other with the same length.
        unsafe { &*(std::ptr::from_ref(bytes) as *const Spelled) }
    }

    pub fn boxed(text: &str) -> Box<Spelled> {
        set_aside!();
        let bytes: Box<[u8]> = text.as_bytes().into();
        // SAFETY: as in `new`, for the box of the slice.
        unsafe { Box::from_raw(Box::into_raw(bytes) as *mut Spelled) }
    }

    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.0).into_owned()
    }

    pub fn shout(&mut self) {
        self.0.make_ascii_uppercase();
    }

    /// The bytes from `from` on, a value of its own at the same address.
    pub fn tail(&self, from: usize) -> &Spelled {
        set_aside!();
        Spelled::new(self.0.get(from..).unwrap_or_default())
    }
}

impl Drop for Spelled {
    fn drop(&mut self) {
        println!("dropping {} spelled bytes", self.0.len());
    }
}

/// Bytes in an allocation the island counts the references to, given to the program.
pub fn counted_spelled(text: &str) -> Rc<Spelled> {
    set_aside!();
    Rc::from(Spelled::boxed(text))
}

/// The bytes the allocation `counted` holds, and how many hold it.
pub fn held_spelled(counted: &Rc<Spelled>) -> String {
    set_aside!();
    format!("{} held by {}", counted.text(), Rc::strong_count(counted))
}

/// Whether the bytes `weak` points to are still there.
pub fn alive_spelled(weak: &rc::Weak<Spelled>) -> bool {
    set_aside!();
    weak.upgrade().is_some()
}

/// What is measured through a reference to it, as winnow's `Stream` is for `&BStr`.
pub trait Measured {
    fn measure(&self) -> usize;
}

impl Measured for &Spelled {
    fn measure(&self) -> usize {
        self.0.len()
    }
}

/// A trait object that ends the value: only a pointer to one knows its vtable.
pub struct Described(dyn std::fmt::Display);

impl Described {
    pub fn boxed(number: u32) -> Box<Described> {
        set_aside!();
        let shown: Box<dyn std::fmt::Display> = Box::new(number);
        // SAFETY: a `Described` is its trait object, so a pointer to one is a pointer to the
        // other with the same vtable.
        unsafe { Box::from_raw(Box::into_raw(shown) as *mut Described) }
    }

    pub fn text(&self) -> String {
        format!("described {}", &self.0)
    }
}

/// A trait object in an allocation the island counts the references to, given to the program.
pub fn shared_described(number: u32) -> Arc<Described> {
    set_aside!();
    Arc::from(Described::boxed(number))
}

/// What the allocation `shared` holds shows, and how many hold it.
pub fn sent_described(shared: &Arc<Described>) -> String {
    set_aside!();
    format!("{} held by {}", shared.text(), Arc::strong_count(shared))
}

/// Whether what `weak` points to is still there.
pub fn lingering(weak: &sync::Weak<Described>) -> bool {
    set_aside!();
    weak.upgrade().is_some()
}

/// What a failure holds, kept in the island by its `NonNull`, with the error that caused it as
/// a trait object, which may borrow.
struct FailureInner {
    pointer: NonNull<u8>,
    message: String,
    source: Option<Box<dyn std::error::Error + Send + Sync>>,
}

/// A failure, the program holding what stays in the island in a box, and generic over how it is
/// shown by a marker alone.
pub struct Failure<S: Style = Plain> {
    inner: Box<FailureInner>,
    style: PhantomData<S>,
}

/// How a failure is shown, by a function lent a reference to one of its own style.
pub trait Style: Sized {
    fn show(failure: &Failure<Self>) -> String;
}

/// Shows a failure's message as it is.
pub struct Plain;

impl Style for Plain {
    fn show(failure: &Failure<Self>) -> String {
        debug_assert!(failure.inner.pointer == NonNull::dangling());
        match &failure.inner.source {
            Some(source) => format!("failed: {}: {source}", failure.inner.message),
            None => format!("failed: {}", failure.inner.message),
        }
    }
}

impl<S: Style> Failure<S> {
    pub fn new(message: &str) -> Self {
        Failure {
            inner: Box::new(FailureInner {
                pointer: NonNull::dangling(),
                message: message.to_owned(),
                source: message.parse::<u8>().err().map(|error| error.into()),
            }),
            style: PhantomData,
        }
    }

    /// The failure shown in its style.
    pub fn shown(&self) -> String {
        S::show(self)
    }
}
