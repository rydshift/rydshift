//! Covers: fixtures_generic_addresses::erased_receivers, fixtures_generic_addresses::recorded_values, fixtures_generic_addresses::stream_offsets.
//! What generic code hands a visitor and reads back, each where the value lies: `self` of an impl
//! and the field of a generic wrapper made into `&dyn Debug` and handed through a `&mut dyn Visit`,
//! `self as *const Self` erased in a provided method and read back by a downcast, and the offset
//! of a piece a stream takes with `split_at` through `&mut self`.

use std::any::TypeId;
use std::fmt::{self, Debug};
use std::ptr;

trait Visit {
    fn record_debug(&mut self, value: &dyn Debug);
}

impl<F: FnMut(&dyn Debug)> Visit for F {
    fn record_debug(&mut self, value: &dyn Debug) {
        (self)(value);
    }
}

trait Value {
    fn record(&self, visitor: &mut dyn Visit);
}

impl Value for u64 {
    fn record(&self, visitor: &mut dyn Visit) {
        visitor.record_debug(self);
    }
}

impl Value for fmt::Arguments<'_> {
    fn record(&self, visitor: &mut dyn Visit) {
        visitor.record_debug(self);
    }
}

struct Shown<T: Debug>(T);

impl<T: Debug> Value for Shown<T> {
    fn record(&self, visitor: &mut dyn Visit) {
        visitor.record_debug(&self.0);
    }
}

#[derive(Debug)]
struct Pair {
    left: u32,
    right: u16,
}

fn recorded() {
    let count = 3u64;
    let pair = Shown(Pair { left: 1, right: 2 });
    let text = format_args!("text");
    let mut seen = Vec::new();
    let mut visitor = |value: &dyn Debug| {
        seen.push((
            format!("{value:?}"),
            ptr::from_ref(value).cast::<()>().addr(),
        ));
    };
    count.record(&mut visitor);
    pair.record(&mut visitor);
    text.record(&mut visitor);
    let places = [
        ptr::from_ref(&count).addr(),
        ptr::from_ref(&pair.0).addr(),
        ptr::from_ref(&text).addr(),
    ];
    let lies: Vec<(&str, bool)> = seen
        .iter()
        .zip(places)
        .map(|((shown, lying), place)| (shown.as_str(), *lying == place))
        .collect();
    println!(
        "recorded {lies:?} {}",
        pair.0.left + u32::from(pair.0.right)
    );
}

trait Subscriber: 'static {
    /// # Safety
    ///
    /// What it gives points at a value of the type `id` names.
    unsafe fn downcast_raw(&self, id: TypeId) -> Option<*const ()> {
        if id == TypeId::of::<Self>() {
            Some(self as *const Self as *const ())
        } else {
            None
        }
    }
}

impl dyn Subscriber {
    fn downcast_ref<T: Subscriber>(&self) -> Option<&T> {
        // SAFETY: `downcast_raw` gives a pointer only where `T` is the type of what it points at.
        unsafe {
            let raw = self.downcast_raw(TypeId::of::<T>())?;
            if raw.is_null() {
                None
            } else {
                Some(&*(raw as *const T))
            }
        }
    }
}

impl Subscriber for u32 {}
impl Subscriber for Pair {}

fn downcast() {
    let number = 5u32;
    let record = Pair { left: 6, right: 7 };
    let objects: [&dyn Subscriber; 2] = [&number, &record];
    for object in objects {
        println!(
            "downcast {:?} {:?}",
            object
                .downcast_ref::<u32>()
                .map(|found| ptr::eq(found, &number)),
            object
                .downcast_ref::<Pair>()
                .map(|found| ptr::eq(found, &record))
        );
    }
}

trait Stream: Sized {
    type Token;

    fn next_slice(&mut self, offset: usize) -> Self;
    fn next_token(&mut self) -> Option<Self::Token>;
    fn last_token(&mut self) -> Option<Self::Token>;
}

impl<'i, T> Stream for &'i [T] {
    type Token = &'i T;

    fn next_slice(&mut self, offset: usize) -> Self {
        let (slice, next) = self.split_at(offset);
        *self = next;
        slice
    }

    fn next_token(&mut self) -> Option<&'i T> {
        let (token, next) = self.split_first()?;
        *self = next;
        Some(token)
    }

    fn last_token(&mut self) -> Option<&'i T> {
        let (token, before) = self.split_last()?;
        *self = before;
        Some(token)
    }
}

fn offset_from<T>(piece: &[T], start: &[T]) -> usize {
    (piece.as_ptr() as usize - start.as_ptr() as usize) / size_of::<T>()
}

fn streamed() {
    let words = [1u16, 2, 3, 4, 5];
    let start: &[u16] = &words;
    let mut input = start;
    let head = input.next_slice(2);
    println!(
        "streamed {head:?} {} {}",
        offset_from(head, start),
        offset_from(input, start)
    );
    let first = input.next_token();
    let last = input.last_token();
    println!(
        "tokens {first:?} {last:?} {} {} {:?} {:?}",
        offset_from(input, start),
        input.len(),
        first.map(|token| ptr::from_ref(token) == ptr::from_ref(&words[2])),
        last.map(|token| ptr::from_ref(token) == ptr::from_ref(&words[4]))
    );
}

pub fn main() {
    recorded();
    downcast();
    streamed();
}
