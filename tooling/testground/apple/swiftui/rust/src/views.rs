//! The views the cases nest: each a kind of view of the crate's, by what it holds and by what its
//! impl is bounded by.

use std::cell::Cell;
use std::fmt::Display;
use std::sync::atomic::{AtomicI32, Ordering};

use rydshift::apple::host::{MainThread, Platform};
use rydshift::apple::swiftui::{State, Text, VStack, View};

use crate::{button, label};

/// How many values of `Alive` there are.
static ALIVE: AtomicI32 = AtomicI32::new(0);

/// How many values of `Alive` there are.
pub fn alive() -> i32 {
    ALIVE.load(Ordering::SeqCst)
}

/// A value whose making, clone and drop are counted.
struct Alive;

impl Alive {
    fn new() -> Alive {
        ALIVE.fetch_add(1, Ordering::SeqCst);
        Alive
    }
}

impl Clone for Alive {
    fn clone(&self) -> Alive {
        Alive::new()
    }
}

impl Drop for Alive {
    fn drop(&mut self) {
        ALIVE.fetch_sub(1, Ordering::SeqCst);
    }
}

/// A view of text it owns.
#[derive(Clone)]
pub struct Named {
    pub platform: Platform,
    pub name: String,
    pub identifier: &'static str,
}

impl View for Named {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        label(self.platform, &self.name, self.identifier)
    }
}

/// A view of elements it owns.
pub struct Listed {
    pub platform: Platform,
    pub items: Vec<u32>,
    pub identifier: &'static str,
}

impl View for Listed {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        label(self.platform, &format!("{:?}", self.items), self.identifier)
    }
}

/// A view that holds a closure.
pub struct Computed {
    pub platform: Platform,
    pub compute: Box<dyn Fn() -> u32>,
    pub identifier: &'static str,
}

impl View for Computed {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        label(
            self.platform,
            &format!("Computed: {}", (self.compute)()),
            self.identifier,
        )
    }
}

/// A view of a cell, which its body reads.
pub struct Celled {
    pub platform: Platform,
    pub count: Cell<u32>,
    pub identifier: &'static str,
}

impl View for Celled {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        label(
            self.platform,
            &format!("Cell: {}", self.count.get()),
            self.identifier,
        )
    }
}

/// A view whose making, clone and drop are counted.
#[derive(Clone)]
pub struct Dropping {
    platform: Platform,
    alive: Alive,
    identifier: &'static str,
}

impl Dropping {
    pub fn new(platform: Platform, identifier: &'static str) -> Dropping {
        Dropping {
            platform,
            alive: Alive::new(),
            identifier,
        }
    }
}

impl View for Dropping {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (main, &self.alive);
        label(self.platform, "Dropping", self.identifier)
    }
}

/// A view at two of its arguments, each with an impl of its own.
pub struct Specialized<T> {
    pub platform: Platform,
    pub value: T,
    pub identifier: &'static str,
}

impl View for Specialized<u32> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        label(
            self.platform,
            &format!("Number: {}", self.value),
            self.identifier,
        )
    }
}

impl View for Specialized<String> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        label(
            self.platform,
            &format!("Text: {}", self.value),
            self.identifier,
        )
    }
}

/// A trait of the crate's.
pub trait Described {
    fn described(&self) -> String;
}

impl Described for bool {
    fn described(&self) -> String {
        String::from(if *self { "yes" } else { "no" })
    }
}

/// A view of any value of the standard library's trait, a trait of the crate's, or both.
pub struct Shown<T> {
    pub platform: Platform,
    pub value: T,
    pub identifier: &'static str,
}

impl<T: Display> View for Shown<T> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        label(
            self.platform,
            &format!("Shown: {}", self.value),
            self.identifier,
        )
    }
}

pub struct DescribedPair<T, U> {
    pub platform: Platform,
    pub first: T,
    pub second: U,
    pub identifier: &'static str,
}

impl<T: Described, U: Display + Clone> View for DescribedPair<T, U> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        let second = self.second.clone();
        label(
            self.platform,
            &format!("{} {second}", self.first.described()),
            self.identifier,
        )
    }
}

/// A view of any value at all.
pub struct Holding<T> {
    pub platform: Platform,
    pub held: Option<T>,
    pub identifier: &'static str,
}

impl<T> View for Holding<T> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        label(
            self.platform,
            if self.held.is_some() { "Held" } else { "Empty" },
            self.identifier,
        )
    }
}

/// A view of as many numbers as it says.
pub struct Counted<const COUNT: usize> {
    pub platform: Platform,
    pub numbers: [u32; COUNT],
    pub identifier: &'static str,
}

impl<const COUNT: usize> View for Counted<COUNT> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        let sum: u32 = self.numbers.iter().sum();
        label(self.platform, &format!("{COUNT}: {sum}"), self.identifier)
    }
}

/// A `Copy` view whose clone is not its copy.
#[derive(Copy)]
pub struct Marked {
    pub platform: Platform,
    pub text: &'static str,
    pub identifier: &'static str,
}

#[expect(
    clippy::expl_impl_clone_on_copy,
    clippy::non_canonical_clone_impl,
    reason = "a clone that is told apart from a copy"
)]
impl Clone for Marked {
    fn clone(&self) -> Marked {
        Marked {
            platform: self.platform,
            text: "Cloned",
            identifier: self.identifier,
        }
    }
}

impl View for Marked {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        label(self.platform, self.text, self.identifier)
    }
}

/// A view around one it copies.
#[derive(Clone)]
pub struct Copying<V> {
    pub platform: Platform,
    pub inner: V,
}

impl<V: View + Copy> View for Copying<V> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        self.inner.padding_f64(self.platform, 1.0)
    }
}

/// A view around one it clones.
#[derive(Clone)]
pub struct Cloning<V> {
    pub platform: Platform,
    pub inner: V,
}

impl<V: View + Clone> View for Cloning<V> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        self.inner.clone().padding_f64(self.platform, 1.0)
    }
}

/// A view whose body is another of the crate's as it is.
pub struct Given {
    pub platform: Platform,
    pub identifier: &'static str,
}

impl View for Given {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        Dropping::new(self.platform, self.identifier)
    }
}

/// A view whose body is a tuple of views of the crate's.
pub struct Paired {
    pub platform: Platform,
    pub first: &'static str,
    pub second: &'static str,
}

impl View for Paired {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        (
            Named {
                platform: self.platform,
                name: String::from("First"),
                identifier: self.first,
            },
            Dropping::new(self.platform, self.second),
        )
    }
}

/// A view of any value that counts its presses in state SwiftUI keeps.
pub struct Pressed<T> {
    pub platform: Platform,
    pub value: T,
    pub count: State<i32>,
    pub press: &'static str,
    pub identifier: &'static str,
}

impl<T: Display> View for Pressed<T> {
    fn body(&self, main: MainThread) -> impl View {
        let count = self.count.clone();
        let press = button(
            main,
            self.platform,
            "Press",
            self.press,
            Box::new(move || count.set_wrapped_value(count.wrapped_value() + 1)),
        );
        let shown = format!("{}: {}", self.value, self.count.wrapped_value());
        (press, label(self.platform, &shown, self.identifier))
    }
}

/// A struct of the crate's that holds a structure of the platform's of any view.
pub struct Stacked<V: View> {
    pub platform: Platform,
    pub stack: VStack<V>,
}

impl<V: View> View for Stacked<V> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        self.stack.clone().padding_f64(self.platform, 1.0)
    }
}

/// Text of the platform's, for a place that takes a type Rust names.
pub fn text(platform: Platform, shown: &str) -> Text {
    Text::with_verbatim(platform, shown)
}
