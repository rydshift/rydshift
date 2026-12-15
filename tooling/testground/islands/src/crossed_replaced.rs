//! Covers: fixtures_islands::island_replaced.
//! Generic island functions that put another value where the program lent them one to change: an
//! assignment, a `mem::swap`, a `mem::replace`, a `mem::take`, or a value moved out and one put
//! back. The program's place holds what the island left there, and what was there is dropped,
//! given back or put elsewhere as the island's code does, each value dropped once and in Rust's
//! order, where a panic unwinds after the change too. A place an answer of the program's lends is
//! one too, which the program reads as it is left before the next call of its code. A method of
//! the program's replaces what the island lends it in the same way, a value the island keeps, one
//! of the method's own parameter, and one that crosses as bytes.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &raw const value;
        // SAFETY: the pointer is to a local that is alive.
        let _ = unsafe { pointer.read() };
    };
}

/// What the program names its values by.
pub trait Named {
    fn name(&self) -> String;
    fn renamed(&mut self, name: &str);
    fn made(name: &str) -> Self
    where
        Self: Sized;
}

/// A value that says when it is dropped.
#[derive(Debug)]
pub struct Token {
    name: String,
    count: u32,
}

impl Default for Token {
    fn default() -> Self {
        Token::made("default")
    }
}

impl Named for Token {
    fn name(&self) -> String {
        format!("{}*{}", self.name, self.count)
    }

    fn renamed(&mut self, name: &str) {
        name.clone_into(&mut self.name);
        self.count += 1;
    }

    fn made(name: &str) -> Self {
        Token {
            name: name.to_owned(),
            count: 0,
        }
    }
}

impl Drop for Token {
    fn drop(&mut self) {
        println!("dropped {} at {}", self.name, self.count);
    }
}

/// Text that lives for the run, which TypeScript has by value.
impl Named for &'static str {
    fn name(&self) -> String {
        (*self).to_owned()
    }

    fn renamed(&mut self, name: &str) {
        *self = if name.len() > 3 { "long" } else { "short" };
    }

    fn made(_name: &str) -> Self {
        "made"
    }
}

/// A number, which is a scalar everywhere.
impl Named for u64 {
    fn name(&self) -> String {
        format!("#{self}")
    }

    fn renamed(&mut self, name: &str) {
        *self += u64::try_from(name.len()).unwrap_or(u64::MAX);
    }

    fn made(name: &str) -> Self {
        u64::try_from(name.len()).unwrap_or(u64::MAX)
    }
}

/// Puts `value` in the place, dropping what was there.
pub fn assigned<Held: Named>(place: &mut Held, value: Held) -> String {
    set_aside!();
    *place = value;
    place.renamed("assigned");
    place.name()
}

/// Swaps two places.
pub fn swapped<Held: Named>(left: &mut Held, right: &mut Held) {
    set_aside!();
    std::mem::swap(left, right);
    left.renamed("left");
}

/// Puts `value` in the place and gives back what was there.
pub fn replaced<Held: Named>(place: &mut Held, value: Held) -> Held {
    set_aside!();
    let mut previous = std::mem::replace(place, value);
    previous.renamed("previous");
    previous
}

/// Leaves a fresh value in the place and gives back what was there.
pub fn taken<Held: Named + Default>(place: &mut Held) -> Held {
    set_aside!();
    std::mem::take(place)
}

/// Puts three values in the place, each in turn.
pub fn cycled<Held: Named>(place: &mut Held) -> String {
    set_aside!();
    let mut names = Vec::new();
    for name in ["one", "two", "three"] {
        *place = Held::made(name);
        names.push(place.name());
    }
    names.join(",")
}

/// Panics after the change, and before what it took out is put anywhere.
pub fn interrupted<Held: Named>(place: &mut Held, value: Held, stop: bool) {
    set_aside!();
    let previous = std::mem::replace(place, value);
    assert!(!stop, "stopped with {} taken", previous.name());
}

/// A shelf of the program's, which lends the place of each value.
pub trait Shelf {
    type Item: Named;

    fn at(&mut self, index: usize) -> Option<&mut Self::Item>;
    fn front(&mut self) -> &mut Self::Item;
    fn listed(&self) -> String;
}

#[derive(Debug)]
pub struct Tokens(Vec<Token>);

impl Shelf for Tokens {
    type Item = Token;

    fn at(&mut self, index: usize) -> Option<&mut Token> {
        self.0.get_mut(index)
    }

    fn front(&mut self) -> &mut Token {
        &mut self.0[0]
    }

    fn listed(&self) -> String {
        self.0.iter().map(Named::name).collect::<Vec<_>>().join(" ")
    }
}

#[derive(Debug)]
pub struct Numbers(Vec<u64>);

impl Shelf for Numbers {
    type Item = u64;

    fn at(&mut self, index: usize) -> Option<&mut u64> {
        self.0.get_mut(index)
    }

    fn front(&mut self) -> &mut u64 {
        &mut self.0[0]
    }

    fn listed(&self) -> String {
        self.0.iter().map(Named::name).collect::<Vec<_>>().join(" ")
    }
}

