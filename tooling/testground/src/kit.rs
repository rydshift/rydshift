//! Covers: fixtures::drop_wrappers.
//! What the cases share: a value that says when it is dropped, and a marker between steps.
//! `Loud` is also held as a `Reverse` and owned by a trait object whose trait has a name the
//! runtime could keep drop glue under.

use std::cmp::Reverse;

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Loud(pub &'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

impl Loud {
    pub fn name(&self) -> &'static str {
        self.0
    }

    pub fn checked(&self, present: bool) -> Option<&'static str> {
        println!("check {}", self.0);
        present.then_some(self.0)
    }

    pub fn longer(&self, than: usize) -> bool {
        println!("compare {}", self.0);
        self.0.len() > than
    }
}

/// A `Loud` made where the call that makes it says so, to show when a temporary begins.
pub fn made(name: &'static str) -> Loud {
    println!("make {name}");
    Loud(name)
}

/// A value whose drop may panic, to show what a drop that panics unwinds through.
#[derive(Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Brittle {
    pub name: &'static str,
    pub panics: bool,
}

impl Brittle {
    pub fn quiet(name: &'static str) -> Self {
        Self {
            name,
            panics: false,
        }
    }

    pub fn panicking(name: &'static str) -> Self {
        Self { name, panics: true }
    }
}

impl Default for Brittle {
    fn default() -> Self {
        println!("make default");
        Self::quiet("default value")
    }
}

impl Clone for Brittle {
    fn clone(&self) -> Self {
        println!("clone {}", self.name);
        Self::quiet(self.name)
    }
}

impl Drop for Brittle {
    fn drop(&mut self) {
        println!("drop {}", self.name);
        if self.panics {
            panic!("drop {} panics", self.name);
        }
    }
}

/// A closure that owns a `Loud` named `$name`, so its drop shows when the closure is dropped.
macro_rules! owning {
    ($name:expr, || -> $output:ty $body:block) => {{
        let capture = $crate::kit::Loud($name);
        move || -> $output {
            let _ = &capture;
            $body
        }
    }};
    ($name:expr, || $body:expr) => {{
        let capture = $crate::kit::Loud($name);
        move || {
            let _ = &capture;
            $body
        }
    }};
    ($name:expr, |$($parameter:tt $(: $kind:ty)?),*| -> $output:ty $body:block) => {{
        let capture = $crate::kit::Loud($name);
        move |$($parameter $(: $kind)?),*| -> $output {
            let _ = &capture;
            $body
        }
    }};
    ($name:expr, |$($parameter:tt $(: $kind:ty)?),*| $body:expr) => {{
        let capture = $crate::kit::Loud($name);
        move |$($parameter $(: $kind)?),*| {
            let _ = &capture;
            $body
        }
    }};
}
pub(crate) use owning;

/// The `Cloned` whose clone panics; none while it is 0.
pub static mut PANIC_ON: u32 = 0;

/// Says when it is cloned (the clone is 100 more) and dropped, and panics when cloned as the
/// one `PANIC_ON` names.
#[derive(Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Cloned(pub u32);

pub fn panic_on(value: u32) {
    unsafe {
        PANIC_ON = value;
    }
}

impl Clone for Cloned {
    fn clone(&self) -> Cloned {
        if self.0 == unsafe { PANIC_ON } {
            panic!("clone of {} panics", self.0);
        }
        println!("clone {}", self.0);
        Cloned(self.0 + 100)
    }
}

impl Drop for Cloned {
    fn drop(&mut self) {
        println!("drop cloned {}", self.0);
    }
}

/// A numbered value that says when it is dropped, for what a range or an iterator makes.
#[derive(Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Tick(pub u8);

impl Drop for Tick {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

pub fn ticks(range: std::ops::Range<u8>) -> Vec<Tick> {
    range.map(Tick).collect()
}

/// A `for` loop over `$items` (each a `Tick`) that breaks at `$stop`, so what the iterator
/// still holds drops with it, written out for each concrete iterator.
macro_rules! walk {
    ($label:literal, $items:expr, $stop:expr) => {
        for item in $items {
            if item.0 == $stop {
                println!("{} break at {}", $label, item.0);
                break;
            }
            println!("{} {}", $label, item.0);
        }
        println!("after {}", $label);
    };
}
pub(crate) use walk;

pub fn mark(step: &str) {
    println!("after {step}");
}

#[expect(
    non_camel_case_types,
    reason = "the name the runtime could have kept drop glue under"
)]
pub trait drop_glue {
    fn get(&self) -> &'static str;
}

impl drop_glue for Loud {
    fn get(&self) -> &'static str {
        self.0
    }
}

fn later() -> u8 {
    println!("later");
    3
}

pub fn main() {
    println!("temporary {}", Reverse(Loud("reverse temporary")).0.0);
    {
        let _kept = Reverse(Loud("reverse scoped"));
        mark("reverse scope");
    }
    let pair = (Reverse(Loud("reverse in tuple")), later());
    println!("pair {}", pair.1);
    drop(pair);
    let boxed: Box<dyn drop_glue> = Box::new(Loud("boxed"));
    println!("boxed {}", boxed.get());
    drop(boxed);
}
