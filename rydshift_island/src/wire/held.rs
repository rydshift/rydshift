//! The value of an allocation the program and the island share, as it crosses: read, written,
//! put in place of the copy of a side that held no reference, and let go of without the
//! program's destructors (`shared.rs`).

use super::forget::Forget;
use super::{Decode, Encode, Input, Malformed, TooLong};
use crate::__rydshift_extern_std::{boxed::Box, vec::Vec};

/// The value of a shared allocation, as it crosses.
pub trait Held {
    /// What the value is read as before it is shared.
    type Read;

    fn read(input: &mut Input<'_>) -> Result<Self::Read, Malformed>;

    fn write(&self, output: &mut Vec<u8>) -> Result<(), TooLong>;

    /// Puts `read` in place of the value, which nothing else reaches, letting go of the copy it
    /// replaces without its destructor.
    fn replace(&mut self, read: Self::Read) -> Result<(), Malformed>;

    /// Lets go of a value read and not shared, without its destructor.
    fn discard(read: Self::Read);

    fn arc(read: Self::Read) -> std::sync::Arc<Self>;

    fn rc(read: Self::Read) -> std::rc::Rc<Self>;

    /// Lets go of a strong reference, and of the value without its destructor where it was the
    /// last: true where it was.
    fn let_go_arc(held: std::sync::Arc<Self>) -> bool;

    fn let_go_rc(held: std::rc::Rc<Self>) -> bool;
}

impl<Value: Decode + Encode + Forget> Held for Value {
    type Read = Value;

    fn read(input: &mut Input<'_>) -> Result<Value, Malformed> {
        Value::decode(input)
    }

    fn write(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.encode(output)
    }

    fn replace(&mut self, read: Value) -> Result<(), Malformed> {
        std::mem::replace(self, read).forget();
        Ok(())
    }

    fn discard(read: Value) {
        read.forget();
    }

    fn arc(read: Value) -> std::sync::Arc<Value> {
        std::sync::Arc::new(read)
    }

    fn rc(read: Value) -> std::rc::Rc<Value> {
        std::rc::Rc::new(read)
    }

    fn let_go_arc(held: std::sync::Arc<Value>) -> bool {
        std::sync::Arc::into_inner(held)
            .map(Forget::forget)
            .is_some()
    }

    fn let_go_rc(held: std::rc::Rc<Value>) -> bool {
        std::rc::Rc::into_inner(held).map(Forget::forget).is_some()
    }
}

/// Text, which changes in place only to text of the same length.
impl Held for str {
    type Read = Box<str>;

    fn read(input: &mut Input<'_>) -> Result<Box<str>, Malformed> {
        Box::<str>::decode(input)
    }

    fn write(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.encode(output)
    }

    fn replace(&mut self, read: Box<str>) -> Result<(), Malformed> {
        if self.len() != read.len() {
            return Err(Malformed::Shared);
        }
        // SAFETY: the bytes written are all of a `str` of the same length, so the text stays
        // UTF-8.
        unsafe { self.as_bytes_mut() }.copy_from_slice(read.as_bytes());
        Ok(())
    }

    fn discard(_read: Box<str>) {}

    fn arc(read: Box<str>) -> std::sync::Arc<str> {
        std::sync::Arc::from(read)
    }

    fn rc(read: Box<str>) -> std::rc::Rc<str> {
        std::rc::Rc::from(read)
    }

    fn let_go_arc(held: std::sync::Arc<str>) -> bool {
        std::sync::Arc::strong_count(&held) == 1
    }

    fn let_go_rc(held: std::rc::Rc<str>) -> bool {
        std::rc::Rc::strong_count(&held) == 1
    }
}

/// A slice, which changes in place only to a slice of the same length. Its elements' destructors
/// run no code of the program, which the classification makes sure of, so a copy is let go of as
/// it drops.
impl<Element: Decode + Encode + Forget> Held for [Element] {
    type Read = Box<[Element]>;

    fn read(input: &mut Input<'_>) -> Result<Box<[Element]>, Malformed> {
        Box::<[Element]>::decode(input)
    }

    fn write(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.encode(output)
    }

    fn replace(&mut self, read: Box<[Element]>) -> Result<(), Malformed> {
        if self.len() != read.len() {
            read.forget();
            return Err(Malformed::Shared);
        }
        for (place, element) in self.iter_mut().zip(read) {
            std::mem::replace(place, element).forget();
        }
        Ok(())
    }

    fn discard(read: Box<[Element]>) {
        read.forget();
    }

    fn arc(read: Box<[Element]>) -> std::sync::Arc<[Element]> {
        std::sync::Arc::from(read)
    }

    fn rc(read: Box<[Element]>) -> std::rc::Rc<[Element]> {
        std::rc::Rc::from(read)
    }

    fn let_go_arc(held: std::sync::Arc<[Element]>) -> bool {
        std::sync::Arc::strong_count(&held) == 1
    }

    fn let_go_rc(held: std::rc::Rc<[Element]>) -> bool {
        std::rc::Rc::strong_count(&held) == 1
    }
}
