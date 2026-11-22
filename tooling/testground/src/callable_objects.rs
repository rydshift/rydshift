//! Covers: fixtures::callable_supertraits.
//! Trait objects of traits with a supertrait of the function traits, `Fn`, `FnMut` and `FnOnce`,
//! with and without methods of their own and through a supertrait of the crate's, each
//! implemented for every closure: called through a reference and a box, upcast to the function's
//! object, and handed to generic code bound by the function trait.

/// What maps a byte.
trait Op: Fn(u8) -> u8 {}

impl<F: Fn(u8) -> u8> Op for F {}

/// What maps a byte and names itself.
trait Named: Fn(u8) -> u8 {
    fn name(&self) -> &'static str {
        "named"
    }
}

impl<F: Fn(u8) -> u8> Named for F {}

/// What changes as it maps.
trait Counter: FnMut(u8) -> u8 {}

impl<F: FnMut(u8) -> u8> Counter for F {}

/// What maps once, consumed.
trait Once: FnOnce(u8) -> String {}

impl<F: FnOnce(u8) -> String> Once for F {}

/// What maps a byte, as an op does.
trait Layer: Op {}

impl<F: Fn(u8) -> u8> Layer for F {}

fn applied<F: Fn(u8) -> u8 + ?Sized>(function: &F, value: u8) -> u8 {
    function(value)
}

fn counted<F: FnMut(u8) -> u8 + ?Sized>(function: &mut F) -> u8 {
    function(1) + function(2)
}

pub fn main() {
    let offset = 3_u8;
    let op: &dyn Op = &move |value: u8| value + offset;
    println!("{} {}", op(4), applied(op, 5));
    let function: &dyn Fn(u8) -> u8 = op;
    println!("{}", function(6));
    let boxed: Box<dyn Op> = Box::new(|value: u8| value * 2);
    println!("{}", boxed(7));
    let boxed_function: Box<dyn Fn(u8) -> u8> = boxed;
    println!("{}", boxed_function(8));
    let named: &dyn Named = &|value: u8| value ^ 1;
    println!("{} {}", named.name(), named(2));
    let mut total = 0_u8;
    let mut adding = |value: u8| {
        total += value;
        total
    };
    let counter: &mut dyn Counter = &mut adding;
    println!("{}", counter(5));
    println!("{}", counted(counter));
    println!("{total}");
    let label = String::from("once");
    let once: Box<dyn Once> = Box::new(move |value: u8| format!("{label} {value}"));
    println!("{}", once(9));
    let layer: &dyn Layer = &|value: u8| value.wrapping_sub(1);
    println!("{} {}", layer(0), applied(layer, 10));
}
