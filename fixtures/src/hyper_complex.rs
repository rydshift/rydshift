//! Hyper-Complex Rust file to stress a Rust→TypeScript translator
//! - primitives, bigints, options, results, tuples
//! - structs (unit/tuple/named), enums (simple/complex), pattern matching with guards
//! - generics with where bounds, associated types, const generics
//! - iterators, closures, destructuring, lifetimes, references, smart pointers
//! - macros: println!, eprintln!, format!, vec!, panic!, assert!, dbg!, unreachable!
//! - methods with self, &self, &mut self; trait impls; newtypes; type aliases

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::fmt::{self, Debug, Display};
use std::marker::PhantomData;
use std::ops::{Add, Deref, Index, IndexMut};
use std::rc::Rc;
use std::sync::Arc;

// ---------- Primitive playground ----------

const ANSWER: i32 = 42;
const PLANCK: f64 = 6.62607015e-34;
const FLAG: bool = true;
const EMOJI: char = '🦀';

// ---------- Type aliases & newtypes ----------

type UserId = u128;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct Cents(pub u64);

impl Add for Cents {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Cents(self.0 + rhs.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Tagged<T>(pub T, pub &'static str);

// ---------- Traits & associated types ----------

pub trait Summarize {
    fn summary(&self) -> String;
}

pub trait Container {
    type Item;
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool;
    fn get(&self, i: usize) -> Option<&Self::Item>;
}

// A trait with generic method and where-clause bounds
pub trait Mathy<T>
where
    T: Add<Output = T> + Copy + Debug,
{
    fn add_three(a: T, b: T, c: T) -> T {
        dbg!(a + b + c)
    }
}

// ---------- Const generics ----------

#[derive(Clone, Debug, PartialEq)]
pub struct Matrix<T, const R: usize, const C: usize>(pub [[T; C]; R]);

impl<T: Default + Copy, const R: usize, const C: usize> Matrix<T, R, C> {
    pub fn zeros() -> Self {
        Self([[T::default(); C]; R])
    }
    pub fn at(&self, r: usize, c: usize) -> Option<&T> {
        self.0.get(r).and_then(|row| row.get(c))
    }
}

impl<T, const R: usize, const C: usize> Index<(usize, usize)> for Matrix<T, R, C> {
    type Output = T;
    fn index(&self, idx: (usize, usize)) -> &Self::Output {
        &self.0[idx.0][idx.1]
    }
}

impl<T, const R: usize, const C: usize> IndexMut<(usize, usize)> for Matrix<T, R, C> {
    fn index_mut(&mut self, idx: (usize, usize)) -> &mut Self::Output {
        &mut self.0[idx.0][idx.1]
    }
}

// ---------- Structs ----------

#[derive(Clone, Debug, PartialEq, Default)]
pub struct User {
    pub id: UserId,
    pub name: String,
    pub age: u32,
    pub balance: Cents,
    pub tags: Vec<String>,
    pub prefs: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Point(pub f64, pub f64); // tuple struct

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Unit; // unit struct

impl Summarize for User {
    fn summary(&self) -> String {
        format!("{} ({})", self.name, self.age)
    }
}

impl Container for Vec<User> {
    type Item = User;
    fn len(&self) -> usize {
        Vec::len(self)
    }
    fn is_empty(&self) -> bool {
        Vec::is_empty(self)
    }
    fn get(&self, i: usize) -> Option<&Self::Item> {
        self.as_slice().get(i)
    }
}

impl<T: Add<Output = T> + Copy + Debug> Mathy<T> for () {}

// ---------- Enums ----------

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Active,
    Inactive,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(u8, u8, u8),
}

#[derive(Clone, Debug, PartialEq)]
pub enum AppError {
    NotFound,
    Invalid(String),
    Io { code: i32, reason: String },
}

impl Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::NotFound => write!(f, "NotFound"),
            AppError::Invalid(s) => write!(f, "Invalid({s})"),
            AppError::Io { code, reason } => write!(f, "Io({code}, {reason})"),
        }
    }
}
impl std::error::Error for AppError {}

// ---------- Lifetimes ----------

#[derive(Debug, PartialEq)]
pub struct RefHolder<'a> {
    pub s: &'a str,
}

pub fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

// ---------- Generic functions with bounds ----------

pub fn accumulate<T>(values: &[T]) -> usize
where
    for<'a> &'a T: Into<&'a T>,
{
    // silly bound to exercise for<'a> syntax
    values.len()
}

