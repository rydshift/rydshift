//! Trait objects whose trait's methods declare bounds of their own, `Clone` and `Copy`, on a
//! closure generic code takes as a function, handed to that code lent and boxed and given back by
//! it: the methods take the closure, give one and run it, and one whose bound the closure does not
//! meet is left uncalled.

fn offset(base: i32, by: i32) -> impl Fn() -> i32 + Clone + 'static {
    move || base + by
}

fn summing(values: Vec<i32>) -> impl Fn() -> i32 + Clone + 'static {
    move || values.iter().sum()
}

fn seven() -> i32 {
    7
}

fn nine() -> i32 {
    9
}

trait Shown<F: Fn() -> i32> {
    fn show(&self) -> String
    where
        F: Clone;
    fn paired(&self, other: F) -> i32
    where
        F: Clone;
    fn cloned(&self) -> F
    where
        F: Clone;
    fn copied(&self) -> i32
    where
        F: Copy;
    fn label(&self) -> i32;
}

struct Holder<F>(F, i32);

impl<F: Fn() -> i32> Shown<F> for Holder<F> {
    fn show(&self) -> String
    where
        F: Clone,
    {
        let cloned = self.0.clone();
        format!("show {} {}", cloned(), self.1)
    }

    fn paired(&self, other: F) -> i32
    where
        F: Clone,
    {
        let again = other.clone();
        other() + again() + (self.0)()
    }

    fn cloned(&self) -> F
    where
        F: Clone,
    {
        self.0.clone()
    }

    fn copied(&self) -> i32
    where
        F: Copy,
    {
        let copy = self.0;
        copy() * 2
    }

    fn label(&self) -> i32 {
        self.1
    }
}

fn shown<F: Fn() -> i32 + Clone>(object: &dyn Shown<F>, other: F) -> String {
    format!(
        "{} {} {} {}",
        object.show(),
        object.paired(other),
        (object.cloned())(),
        object.label()
    )
}

fn boxed_shown<F: Fn() -> i32 + Clone>(object: Box<dyn Shown<F>>) -> (String, i32) {
    (object.show(), (object.cloned())())
}

fn copied<F: Fn() -> i32 + Copy>(object: &dyn Shown<F>, other: F) -> (i32, i32, String) {
    (object.copied(), object.paired(other), object.show())
}

fn labelled<F: Fn() -> i32>(object: &dyn Shown<F>) -> i32 {
    object.label()
}

fn made<F: Fn() -> i32 + 'static>(function: F, label: i32) -> Box<dyn Shown<F>> {
    Box::new(Holder(function, label))
}

pub fn main() {
    let base = 10;
    let holder = Holder(offset(base, 1), 2);
    println!("{}", shown(&holder, offset(base, 3)));
    println!("{:?}", boxed_shown(Box::new(Holder(offset(base, 4), 5))));
    println!("{}", labelled(&holder));
    let pointer = Holder(seven as fn() -> i32, 6);
    println!("{}", shown(&pointer, nine as fn() -> i32));
    println!("{:?}", copied(&pointer, nine as fn() -> i32));
    println!(
        "{:?}",
        boxed_shown(Box::new(Holder(nine as fn() -> i32, 8)))
    );
    let given = made(offset(base, 5), 9);
    println!(
        "{} {} {}",
        given.show(),
        given.paired(offset(base, 6)),
        (given.cloned())()
    );
    let copy = made(seven as fn() -> i32, 11);
    println!("{} {}", copy.copied(), copy.show());
    let summed = Holder(summing(vec![1, 2, 3]), 12);
    println!("{}", shown(&summed, summing(vec![4])));
    println!("{}", made(summing(vec![5, 6]), 13).show());
}
