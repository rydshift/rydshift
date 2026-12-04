//! Structs and enums with destructors across an island's boundary, each dropped once, where
//! its owner drops it: given to the island, which drops it there; lent, read from a copy that
//! runs no destructor; changed through a mutable borrow, the old value dropped where the island
//! replaces it; given back, then dropped by the program; in a vector, an option and a slice; and
//! one with a destructor holding another, which drops itself and then its fields.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

/// Says as it drops, with how many times it was touched.
#[derive(Debug)]
struct Noisy {
    name: String,
    touched: u32,
}

impl Noisy {
    fn new(name: &str) -> Noisy {
        Noisy {
            name: name.to_owned(),
            touched: 0,
        }
    }
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("dropping {} touched {}", self.name, self.touched);
    }
}

/// Drops itself, then the fields it holds in order.
#[derive(Debug)]
struct Pair {
    first: Noisy,
    second: Noisy,
}

impl Drop for Pair {
    fn drop(&mut self) {
        println!(
            "dropping the pair of {} and {}",
            self.first.name, self.second.name
        );
    }
}

#[derive(Debug)]
enum Held {
    Nothing,
    One(Noisy),
}

impl Drop for Held {
    fn drop(&mut self) {
        match self {
            Held::Nothing => println!("dropping nothing held"),
            Held::One(noisy) => println!("dropping what holds {}", noisy.name),
        }
    }
}

fn consumed(noisy: Noisy) -> usize {
    set_aside!();
    let length = noisy.name.len();
    println!("the island holds {}", noisy.name);
    drop(noisy);
    println!("the island dropped it");
    length
}

fn read(noisy: &Noisy) -> String {
    set_aside!();
    format!("{} touched {}", noisy.name, noisy.touched)
}

fn touched(noisy: &mut Noisy) {
    set_aside!();
    noisy.touched += 1;
    noisy.name.push('!');
}

fn replaced(noisy: &mut Noisy, name: &str) {
    set_aside!();
    *noisy = Noisy::new(name);
    println!("the island replaced it");
}

fn made(name: &str) -> Noisy {
    set_aside!();
    Noisy::new(name)
}

fn passed(noisy: Noisy) -> Noisy {
    set_aside!();
    noisy
}

fn paired(first: &str, second: &str) -> Pair {
    set_aside!();
    Pair {
        first: Noisy::new(first),
        second: Noisy::new(second),
    }
}

fn split(pair: Pair) {
    set_aside!();
    println!(
        "the island splits {} and {}",
        pair.first.name, pair.second.name
    );
}

fn counted(all: &[Noisy]) -> u32 {
    set_aside!();
    all.iter().map(|noisy| noisy.touched).sum()
}

fn kept(all: Vec<Noisy>) -> Vec<Noisy> {
    set_aside!();
    all.into_iter().filter(|noisy| noisy.touched > 0).collect()
}

fn holds(held: &Held) -> bool {
    set_aside!();
    matches!(held, Held::One(_))
}

fn emptied(held: Held) -> Held {
    set_aside!();
    drop(held);
    Held::Nothing
}

fn maybe(name: Option<&str>) -> Option<Noisy> {
    set_aside!();
    name.map(Noisy::new)
}

pub fn main() {
    println!("consumed: {}", consumed(Noisy::new("given")));

    let mut lent = Noisy::new("lent");
    println!("read: {}", read(&lent));
    touched(&mut lent);
    touched(&mut lent);
    println!("read: {}", read(&lent));
    replaced(&mut lent, "replacement");
    println!("read: {}", read(&lent));
    drop(lent);
    println!("the program dropped the lent one");

    let back = made("made");
    println!("made: {back:?}");
    let back = passed(back);
    println!("passed back: {}", back.name);
    drop(back);

    let pair = paired("left", "right");
    println!("paired: {} {}", pair.first.name, pair.second.name);
    split(pair);
    println!("split");

    let mut all = vec![Noisy::new("a"), Noisy::new("b"), Noisy::new("c")];
    if let Some(second) = all.get_mut(1) {
        touched(second);
    }
    println!("counted: {}", counted(&all));
    let all = kept(all);
    println!(
        "kept: {:?}",
        all.iter().map(|noisy| &noisy.name).collect::<Vec<_>>()
    );
    drop(all);

    let held = Held::One(Noisy::new("inside"));
    println!("holds: {}", holds(&held));
    let held = emptied(held);
    println!("holds: {}", holds(&held));
    drop(held);

    println!(
        "maybe: {:?}",
        maybe(Some("perhaps")).map(|noisy| noisy.touched)
    );
    println!("maybe: {:?}", maybe(None).is_some());
    println!("done");
}
