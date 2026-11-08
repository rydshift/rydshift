//! Covers: fixtures::hyper_complex, fixtures::giga_complex, fixtures::ultra_complex,
//! fixtures::advanced_features.
//! What a program builds its types of: the largest literal of each wide integer; constants,
//! statics and a static mutex whose guard a function drops before the next lock; type aliases, an
//! inline module, an `unsafe fn` and a `const fn`; `Deref`, `Index` and `IndexMut` impls on
//! generic and const-generic types; a phantom type; a generic enum mapped recursively through
//! `&mut FnMut`; associated types with a bound on them, a trait's generic default method reached
//! on `()`, a higher-ranked bound; macros that write functions and matches; drops logged into a
//! shared vector; and async functions blocked on with `yield_now`.

use std::cell::RefCell;
use std::collections::{HashSet, VecDeque};
use std::fmt::{Debug, Display};
use std::marker::PhantomData;
use std::ops::{Add, Deref, Index, IndexMut};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

const ANSWER: i32 = 42;
const PLANCK: f64 = 6.62607015e-34;
const EMOJI: char = '🦀';
static GREETING: &str = "Hello, World!";
static LOCK: Mutex<i32> = Mutex::new(0);
type Point2D = (f64, f64);

#[derive(Clone, Debug, PartialEq)]
struct Matrix<T, const ROWS: usize, const COLUMNS: usize>([[T; COLUMNS]; ROWS]);

impl<T: Default + Copy, const ROWS: usize, const COLUMNS: usize> Matrix<T, ROWS, COLUMNS> {
    fn zeros() -> Self {
        Self([[T::default(); COLUMNS]; ROWS])
    }

    fn at(&self, row: usize, column: usize) -> Option<&T> {
        self.0.get(row).and_then(|cells| cells.get(column))
    }
}

impl<T, const ROWS: usize, const COLUMNS: usize> Index<(usize, usize)>
    for Matrix<T, ROWS, COLUMNS>
{
    type Output = T;

    fn index(&self, (row, column): (usize, usize)) -> &T {
        &self.0[row][column]
    }
}

impl<T, const ROWS: usize, const COLUMNS: usize> IndexMut<(usize, usize)>
    for Matrix<T, ROWS, COLUMNS>
{
    fn index_mut(&mut self, (row, column): (usize, usize)) -> &mut T {
        &mut self.0[row][column]
    }
}

struct SmartBox<T> {
    value: T,
}

impl<T> Deref for SmartBox<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

struct Id<T> {
    raw: u128,
    marker: PhantomData<T>,
}

impl<T> Id<T> {
    fn new(raw: u128) -> Self {
        Self {
            raw,
            marker: PhantomData,
        }
    }
}

#[derive(Clone, Debug)]
enum Expr<T> {
    Number(T),
    Add(Box<Expr<T>>, Box<Expr<T>>),
    Neg(Box<Expr<T>>),
    Var(String),
}

impl<T> Expr<T> {
    fn map<U, F: FnMut(T) -> U>(self, mut function: F) -> Expr<U> {
        self.map_with(&mut function)
    }

    fn map_with<U, F: FnMut(T) -> U>(self, function: &mut F) -> Expr<U> {
        match self {
            Expr::Number(number) => Expr::Number(function(number)),
            Expr::Add(left, right) => Expr::Add(
                Box::new(left.map_with(function)),
                Box::new(right.map_with(function)),
            ),
            Expr::Neg(inner) => Expr::Neg(Box::new(inner.map_with(function))),
            Expr::Var(name) => Expr::Var(name),
        }
    }
}

trait Container {
    type Item;

    fn size(&self) -> usize;

    fn item(&self, index: usize) -> Option<&Self::Item>;
}

impl<T> Container for Vec<T> {
    type Item = T;

    fn size(&self) -> usize {
        self.len()
    }

    fn item(&self, index: usize) -> Option<&T> {
        self.get(index)
    }
}

fn describe_container<C: Container>(container: &C) -> String
where
    C::Item: Debug,
{
    format!("size {} first {:?}", container.size(), container.item(0))
}

trait ToOutput {
    type Output;

    fn to_output(&self) -> Self::Output;
}

impl ToOutput for i32 {
    type Output = String;

    fn to_output(&self) -> String {
        format!("i32: {self}")
    }
}

impl<T: Display> ToOutput for Vec<T> {
    type Output = String;

    fn to_output(&self) -> String {
        self.iter()
            .enumerate()
            .map(|(index, value)| format!("#{index} = {value}"))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

trait Mathy<T: Add<Output = T> + Copy + Debug> {
    fn add_three(first: T, second: T, third: T) -> T {
        first + second + third
    }
}

impl<T: Add<Output = T> + Copy + Debug> Mathy<T> for () {}

fn accumulate<T>(values: &[T]) -> usize
where
    for<'a> &'a T: Into<&'a T>,
{
    values.len()
}

const fn triangle(number: usize) -> usize {
    number * (number + 1) / 2
}

mod math_utils {
    pub fn add(left: i32, right: i32) -> i32 {
        left + right
    }

    pub fn is_even(number: i32) -> bool {
        number % 2 == 0
    }
}

/// # Safety
///
/// Performs no unsafe operation; the marker is what is called.
unsafe fn unsafe_answer() -> i32 {
    ANSWER
}

fn longest<'a>(first: &'a str, second: &'a str) -> &'a str {
    if first.len() >= second.len() {
        first
    } else {
        second
    }
}

macro_rules! sized {
    ($value:expr) => {
        match $value {
            Some(number) if number > 10 => format!("big: {number}"),
            Some(number @ 1..=10) => format!("small: {number}"),
            Some(_) => "other".to_owned(),
            None => "none".to_owned(),
        }
    };
}

macro_rules! even_lengths {
    ($name:ident, $kind:ty) => {
        fn $name(values: Vec<$kind>) -> impl Iterator<Item = $kind> {
            values
                .into_iter()
                .filter(|value| value.to_string().len() % 2 == 0)
        }
    };
}

even_lengths!(even_strings, String);
even_lengths!(even_numbers, i32);

struct Tracker<'a> {
    label: &'a str,
    log: Rc<RefCell<Vec<String>>>,
}

impl Drop for Tracker<'_> {
    fn drop(&mut self) {
        self.log
            .borrow_mut()
            .push(format!("dropping {}", self.label));
    }
}

