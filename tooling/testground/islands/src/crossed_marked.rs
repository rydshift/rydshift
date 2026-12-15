//! Covers: fixtures_islands::island_marked.
//! Generic island functions whose type parameters are bound by `Copy`: the island copies a value
//! of the program's as it copies any, hands copies on, keeps one in a thread or a static, and
//! gives any number of them back, each the value the program's own copy is. A copy the island
//! changes is changed alone. A method of the program's takes a value of the island's by a
//! parameter bound by `Copy` in the same way, and the program's copies of one are apart.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &raw const value;
        // SAFETY: the pointer is to a local that is alive.
        let _ = unsafe { pointer.read() };
    };
}

/// A step of the program's.
pub trait Step: Copy + PartialEq + std::fmt::Debug {
    fn advance(&mut self, by: u32);
    fn at(self) -> u32;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    row: u32,
    column: u32,
}

impl Step for Spot {
    fn advance(&mut self, by: u32) {
        self.column += by;
        self.row += self.column / 10;
        self.column %= 10;
    }

    fn at(self) -> u32 {
        self.row * 10 + self.column
    }
}

impl Step for u32 {
    fn advance(&mut self, by: u32) {
        *self += by;
    }

    fn at(self) -> u32 {
        self
    }
}

/// Copies `start` along a path, and gives every stop.
pub fn walked<Stop: Step>(start: Stop, strides: &[u32]) -> Vec<Stop> {
    set_aside!();
    let mut now = start;
    let mut stops = vec![start];
    for stride in strides {
        now.advance(*stride);
        stops.push(now);
    }
    assert!(start.at() <= now.at());
    stops
}

/// The same value twice, and once behind an option.
pub fn doubled<Stop: Copy>(stop: Stop) -> (Stop, Option<Stop>, [Stop; 2]) {
    set_aside!();
    (stop, Some(stop), [stop; 2])
}

/// Writes a copy over the place.
pub fn restored<Stop: Step>(place: &mut Stop, from: Stop) -> bool {
    set_aside!();
    place.advance(3);
    let changed = *place;
    *place = from;
    changed == *place
}

/// Keeps a copy past the call, in a thread it joins.
pub fn compared<Stop: Step + Send + 'static>(left: Stop, right: Stop) -> bool {
    set_aside!();
    let kept: Vec<Stop> = vec![left; 3];
    let lasting: &'static [Stop] = Vec::leak(kept);
    lasting.iter().all(|stop| *stop == right)
}

/// Calls the same function with copies of one closure.
pub fn applied<Apply: Fn(u32) -> u32 + Copy>(apply: Apply, value: u32) -> u32 {
    set_aside!();
    let twice = |value| apply(apply(value));
    let again = apply;
    again(twice(value))
}

/// What the program does with values of the island's it copies.
pub trait Copier {
    fn spread<Value: Copy + Into<u64>>(&self, value: Value) -> u64;
    fn bumped<Value: Copy + std::ops::AddAssign + std::fmt::Debug>(&self, value: Value) -> String;
    fn chosen<Value: Copy>(&self, left: Value, right: Value, first: bool) -> Value;
}

pub struct Copies(usize);

impl Copier for Copies {
    fn spread<Value: Copy + Into<u64>>(&self, value: Value) -> u64 {
        vec![value; self.0].into_iter().map(Into::into).sum()
    }

    fn bumped<Value: Copy + std::ops::AddAssign + std::fmt::Debug>(&self, value: Value) -> String {
        let mut changed = value;
        changed += value;
        let again = changed;
        changed += value;
        format!("{value:?} {again:?} {changed:?}")
    }

    fn chosen<Value: Copy>(&self, left: Value, right: Value, first: bool) -> Value {
        let both = [left, right, left];
        both[usize::from(!first)]
    }
}

/// A number of the island's own.
#[derive(Clone, Copy, Debug)]
struct Tick(u16);

impl From<Tick> for u64 {
    fn from(tick: Tick) -> u64 {
        u64::from(tick.0)
    }
}

impl std::ops::AddAssign for Tick {
    fn add_assign(&mut self, other: Self) {
        self.0 += other.0;
    }
}

pub fn handed<Copying: Copier>(copier: &Copying) -> String {
    set_aside!();
    let tick = Tick(6);
    let spread = copier.spread(tick) + copier.spread(5_u8);
    let bumped = copier.bumped(tick);
    let chosen = copier.chosen(Tick(1), Tick(2), false);
    format!("{spread} {bumped} {chosen:?} {tick:?}")
}

pub fn main() {
    let spot = Spot { row: 1, column: 8 };
    println!("{:?}", walked(spot, &[1, 2, 30]));
    println!("{:?}", walked(40_u32, &[2, 0]));
    println!("{:?} {spot:?}", doubled(spot));
    println!("{:?}", doubled("text"));
    let mut place = spot;
    println!(
        "{} {place:?}",
        restored(&mut place, Spot { row: 0, column: 0 })
    );
    let mut number = 1_u32;
    println!("{} {number}", restored(&mut number, 4));
    println!("{} {}", compared(spot, spot), compared(1_u32, 2));
    let offset = 3;
    println!("{}", applied(|value| value * 2 + offset, 1));
    println!("{}", handed(&Copies(3)));
}