/// Changes the values of a shelf where they are, and reads the shelf after each change.
pub fn shelved<Held: Shelf>(shelf: &mut Held) -> String {
    set_aside!();
    let mut seen = vec![shelf.listed()];
    *shelf.front() = Held::Item::made("front");
    seen.push(shelf.listed());
    if let Some(place) = shelf.at(1) {
        let previous = std::mem::replace(place, Held::Item::made("second"));
        place.renamed("again");
        seen.push(previous.name());
    }
    seen.push(shelf.listed());
    seen.push(shelf.at(9).is_none().to_string());
    seen.join(" | ")
}

/// What the island keeps and lends the program to change.
pub struct Engine {
    speed: u32,
    /// A pointer keeps the value in the island.
    start: *const u8,
}

impl Engine {
    pub fn new(speed: u32) -> Engine {
        Engine {
            speed,
            start: std::ptr::null(),
        }
    }

    pub fn speed(&self) -> u32 {
        self.speed + u32::from(!self.start.is_null())
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        println!("engine stopped at {}", self.speed);
    }
}

/// What the program replaces of what the island lends it.
pub trait Mechanic {
    fn engine(&mut self, engine: &mut Engine) -> bool;
    fn any<Part: Default + std::fmt::Debug>(&mut self, part: &mut Part) -> String;
    fn pair<Part>(&mut self, left: &mut Part, right: &mut Part);
    fn names(&mut self, names: &mut Vec<String>);
    fn fails(&mut self, engine: &mut Engine);
}

/// Keeps what it took out.
#[derive(Default)]
pub struct Garage {
    kept: Vec<Engine>,
}

impl Mechanic for Garage {
    fn engine(&mut self, engine: &mut Engine) -> bool {
        let faster = Engine::new(engine.speed() + 10);
        self.kept.push(std::mem::replace(engine, faster));
        self.kept.len() > 1
    }

    fn any<Part: Default + std::fmt::Debug>(&mut self, part: &mut Part) -> String {
        let previous = std::mem::take(part);
        format!("{previous:?} for {part:?}")
    }

    fn pair<Part>(&mut self, left: &mut Part, right: &mut Part) {
        std::mem::swap(left, right);
    }

    fn names(&mut self, names: &mut Vec<String>) {
        *names = names.iter().rev().map(|name| name.to_uppercase()).collect();
        names.push(String::from("new"));
    }

    fn fails(&mut self, engine: &mut Engine) {
        *engine = Engine::new(99);
        panic!("the mechanic dropped a wrench at {}", engine.speed());
    }
}

/// Lends the program an engine, two lists and two numbers to change.
pub fn serviced<Worker: Mechanic>(worker: &mut Worker) -> String {
    set_aside!();
    let mut engine = Engine::new(5);
    let first = worker.engine(&mut engine);
    let second = worker.engine(&mut engine);
    let mut list = vec![1_u8, 2];
    let described = worker.any(&mut list);
    let (mut left, mut right) = (vec!["l"], vec!["r", "s"]);
    worker.pair(&mut left, &mut right);
    let mut names = vec![String::from("ada"), String::from("bo")];
    worker.names(&mut names);
    format!(
        "{first} {second} {} {described} {list:?} {left:?} {right:?} {names:?}",
        engine.speed()
    )
}

/// The speed an engine is left at where the program's method panics.
struct Reported(Engine);

impl Drop for Reported {
    fn drop(&mut self) {
        println!("left at {}", self.0.speed());
    }
}

pub fn broken<Worker: Mechanic>(worker: &mut Worker) {
    set_aside!();
    let mut reported = Reported(Engine::new(1));
    worker.fails(&mut reported.0);
}

pub fn main() {
    let mut place = Token::made("first");
    println!("{}", assigned(&mut place, Token::made("second")));
    println!("{place:?}");
    let mut other = Token::made("other");
    swapped(&mut place, &mut other);
    println!("{place:?} {other:?}");
    let previous = replaced(&mut place, Token::made("third"));
    println!("{previous:?} {place:?}");
    drop(previous);
    let whole = taken(&mut place);
    println!("{whole:?} {place:?}");
    println!("{}", cycled(&mut place));
    println!("{place:?}");
    interrupted(&mut place, Token::made("calm"), false);
    println!("{place:?}");

    let mut text = "start";
    println!("{} {text}", assigned(&mut text, "next"));
    println!("{} {text}", replaced(&mut text, "swap"));
    let mut number = 4_u64;
    println!("{} {number}", assigned(&mut number, 10));
    println!("{} {number}", replaced(&mut number, 20));
    println!("{} {number}", taken(&mut number));
    let mut numbers = (1_u64, 2_u64);
    swapped(&mut numbers.0, &mut numbers.1);
    println!("{numbers:?} {}", cycled(&mut numbers.1));
    println!("{numbers:?}");

    let mut tokens = Tokens(vec![Token::made("a"), Token::made("b")]);
    println!("{}", shelved(&mut tokens));
    println!("{tokens:?}");
    let mut numbers = Numbers(vec![7, 8, 9]);
    println!("{}", shelved(&mut numbers));
    println!("{numbers:?}");

    let mut garage = Garage::default();
    println!("{}", serviced(&mut garage));
    let speeds: Vec<u32> = garage.kept.iter().map(Engine::speed).collect();
    println!("{speeds:?}");
}

pub fn panic_case_after_a_place_is_replaced() {
    let mut place = Token::made("held");
    interrupted(&mut place, Token::made("left"), true);
}

pub fn panic_case_after_the_program_replaced_what_it_was_lent() {
    broken(&mut Garage::default());
}
