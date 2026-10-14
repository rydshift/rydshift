// What the back end does not generate among the standard library's values: an `ExitCode`
// formatted, a `VecDeque` split in two, a sum of options of durations, `?` on a `Poll`, and
// `as_deref` through a `Deref` whose impl has bounds.

use std::collections::VecDeque;
use std::fmt::Display;
use std::ops::Deref;
use std::process::ExitCode;
use std::task::Poll;
use std::time::Duration;

pub fn shown() -> String {
    format!("{:?}", ExitCode::SUCCESS)
    //~^ ERROR rydshift: an `ExitCode` is formatted as the platform holds it, which is not generated
}

pub fn split(mut deque: VecDeque<u8>) -> VecDeque<u8> {
    deque.split_off(1)
    //~^ ERROR rydshift: this collection method is not supported
}

pub fn total(durations: Vec<Option<Duration>>) -> Option<Duration> {
    durations.into_iter().sum()
    //~^ ERROR rydshift: a sum or a product of anything but numbers, durations, and options and results of numbers is not generated
}

pub fn ready(value: Poll<Result<u8, String>>) -> Poll<Result<u8, String>> {
    let inner: Poll<u8> = value?;
    //~^ ERROR rydshift: `?` on this type is not generated
    match inner {
        Poll::Ready(value) => Poll::Ready(Ok(value)),
        Poll::Pending => Poll::Pending,
    }
}

pub struct Shown<T: Display>(pub T);

impl<T: Display> Deref for Shown<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

pub fn dereferenced(value: Option<Shown<u8>>) -> Option<u8> {
    value.as_deref().copied()
    //~^ ERROR rydshift: `as_deref` through a `Deref` impl with bounds is not generated
}