pub fn add_generic<T>(a: T, b: T) -> T
where
    T: Add<Output = T> + Copy + Debug,
{
    dbg!(a + b)
}

// ---------- Iterator-heavy utility ----------

pub fn histogram(words: &[String]) -> BTreeMap<String, usize> {
    let mut map = BTreeMap::new();
    for w in words {
        *map.entry(w.clone()).or_insert(0) += 1;
    }
    map
}

pub fn transform_numbers(nums: &[i64]) -> Vec<i128> {
    nums.iter()
        .enumerate()
        .filter(|(i, _)| i % 2 == 0)
        .map(|(_, n)| i128::from(*n) * 2)
        .take(10)
        .collect()
}

// ---------- Smart pointers & newtype patterns ----------

#[derive(Clone, Debug)]
pub struct Boxed<T>(pub Box<T>);
impl<T> Deref for Boxed<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

pub fn shared_users(u: User) -> (Rc<User>, Arc<User>) {
    (Rc::new(u.clone()), Arc::new(u))
}

// ---------- Pattern-matching showcase ----------

pub fn handle_message(msg: Message) -> String {
    match msg {
        Message::Quit => "quit".to_string(),
        Message::Move { x, y } if x == 0 && y == 0 => "origin".into(),
        Message::Move { x, y } => format!("move to ({x}, {y})"),
        Message::Write(s) if s.is_empty() => "empty".into(),
        Message::Write(s) => format!("write: {s}"),
        Message::ChangeColor(r, g, b) if r == 0 && g == 0 && b == 0 => "black".into(),
        Message::ChangeColor(r, g, b) => format!("rgb({r},{g},{b})"),
    }
}

// ---------- Result/Option combinators ----------

pub fn parse_positive(s: &str) -> Result<u32, AppError> {
    let n: u32 = s.parse().map_err(|_| AppError::Invalid(s.to_string()))?;
    if n == 0 {
        return Err(AppError::Invalid("zero".into()));
    }
    Ok(n)
}

pub fn first_even(nums: &[i32]) -> Option<i32> {
    nums.iter().cloned().find(|n| n % 2 == 0)
}

// ---------- Const eval helpers ----------

pub const fn tri(n: usize) -> usize {
    n * (n + 1) / 2
}

// ---------- Phantom & zero-sized ----------

#[derive(Debug, Default)]
pub struct Id<T> {
    raw: u128,
    _marker: PhantomData<T>,
}
impl<T> Id<T> {
    pub fn new(raw: u128) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }
    pub fn raw(&self) -> u128 {
        self.raw
    }
}

// ---------- Collections lab ----------

pub fn collections_lab() -> (VecDeque<i32>, HashSet<String>, HashMap<String, i64>) {
    let mut dq = VecDeque::from([1, 2, 3]);
    dq.push_front(0);
    dq.push_back(4);

    let mut set = HashSet::new();
    for s in ["a", "b", "c", "a"] {
        set.insert(s.to_string());
    }

    let mut map = HashMap::new();
    for (k, v) in [("x", 1i64), ("y", 2), ("z", 3)] {
        map.insert(k.to_string(), v);
    }

    (dq, set, map)
}

// ---------- Indexing + const generics usage ----------

pub fn matrix_demo() -> i32 {
    let mut m: Matrix<i32, 2, 3> = Matrix([[1, 2, 3], [4, 5, 6]]);
    m[(1, 2)] += 10;
    let s: i32 = m.0.iter().flatten().copied().sum();
    s
}

// ---------- Error propagation with custom error ----------

pub fn lookup_user(map: &HashMap<UserId, User>, id: UserId) -> Result<&User, AppError> {
    map.get(&id).ok_or(AppError::NotFound)
}

// ---------- Main demo ----------

