//! Covers: fixtures::locations.
//! Where a panic reports: in a macro, after a tab and a wide character, at a method call spread
//! over lines, at overflow, indexing and unwrapping; through tracked functions nested, held as
//! values and behind function pointers, tracked closures, async functions, trait impls and the
//! standard library's traits, its conversions among them; an endless `repeat` counted through adapters; and a panic hook's
//! location.

use std::cmp::Ordering;
use std::future::Future;
use std::panic::Location;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

fn one() -> u8 {
    1
}

#[track_caller]
fn tracked_leaf() {
    println!("leaf at {}", Location::caller());
    panic!("tracked leaf");
}

#[track_caller]
fn tracked_middle() {
    tracked_leaf();
}

struct Counter;

pub fn main() {
    let caller = Location::caller();
    println!("{}:{}:{}", caller.file(), caller.line(), caller.column());
}

macro_rules! panic_from_macro {
    () => {
        panic!("panic from macro")
    };
}

pub fn panic_case_tab_and_wide_before_panic() {
    let _wide = "界";
    panic!("tab and wide character");
}

pub fn panic_case_inside_macro() {
    panic_from_macro!();
}

pub fn panic_case_method_call_spread_over_lines() {
    let _found = [1_u8, 2, 3]
        .iter()
        .copied()
        .find(|value| *value > 5)
        .expect("method call spread over lines");
}

pub fn panic_case_assign_add_overflow() {
    let mut value = u8::MAX;
    value += one();
    println!("{value}");
}

pub fn panic_case_index_out_of_bounds() {
    let values = [0_u8];
    println!("{}", values[usize::from(one())]);
}

#[expect(
    clippy::unnecessary_literal_unwrap,
    reason = "where an `unwrap` of `None` reports its panic"
)]
pub fn panic_case_unwrap_none() {
    let _value = None::<u8>.unwrap();
}

#[expect(
    clippy::unnecessary_literal_unwrap,
    reason = "where an `expect` of `None` reports its panic"
)]
pub fn panic_case_expect_none() {
    let _value = None::<u8>.expect("expected a value");
}

pub fn panic_case_sum_overflow() {
    let _sum = [u8::MAX, one()].into_iter().sum::<u8>();
}

pub fn panic_case_nested_track_caller() {
    tracked_middle();
}

pub fn panic_case_track_caller_function_pointer() {
    let called: fn() = tracked_leaf;
    called();
}

pub fn panic_case_track_caller_held_function() {
    let called = tracked_leaf;
    called();
}

trait TrackedValueMethod {
    #[track_caller]
    fn tracked_value(&self);
}

impl TrackedValueMethod for Counter {
    #[track_caller]
    fn tracked_value(&self) {
        tracked_leaf();
    }
}

pub fn panic_case_track_caller_trait_method_value() {
    let called = <Counter as TrackedValueMethod>::tracked_value;
    called(&Counter);
}

#[track_caller]
fn tracked_with_closure() {
    let closure = || panic!("closure in tracked function");
    closure();
}

pub fn panic_case_closure_inside_track_caller() {
    tracked_with_closure();
}

pub fn panic_case_track_caller_closure() {
    let tracked = #[track_caller]
    || panic!("tracked closure");
    tracked();
}

#[track_caller]
async fn tracked_async() {
    panic!("tracked async function");
}

/// Pending on its first poll, ready on the next.
struct YieldOnce(bool);

impl Future for YieldOnce {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            return Poll::Ready(());
        }
        self.0 = true;
        Poll::Pending
    }
}

#[track_caller]
async fn tracked_after_suspending() {
    YieldOnce(false).await;
    panic!("tracked async function after suspending");
}

async fn awaits_tracked() {
    tracked_async().await;
}

#[expect(
    clippy::unnecessary_box_pin,
    reason = "the future is polled boxed, as a program that holds it does"
)]
pub fn panic_case_track_caller_async_function() {
    let mut future = Box::pin(tracked_async());
    let mut context = Context::from_waker(Waker::noop());
    let Poll::Ready(()) = future.as_mut().poll(&mut context) else {
        panic!("tracked async function was pending");
    };
}

#[expect(
    clippy::unnecessary_box_pin,
    reason = "the future is polled boxed, as a program that holds it does"
)]
pub fn panic_case_track_caller_async_awaited() {
    let mut future = Box::pin(awaits_tracked());
    let mut context = Context::from_waker(Waker::noop());
    let _polled = future.as_mut().poll(&mut context);
}

pub fn panic_case_track_caller_async_through_pin() {
    let mut future = Box::pin(tracked_async());
    let mut context = Context::from_waker(Waker::noop());
    let _polled = Pin::new(&mut future).poll(&mut context);
}

#[expect(
    clippy::unnecessary_box_pin,
    reason = "the future is polled boxed, as a program that holds it does"
)]
pub fn panic_case_track_caller_async_resumed() {
    let mut future = Box::pin(tracked_after_suspending());
    let mut context = Context::from_waker(Waker::noop());
    println!(
        "first poll pending: {}",
        future.as_mut().poll(&mut context).is_pending()
    );
    let _second = future.as_mut().poll(&mut context);
}

trait TrackedImplMethod {
    fn call(&self);
}

struct TrackedImpl;

impl TrackedImplMethod for TrackedImpl {
    #[track_caller]
    fn call(&self) {
        panic!("tracked impl method");
    }
}

fn call_through_witness<T: TrackedImplMethod>(value: &T) {
    value.call();
}

pub fn panic_case_track_caller_impl_direct() {
    TrackedImpl.call();
}

pub fn panic_case_track_caller_impl_witness() {
    call_through_witness(&TrackedImpl);
}

