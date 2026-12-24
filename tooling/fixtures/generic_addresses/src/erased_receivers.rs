//! A trait whose provided method erases `self` to `*const ()` where a `TypeId` names its type, cast
//! as `self as *const Self`, as `tracing`'s subscribers write it, and the downcast of a trait
//! object that reads the pointer back as a reference to that type: of a value held by value, of a
//! record, and of a box that forwards to what it holds. Each reference read back is to the place
//! the object was made of.

use std::any::TypeId;
use std::ptr;

trait Subscriber: 'static {
    fn name(&self) -> String;

    /// A pointer to `self` where `id` is its type's.
    ///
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
    fn is<T: Subscriber>(&self) -> bool {
        self.downcast_ref::<T>().is_some()
    }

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

impl Subscriber for u32 {
    fn name(&self) -> String {
        format!("number {self}")
    }
}

/// A record that counts what it sees.
struct Counter {
    hits: u32,
}

impl Subscriber for Counter {
    fn name(&self) -> String {
        format!("counter {}", self.hits)
    }
}

impl<S: Subscriber + ?Sized> Subscriber for Box<S> {
    fn name(&self) -> String {
        format!("boxed {}", self.as_ref().name())
    }

    unsafe fn downcast_raw(&self, id: TypeId) -> Option<*const ()> {
        if id == TypeId::of::<Self>() {
            return Some(self as *const Self as *const ());
        }
        // SAFETY: what the box holds keeps the promise its own `downcast_raw` makes.
        unsafe { self.as_ref().downcast_raw(id) }
    }
}

fn downcast(object: &dyn Subscriber) -> String {
    format!(
        "{} {} {} {:?} {:?}",
        object.name(),
        object.is::<u32>(),
        object.is::<Counter>(),
        object.downcast_ref::<u32>().copied(),
        object.downcast_ref::<Counter>().map(|found| found.hits)
    )
}

fn read_back() {
    let number = 11u32;
    let counter = Counter { hits: 3 };
    let number_object: &dyn Subscriber = &number;
    let counter_object: &dyn Subscriber = &counter;
    println!("{}", downcast(number_object));
    println!("{}", downcast(counter_object));
    println!(
        "same {} {}",
        number_object
            .downcast_ref::<u32>()
            .is_some_and(|found| ptr::eq(found, &number)),
        counter_object
            .downcast_ref::<Counter>()
            .is_some_and(|found| ptr::eq(found, &counter))
    );
}

fn boxed() {
    let boxed: Box<dyn Subscriber> = Box::new(Counter { hits: 5 });
    let outer: &dyn Subscriber = &boxed;
    println!("{} {}", downcast(outer), outer.is::<Box<dyn Subscriber>>());
    println!(
        "boxed same {} {}",
        outer
            .downcast_ref::<Counter>()
            .is_some_and(|found| ptr::addr_eq(found, &*boxed)),
        outer
            .downcast_ref::<Box<dyn Subscriber>>()
            .is_some_and(|found| ptr::eq(found, &boxed))
    );
}

pub fn main() {
    read_back();
    boxed();
}
