//! Covers: fixtures::closure_taking_values, fixtures::callable_bound_steps,
//! fixtures::function_values, fixtures::function_pointer_containers.
//! Functions and callables taken as values: generic functions, trait methods and a constructor
//! handed a function, a closure owning a destructor, a borrow of one and a `&mut` of one or of a
//! box of one; a callable bound handed on as a weaker one; the shared pins `as_ref`, `get_ref`
//! and `into_ref` make; and the standard library's functions and trait methods as values, an
//! `unsafe fn` pointer and boxed function pointers.

use crate::kit::Loud;
use std::cmp;
use std::pin::Pin;

fn applied<F: Fn(u32) -> u32>(function: F, value: u32) -> u32 {
    println!("applying to {value}");
    function(value)
}

fn twice_borrowed<F: Fn(u32) -> u32>(function: &F, value: u32) -> u32 {
    function(function(value))
}

fn repeated<F: FnMut() -> u32>(function: &mut F, times: u32) -> u32 {
    (0..times).map(|_| function()).sum()
}

fn once<F: FnMut() -> u32>(mut function: F) -> u32 {
    function()
}

fn replaced<F: FnMut() -> u32>(function: &mut F, other: F) -> u32 {
    *function = other;
    function()
}

struct Calls<F: Fn() -> u8> {
    function: F,
}

impl<F: Fn() -> u8> Calls<F> {
    fn new(function: F) -> Self {
        Calls { function }
    }

    fn call(&self) -> u8 {
        (self.function)()
    }
}

trait Summing {
    fn values(&self) -> Vec<u32>;

    fn summed<F: Fn(u32) -> u32>(&self, function: F) -> u32 {
        self.values().into_iter().map(function).sum()
    }
}

struct Numbers(Vec<u32>);

impl Summing for Numbers {
    fn values(&self) -> Vec<u32> {
        self.0.clone()
    }
}

struct Doubled(Vec<u32>);

impl Summing for Doubled {
    fn values(&self) -> Vec<u32> {
        self.0.clone()
    }

    fn summed<F: Fn(u32) -> u32>(&self, function: F) -> u32 {
        self.0.iter().map(|value| function(value * 2)).sum()
    }
}

fn plus_one(value: u32) -> u32 {
    value + 1
}

fn through_bound<S: Summing>(summing: &S) -> u32 {
    let taken = S::summed;
    taken(summing, plus_one)
}

fn handed_value<S>(taken: impl Fn(&S, Box<dyn Fn(u32) -> u32>) -> u32, summing: &S) -> u32 {
    let held = Loud("handed");
    taken(
        summing,
        Box::new(move |value| value + u32::from(held.name().len() > 3)),
    )
}

fn taking_values() {
    let taken = applied;
    let held = Loud("owned");
    let owning = applied;
    println!(
        "{} {}",
        taken(plus_one, 4),
        owning(
            move |value| value * 10 + u32::from(held.name().len() > 3),
            2
        )
    );
    let pointer: fn(fn(u32) -> u32, u32) -> u32 = applied;
    let doubled = |value: u32| value * 2;
    let taken_twice = twice_borrowed;
    let text = String::from("borrowed");
    let borrowed = move |value| value + u32::from(text.len() > 3);
    println!(
        "{} {} {}",
        pointer(plus_one, 9),
        taken_twice(&doubled, 3),
        applied(&borrowed, 5)
    );
    let mut count = 0;
    let mut counter = || {
        count += 1;
        count
    };
    let taken_repeated = repeated;
    println!("{} count {count}", taken_repeated(&mut counter, 4));
    let held = Loud("borrowed mutable");
    let mut borrowed_mut = move || u32::from(held.name().len() > 3);
    println!("{}", once(&mut borrowed_mut));
    let mut steps = 0;
    let mut boxed: Box<dyn FnMut() -> u32 + '_> = Box::new(|| {
        steps += 10;
        steps
    });
    println!("{} {}", repeated(&mut boxed, 3), boxed());
    drop(boxed);
    let held = Loud("first box");
    let mut first: Box<dyn FnMut() -> u32> = Box::new(move || u32::from(held.name().len() > 3));
    let other = Loud("second box");
    println!(
        "steps {steps} {}",
        replaced(
            &mut first,
            Box::new(move || u32::from(other.name().len() > 3) + 1)
        )
    );
    println!("after replaced {}", first());
    drop(first);
    let label = String::from("cloned");
    let mut named = move || u32::try_from(label.len()).unwrap_or(u32::MAX);
    let again = named.clone();
    println!("{} {}", replaced(&mut named, again), named());
    let make = Calls::new;
    let numbers = Numbers(vec![1, 2, 3]);
    let summed = Numbers::summed;
    let held = Loud("summed");
    let summed_owning = Numbers::summed;
    println!(
        "{} {} {}",
        make(|| 7).call(),
        summed(&numbers, plus_one),
        summed_owning(&numbers, move |value| value
            + u32::from(held.name().len() > 3))
    );
    println!(
        "{} {}",
        through_bound(&numbers),
        through_bound(&Doubled(vec![1, 2, 3]))
    );
    println!(
        "{} {}",
        handed_value(<Numbers as Summing>::summed, &numbers),
        handed_value(Doubled::summed, &Doubled(vec![4, 5]))
    );
}