pub fn panic_case_track_caller_impl_trait_object() {
    let value: &dyn TrackedImplMethod = &TrackedImpl;
    value.call();
}

struct TrackedStd;

impl Clone for TrackedStd {
    #[track_caller]
    fn clone(&self) -> Self {
        panic!("tracked clone");
    }
}

impl PartialEq for TrackedStd {
    #[track_caller]
    fn eq(&self, _other: &Self) -> bool {
        panic!("tracked eq");
    }
}

impl PartialOrd for TrackedStd {
    #[track_caller]
    fn partial_cmp(&self, _other: &Self) -> Option<Ordering> {
        panic!("tracked partial_cmp");
    }
}

struct TrackedFrom;

impl From<u8> for TrackedFrom {
    #[track_caller]
    fn from(_value: u8) -> Self {
        panic!("tracked from")
    }
}

fn clone_through_bound<T: Clone>(value: &T) -> T {
    value.clone()
}

fn equal_through_bound<T: PartialEq>(left: &T, right: &T) -> bool {
    left == right
}

fn less_through_bound<T: PartialOrd>(left: &T, right: &T) -> bool {
    left < right
}

fn from_through_bound<T: From<u8>>(value: u8) -> T {
    T::from(value)
}

pub fn panic_case_track_caller_std_impl_direct() {
    let _clone = TrackedStd.clone();
}

pub fn panic_case_track_caller_std_impl_through_bound() {
    let _clone = clone_through_bound(&TrackedStd);
}

pub fn panic_case_track_caller_std_operator_through_bound() {
    let _equal = equal_through_bound(&TrackedStd, &TrackedStd);
}

#[expect(
    clippy::eq_op,
    reason = "a value compared with itself reaches the tracked `eq` through `ne`"
)]
pub fn panic_case_track_caller_std_ne() {
    let _unequal = TrackedStd != TrackedStd;
}

pub fn panic_case_track_caller_std_less_through_bound() {
    let _less = less_through_bound(&TrackedStd, &TrackedStd);
}

pub fn panic_case_track_caller_untracked_std_requirement_direct() {
    let _made = TrackedFrom::from(1);
}

pub fn panic_case_track_caller_untracked_std_requirement_bound() {
    let _made = from_through_bound::<TrackedFrom>(1);
}

/// What converts by a tracked `TryFrom` of its own.
struct TrackedTryFrom;

impl TryFrom<u16> for TrackedTryFrom {
    type Error = ();

    #[track_caller]
    fn try_from(_value: u16) -> Result<Self, ()> {
        panic!("tracked try_from")
    }
}

fn into_through_bound<T, U: Into<T>>(value: U) -> T {
    value.into()
}

fn try_into_through_bound<T, U: TryInto<T>>(value: U) -> Result<T, U::Error> {
    value.try_into()
}

pub fn panic_case_track_caller_into_through_from() {
    let _made: TrackedFrom = into_through_bound(1_u8);
}

pub fn panic_case_track_caller_try_into_through_try_from() {
    let _made: Result<TrackedTryFrom, ()> = try_into_through_bound(1_u16);
}

pub fn panic_case_track_caller_try_from_through_into() {
    #[expect(
        clippy::unnecessary_fallible_conversions,
        reason = "the infallible `try_from` calls `into`, whose caller it reports"
    )]
    let _made = <TrackedFrom as TryFrom<u8>>::try_from(1);
}

fn count_through_bound<I: Iterator>(items: I) -> usize {
    items.count()
}

fn last_through_bound<I: Iterator>(items: I) -> Option<I::Item> {
    items.last()
}

pub fn panic_case_repeat_count_through_bound() {
    let _count = count_through_bound(std::iter::repeat(1_u8));
}

pub fn panic_case_repeat_last_through_bound() {
    let _last = last_through_bound(std::iter::repeat(String::from("held")));
}

#[expect(
    clippy::infinite_iter,
    reason = "an endless repeat counted through `Fuse` panics at the repeat"
)]
pub fn panic_case_repeat_count_through_fuse() {
    let _count = std::iter::repeat(1_u8).fuse().count();
}

#[expect(
    clippy::infinite_iter,
    reason = "an endless repeat counted through `Enumerate` panics at the repeat"
)]
pub fn panic_case_repeat_count_through_enumerate() {
    let _count = std::iter::repeat(1_u8).enumerate().count();
}

#[expect(
    clippy::infinite_iter,
    reason = "the last of an endless repeat through `Skip` panics at the repeat"
)]
pub fn panic_case_repeat_last_through_skip() {
    let _last = std::iter::repeat(1_u8).skip(2).last();
}

pub fn panic_case_repeat_count_after_peeking() {
    let mut peekable = std::iter::repeat(1_u8).peekable();
    let _peeked = peekable.peek();
    let _count = peekable.count();
}

pub fn panic_case_repeat_last_second_of_chain() {
    let _last = std::iter::once(1_u8).chain(std::iter::repeat(2)).last();
}

pub fn panic_case_repeat_count_inside_flatten() {
    let _count = [std::iter::repeat(1_u8)].into_iter().flatten().count();
}

pub fn panic_case_repeat_count_copied() {
    let held = 1_u8;
    let _count = std::iter::repeat(&held).copied().count();
}

pub fn panic_case_repeat_last_boxed() {
    let _last = Box::new(std::iter::repeat(1_u8)).last();
}

pub fn panic_case_hook_info_location() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(|info| {
        if let Some(location) = info.location() {
            println!(
                "{}:{}:{}",
                location.file(),
                location.line(),
                location.column()
            );
        }
    }));
    let _caught = std::panic::catch_unwind(|| panic!("caught by the hook"));
    std::panic::set_hook(previous);
}