pub fn main() {
    // primitives & bigints
    let a: i32 = ANSWER;
    let b: i64 = 9_007_199_254_740_992; // > 2^53 for TS bigint mapping
    let c: u128 = 1_000_000_000_000_000_000_000_000_000_000u128;
    let pi: f64 = std::f64::consts::PI;
    let ok: bool = FLAG;
    let letter: char = EMOJI;

    println!("prims: {a} {b} {c} {pi} {ok} {letter} {PLANCK}");
    eprintln!("stderr: {}", format_args!("Cents: {:?}", Cents(123)));

    // structs & methods
    let u = User {
        id: 7,
        name: "Jakob".to_string(),
        age: 25,
        balance: Cents(2500),
        tags: vec!["dev".into(), "rust".into()],
        prefs: BTreeMap::from([("theme".into(), "dark".into())]),
    };
    assert!(u.age > 18, "must be adult");
    println!("summary = {}", u.summary());
    println!("accumulate([1, 2, 3]) = {:?}", accumulate(&[1, 2, 3]));
    println!("add_generic(2, 3) = {:?}", add_generic(2, 3));
    println!(
        "Mathy::add_three(1, 2, 3) = {:?}",
        <() as Mathy<i32>>::add_three(1, 2, 3)
    );

    // tuple/unit structs
    let p = Point(1.0, 2.5);
    let _unit = Unit;
    let Point(x, y) = p;
    println!("point: {x}, {y}");

    // lifetimes & references
    let s1 = String::from("alpha");
    let s2 = String::from("alphabet");
    let longer = longest(&s1, &s2);
    let holder = RefHolder { s: longer };
    dbg!(&holder);

    // options & results
    let maybe = first_even(&[1, 3, 5, 8, 9]);
    println!("first_even: {}", maybe.unwrap_or(-1));

    match parse_positive("13") {
        Ok(n) => println!("n={n}"),
        Err(e) => eprintln!("err={e}"),
    }

    // iterators, map/filter/zip/enumerate
    let nums: Vec<i64> = (0..=20).collect();
    let tx = transform_numbers(&nums);
    println!("transform: {:?}", tx);

    let words = vec!["ab".to_string(), "cd".to_string(), "ab".to_string()];
    let hist = histogram(&words);
    for (i, (k, v)) in hist.iter().enumerate() {
        println!("#{i} {k} -> {v}");
    }

    // smart pointers
    let (_rcu, _arcu) = shared_users(u.clone());
    let boxed = Boxed(Box::new(u.balance));
    println!("boxed cents = {}", boxed.0.0);

    // collections
    let (dq, set, map) = collections_lab();
    println!(
        "dq={:?} set.len={} has_x={}",
        dq,
        set.len(),
        map.contains_key("x")
    );

    // matrix & const generics
    let sum = matrix_demo();
    println!("matrix sum = {sum}");
    let zero_matrix = Matrix::<i32, 2, 2>::zeros();
    println!("zero_matrix.at(0, 0) = {:?}", zero_matrix.at(0, 0));
    println!("zero_matrix.at(3, 3) = {:?}", zero_matrix.at(3, 3));
    println!("tri(0) = {:?}", tri(0));
    println!("tri(5) = {:?}", tri(5));
    let typed_id = Id::<User>::new(99);
    println!("typed_id.raw() = {:?}", typed_id.raw());

    // pattern matching
    for msg in [
        Message::Quit,
        Message::Move { x: 0, y: 0 },
        Message::Move { x: 3, y: -2 },
        Message::Write(String::new()),
        Message::Write("hey".into()),
        Message::ChangeColor(0, 0, 0),
        Message::ChangeColor(10, 20, 30),
    ] {
        println!("msg -> {}", handle_message(msg));
    }

    // associated types + trait object-like behavior via generics
    fn first<C: Container>(c: &C) -> Option<&C::Item> {
        c.get(0)
    }
    let users = vec![u];
    println!(
        "first user? {}",
        first(&users).map(|u| u.name.clone()).unwrap_or_default()
    );

    // tag newtype + big integers
    let tid = Tagged(12345678901234567890u128, "txn");
    println!("tagged = {} ({})", tid.0, tid.1);

    let mut users_by_id = HashMap::new();
    users_by_id.insert(users[0].id, users[0].clone());
    println!(
        "lookup_user(existing) = {:?}",
        lookup_user(&users_by_id, 7).map(User::summary)
    );
    println!(
        "lookup_user(missing) = {:?}",
        lookup_user(&users_by_id, 8).map(User::summary)
    );
    println!("parse_positive(0) = {:?}", parse_positive("0"));
    println!("parse_positive(bad) = {:?}", parse_positive("bad"));
    println!("first_even(empty) = {:?}", first_even(&[]));

    println!("sum.is_positive() = {:?}", sum > 0);
}

pub fn panic_case_unreachable_sanity() {
    unreachable!("matrix sum cannot be negative");
}