fn critical() {
    let _guard = LOCK.lock().unwrap();
}

async fn async_add(left: i32, right: i32) -> i32 {
    left + right
}

async fn async_chain(values: Vec<i32>) -> i32 {
    let sum = async_add(values.iter().sum(), 10).await;
    async_add(sum, i32::try_from(values.len()).unwrap_or(0)).await
}

fn block_on<F: std::future::Future>(future: F) -> F::Output {
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    let mut pinned = std::pin::pin!(future);
    loop {
        match pinned.as_mut().poll(&mut context) {
            std::task::Poll::Ready(output) => return output,
            std::task::Poll::Pending => std::thread::yield_now(),
        }
    }
}

fn generics() {
    let big: (i64, u64, i128, u128) = (
        9007199254740993,
        18446744073709551615,
        170141183460469231731687303715884105727,
        340282366920938463463374607431768211455,
    );
    println!(
        "{ANSWER} {PLANCK} {EMOJI} {GREETING} {big:?} {} {}",
        1000000000000_i64 + 2000000000000,
        12345678901234567890_u128
    );
    let mut matrix: Matrix<i32, 2, 3> = Matrix([[1, 2, 3], [4, 5, 6]]);
    matrix[(1, 2)] += 10;
    let zeros = Matrix::<i32, 2, 2>::zeros();
    println!(
        "{} {} {:?} {:?} {}",
        matrix.0.iter().flatten().sum::<i32>(),
        matrix[(0, 1)],
        zeros.at(0, 0),
        zeros.at(3, 3),
        Id::<String>::new(99).raw
    );
    let boxed = SmartBox {
        value: String::from("Rust"),
    };
    let point: Point2D = (3.0, 4.0);
    println!(
        "{} {} {}",
        boxed.len(),
        (point.0 * point.0 + point.1 * point.1).sqrt(),
        *Rc::new(3) + *Arc::new(4)
    );
    let expression: Expr<i32> = Expr::Add(
        Box::new(Expr::Number(1)),
        Box::new(Expr::Neg(Box::new(Expr::Number(3)))),
    );
    println!(
        "{:?} {:?}",
        expression.clone().map(|number| f64::from(number) * 1.5),
        Expr::<u8>::Var("x".to_owned())
    );
    println!(
        "{} | {} | {}",
        vec![10, 20, 30].to_output(),
        7.to_output(),
        describe_container(&vec!["a", "b"])
    );
    println!(
        "{} {} {} {}",
        <() as Mathy<i32>>::add_three(1, 2, 3),
        accumulate(&[1, 2, 3]),
        triangle(5),
        longest("alpha", "alphabet")
    );
    // SAFETY: `unsafe_answer` performs no unsafe operation.
    println!(
        "{} {} {}",
        math_utils::add(10, 20),
        math_utils::is_even(7),
        unsafe { unsafe_answer() }
    );
    println!(
        "{} {} {}",
        sized!(Some(5)),
        sized!(Some(20)),
        sized!(None::<i32>)
    );
    println!(
        "{:?} {:?}",
        even_strings(vec!["hi".to_owned(), "hello".to_owned()]).collect::<Vec<_>>(),
        even_numbers(vec![1, 22, 333, 4444]).collect::<Vec<_>>()
    );
    let mut queue = VecDeque::from([1, 2, 3]);
    queue.push_front(0);
    queue.push_back(4);
    let set: HashSet<&str> = ["a", "b", "a"].into_iter().collect();
    println!("{queue:?} {}", set.len());
    let log = Rc::new(RefCell::new(Vec::new()));
    {
        let _first = Tracker {
            label: "inner-1",
            log: Rc::clone(&log),
        };
        let _second = Tracker {
            label: "inner-2",
            log: Rc::clone(&log),
        };
    }
    drop(Tracker {
        label: "outer",
        log: Rc::clone(&log),
    });
    critical();
    *LOCK.lock().unwrap() += 1;
    println!(
        "{:?} {} {} {}",
        log.borrow(),
        LOCK.lock().unwrap(),
        block_on(async_add(2, 3)),
        block_on(async_chain(vec![1, 2, 3, 4]))
    );
}

pub fn main() {
    generics();
}

pub fn panic_case_refcell_double_borrow() {
    let data = RefCell::new(5);
    let mut first = data.borrow_mut();
    let mut second = data.borrow_mut();
    *first += 1;
    *second += 1;
}

pub fn panic_case_unreachable_sanity() {
    unreachable!("matrix sum cannot be negative");
}
