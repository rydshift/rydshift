//! Generic functions and trait methods of the crate that take closures, each taken as a value and
//! called through it: handed a function, a closure that owns a value with a destructor, which the
//! callee drops, and a borrow of one; a `&mut` of a closure and of a box of one, which the callee
//! calls and writes; a type's constructor generic at the closure it holds; and a trait's method
//! reached on a concrete type and through a bound.

/// A value whose destructor says it ran.
struct Noisy(&'static str);

impl Noisy {
    fn has_long_name(&self) -> bool {
        self.0.len() > 3
    }
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn applied<F: Fn(u32) -> u32>(function: F, value: u32) -> u32 {
    println!("applying to {value}");
    function(value)
}

fn twice<F: Fn(u32) -> u32>(function: &F, value: u32) -> u32 {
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

/// Calls the function it holds.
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

/// Doubles each of its values before it sums them.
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

/// `summed` of `summing`, taken as a value through the bound.
fn through_bound<S: Summing>(summing: &S) -> u32 {
    let taken = S::summed;
    taken(summing, plus_one)
}

/// Calls `taken` with `summing` and a closure that owns a value with a destructor.
fn handed_value<S>(taken: impl Fn(&S, Box<dyn Fn(u32) -> u32>) -> u32, summing: &S) -> u32 {
    let held = Noisy("handed");
    taken(
        summing,
        Box::new(move |value| value + u32::from(held.0.len() > 3)),
    )
}

pub fn main() {
    let taken = applied;
    println!("{}", taken(plus_one, 4));
    let held = Noisy("owned");
    let owning = applied;
    println!(
        "{}",
        owning(move |value| value * 10 + u32::from(held.0.len() > 3), 2)
    );
    println!("after the owning call");
    let pointer: fn(fn(u32) -> u32, u32) -> u32 = applied;
    println!("{}", pointer(plus_one, 9));

    let doubled = |value: u32| value * 2;
    let taken_twice = twice;
    println!("{}", taken_twice(&doubled, 3));

    let borrowed_value = String::from("borrowed");
    let borrowed = move |value| value + u32::from(borrowed_value.len() > 3);
    println!("{}", applied(&borrowed, 5));

    let mut count = 0;
    let mut counter = || {
        count += 1;
        count
    };
    let taken_repeated = repeated;
    println!("{}", taken_repeated(&mut counter, 4));
    println!("count {count}");

    let held = Noisy("borrowed mutable");
    let mut borrowed_mut = move || u32::from(held.has_long_name());
    println!("{}", once(&mut borrowed_mut));

    let mut steps = 0;
    let mut boxed: Box<dyn FnMut() -> u32 + '_> = Box::new(|| {
        steps += 10;
        steps
    });
    println!("{}", repeated(&mut boxed, 3));
    println!("{}", boxed());
    drop(boxed);
    println!("steps {steps}");

    let held = Noisy("first box");
    let mut first: Box<dyn FnMut() -> u32> = Box::new(move || u32::from(held.has_long_name()));
    let other = Noisy("second box");
    println!(
        "{}",
        replaced(
            &mut first,
            Box::new(move || u32::from(other.has_long_name()) + 1)
        )
    );
    println!("after replaced {}", first());
    drop(first);

    let label = String::from("cloned");
    let mut named = move || u32::try_from(label.len()).unwrap_or(u32::MAX);
    let again = named.clone();
    println!("{}", replaced(&mut named, again));
    println!("named {}", named());

    let make = Calls::new;
    let calls = make(|| 7);
    println!("{}", calls.call());

    let numbers = Numbers(vec![1, 2, 3]);
    let summed = Numbers::summed;
    println!("{}", summed(&numbers, plus_one));
    let held = Noisy("summed");
    let summed_owning = Numbers::summed;
    println!(
        "{}",
        summed_owning(&numbers, move |value| value + u32::from(held.0.len() > 3))
    );
    println!("{}", through_bound(&numbers));
    println!("{}", through_bound(&Doubled(vec![1, 2, 3])));
    println!("{}", handed_value(<Numbers as Summing>::summed, &numbers));
    println!("{}", handed_value(Doubled::summed, &Doubled(vec![4, 5])));
    println!("end");
}