fn call_mut<G: FnMut() -> u32>(mut function: G) -> u32 {
    function() + function()
}

fn call_once<H: FnOnce() -> u32>(function: H) -> u32 {
    function()
}

fn shared<F: Fn() -> u32>(function: F) -> u32 {
    call_mut(&function) + call_once(&function) + call_mut(function)
}

fn mutable<F: FnMut() -> u32>(mut function: F) -> u32 {
    call_once(&mut function) + call_once(function)
}

fn bound_steps() {
    let base = 5;
    let mut count = 0;
    println!(
        "{} {} {}",
        shared(|| base + 1),
        call_once(|| base * 3),
        mutable(|| {
            count += 1;
            count
        })
    );
    let value = 9_u32;
    let pinned: Pin<&u32> = Pin::new(&value);
    let again: Pin<&u32> = pinned.as_ref();
    let boxed: Pin<Box<String>> = Box::pin(String::from("boxed"));
    let mut held = 7_u32;
    let mutable_pin: Pin<&mut u32> = Pin::new(&mut held);
    println!(
        "{count} {} {} {}",
        *Pin::get_ref(again),
        boxed.as_ref().len(),
        *mutable_pin.as_ref()
    );
    println!("{}", *mutable_pin.into_ref());
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl From<(i32, i32)> for Point {
    fn from((x, y): (i32, i32)) -> Self {
        Point { x, y }
    }
}

trait ReplaceValue {
    fn replace<T>(slot: &mut T, value: T) {
        *slot = value;
    }
}

struct Replacer;

impl ReplaceValue for Replacer {}

fn replace<T>(slot: &mut T, value: T) {
    *slot = value;
}

fn increment(value: i32) -> i32 {
    value + 1
}

fn apply_replacement(
    function: fn(&mut Vec<i32>, Vec<i32>),
    mut values: Vec<i32>,
    replacement: Vec<i32>,
) -> Vec<i32> {
    function(&mut values, replacement);
    values
}

fn apply<T, U>(values: Vec<T>, function: impl Fn(T) -> U) -> Vec<U> {
    values.into_iter().map(function).collect()
}

fn make<T>(function: fn() -> T) -> T {
    function()
}

fn boxed_one() -> i32 {
    1
}

fn boxed_two() -> i32 {
    2
}

fn std_values() {
    let unsafe_function: unsafe fn(i32) -> i32 = increment;
    // SAFETY: `increment` is a safe function seen through an `unsafe fn` pointer.
    println!("unsafe {}", unsafe { unsafe_function(4) });
    let words = ["alpha", " beta ", "gamma"];
    let owned: Vec<String> = words.iter().copied().map(Into::into).collect();
    let from: Vec<String> = words.iter().copied().map(String::from).collect();
    println!(
        "{owned:?} {from:?} {:?} {:?}",
        words.map(str::trim),
        words.map(str::len)
    );
    let lists = [vec![1_u8, 2], vec![], vec![3]];
    println!(
        "{:?} {:?}",
        lists.iter().map(Vec::len).collect::<Vec<_>>(),
        lists.iter().map(Vec::is_empty).collect::<Vec<_>>()
    );
    println!(
        "{:?} {:?}",
        owned.iter().map(Clone::clone).collect::<Vec<String>>(),
        owned.iter().map(String::as_str).collect::<Vec<_>>()
    );
    let numbers = [-3_i32, 7, -12, 0];
    println!(
        "{:?} {:?} {:?}",
        numbers.map(i32::abs),
        numbers.map(i32::wrapping_neg),
        numbers.iter().map(ToString::to_string).collect::<Vec<_>>()
    );
    println!(
        "{} {:?} {:?}",
        numbers.iter().copied().fold(i32::MIN, i32::max),
        numbers.iter().copied().reduce(cmp::min),
        [1_u8, 200, 255].map(u32::from)
    );
    println!(
        "{:?} {}",
        ["4", "x", "-9"].map(str::parse::<i32>),
        "letters".chars().all(char::is_alphabetic)
    );
    let options = vec![Some(1_u8), None, Some(3)];
    println!(
        "{:?} {:?}",
        options.iter().map(Option::is_some).collect::<Vec<_>>(),
        apply(options, Option::unwrap_or_default)
    );
    let points: Vec<Point> = apply(vec![(1, 2), (3, 4)], Point::from);
    let empty: Vec<u8> = make(Default::default);
    let point: Point = make(Point::default);
    let default: fn() -> String = Default::default;
    println!("{points:?} {empty:?} {point:?} {:?}", default());
    let boxed: Box<fn() -> i32> = Box::new(boxed_one);
    let copied = *boxed;
    let mut replaced: Box<fn() -> i32> = Box::new(boxed_one);
    *replaced = boxed_two;
    println!("{} {}", copied(), replaced());
    let captured = Loud("boxed closure");
    let boxed_closure = Box::new(move || drop(captured));
    let moved_closure = *boxed_closure;
    moved_closure();
    vec![Loud("first"), Loud("second")]
        .into_iter()
        .for_each(drop);
    let kept: Vec<Option<Loud>> = apply(vec![Loud("third")], Some);
    println!("kept {}", kept.len());
    println!(
        "{:?} {:?}",
        apply_replacement(replace::<Vec<i32>>, vec![1, 2], vec![3, 4]),
        apply_replacement(
            <Replacer as ReplaceValue>::replace::<Vec<i32>>,
            vec![5, 6],
            vec![7, 8]
        )
    );
}

fn pointer_doubled(value: i32) -> i32 {
    value * 2
}

fn pointer_tripled(value: i32) -> i32 {
    value * 3 + 1
}

fn pointers_equal<T: PartialEq>(left: T, right: T) -> bool {
    left == right
}

fn first_pointer<T: Copy>(values: &[T]) -> Option<T> {
    values.first().copied()
}

fn returned_pointer<F: Fn(i32) -> i32>(function: F) -> F {
    function
}

fn applied_pointer<F: Fn(i32) -> i32>(function: &F, value: i32) -> i32 {
    function(value)
}

/// A function pointer's identity where generic code holds it: in a vector and an option, compared
/// by generic code, given back by it and compared with the caller's, and cast to an address.
#[expect(
    unpredictable_function_pointer_comparisons,
    reason = "function-pointer identity"
)]
#[expect(
    clippy::useless_vec,
    reason = "the pointers are held in a vector, which generic code holds"
)]
fn pointer_identity() {
    let function: fn(i32) -> i32 = pointer_doubled;
    let other: fn(i32) -> i32 = pointer_tripled;
    let held = vec![function, function, other];
    println!(
        "{} {} {} {}",
        held[0] == held[1],
        held[0] == held[2],
        std::ptr::fn_addr_eq(held[0], held[1]),
        held[1] as usize == function as usize
    );
    println!(
        "{} {} {}",
        held.iter().filter(|each| **each == function).count(),
        held.contains(&other),
        held.iter().position(|each| *each == other).unwrap_or(9)
    );
    let optional = Some(function);
    println!(
        "{} {} {}",
        optional == Some(function),
        optional == Some(other),
        optional.map(|each| each as usize) == Some(function as usize)
    );
    println!(
        "{} {} {}",
        pointers_equal(function, function),
        pointers_equal(function, other),
        pointers_equal(Some(other), Some(other))
    );
    let given = first_pointer(&[function, other]);
    println!(
        "{} {} {}",
        given == Some(function),
        given.is_some_and(|each| std::ptr::fn_addr_eq(each, function)),
        given.map_or(0, |each| each(5))
    );
    let back = returned_pointer(function);
    println!(
        "{} {} {} {}",
        back == function,
        back == other,
        applied_pointer(&back, 4),
        [3, 4].map(back).iter().sum::<i32>()
    );
}

pub fn main() {
    taking_values();
    bound_steps();
    std_values();
    pointer_identity();
}

pub fn panic_case_unwrap_through_value() {
    let options = vec![Some(Loud("held")), None];
    let values: Vec<Loud> = options.into_iter().map(Option::unwrap).collect();
    println!("{}", values.len());
}
