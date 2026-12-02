//! Covers: fixtures::comparison_semantics, fixtures::comparison_order, fixtures::wide_derives.
//! Comparisons as Rust's: checked stores, the byte order of text, ordering of options, enums and
//! tuples, the order of comparison calls, and derives over wide structs and enums.

use std::cell::{Cell, RefCell};
use std::cmp::{Ordering, Reverse};
use std::fmt;
use std::rc::Rc;

// Rust orders text by its UTF-8 bytes: a scalar above U+FFFF sorts after every scalar below
// it, which is the opposite of comparing UTF-16 code units.
const BELOW: &str = "\u{ffff}";
const ABOVE: &str = "\u{10000}";

#[derive(Debug, Clone, Copy)]
struct Tag(char);

impl PartialEq for Tag {
    fn eq(&self, other: &Self) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }
}

#[derive(Debug, PartialEq)]
struct Label {
    tag: Tag,
    weight: u8,
}

#[derive(Debug, PartialEq, PartialOrd)]
struct Version {
    major: u32,
    name: &'static str,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
enum Level {
    Low,
    Mid(u8),
    High { boost: i8 },
}

fn text_order() {
    println!("text lt = {} {}", BELOW < ABOVE, ABOVE < BELOW);
    println!(
        "text max = {} {}",
        std::cmp::max(BELOW, ABOVE).len(),
        BELOW.max(ABOVE).len()
    );
    println!(
        "text min = {} {}",
        std::cmp::min(BELOW, ABOVE).len(),
        ABOVE.min(BELOW).len()
    );
    println!("text cmp = {:?} {:?}", BELOW.cmp(ABOVE), ABOVE.cmp(BELOW));
    let owned_below = String::from(BELOW);
    let owned_above = String::from(ABOVE);
    println!(
        "string = {} {:?}",
        owned_below < owned_above,
        owned_below.cmp(&owned_above)
    );
    println!(
        "string max = {}",
        std::cmp::max(owned_below, owned_above).len()
    );
    let mut words = [ABOVE, "b", BELOW, "a"];
    words.sort();
    let lengths: Vec<usize> = words.iter().map(|word| word.len()).collect();
    println!("sorted = {lengths:?}");
}

fn option_order() {
    let none: Option<&str> = None;
    let other_none: Option<&str> = None;
    let below = Some(BELOW);
    let above = Some(ABOVE);
    println!(
        "option lt = {} {} {}",
        below < above,
        none < below,
        below < none
    );
    println!(
        "option le = {} {} {}",
        below <= above,
        none <= other_none,
        below <= none
    );
    println!(
        "option gt = {} {} {}",
        below > above,
        none > below,
        below > none
    );
    println!(
        "option ge = {} {} {}",
        below >= above,
        none >= other_none,
        none >= below
    );
    println!(
        "option cmp = {:?} {:?}",
        below.cmp(&above),
        none.cmp(&below)
    );
    println!("option max = {:?}", below.max(above).map(str::len));

    let nested: [Option<Option<i32>>; 3] = [None, Some(None), Some(Some(-1))];
    for left in nested {
        for right in nested {
            print!("{}{}", u8::from(left < right), u8::from(left >= right));
        }
    }
    println!();

    let first = Some((1, "b"));
    let second = Some((1, "a"));
    let missing: Option<(i32, &str)> = None;
    println!(
        "pairs = {} {} {}",
        first > second,
        missing < second,
        first.max(second) == first
    );
    let zero = Some(0);
    let no_number: Option<i32> = None;
    println!(
        "zero = {} {} {}",
        zero > no_number,
        zero >= no_number,
        no_number <= zero
    );
}

fn float_order() {
    let nan = f64::NAN;
    let other_nan = f64::NAN;
    println!(
        "float cmp = {:?} {:?} {:?}",
        1.0f64.partial_cmp(&2.0),
        nan.partial_cmp(&1.0),
        0.0f64.partial_cmp(&-0.0)
    );
    println!("float max = {} {}", nan.max(1.0), 1.0f64.max(nan));
    println!(
        "float lt = {} {} {}",
        nan < 1.0,
        nan >= 1.0,
        nan != other_nan
    );
    let some_nan = Some(nan);
    let no_float: Option<f64> = None;
    println!(
        "option float = {} {} {} {}",
        some_nan < Some(1.0),
        some_nan >= Some(1.0),
        no_float < some_nan,
        some_nan == Some(other_nan)
    );
}

fn user_equality() {
    let upper = Tag('A');
    let lower = Tag('a');
    let no_tag: Option<Tag> = None;
    println!("tag = {} {}", upper == lower, upper != Tag('b'));
    println!(
        "option tag = {} {}",
        Some(upper) == Some(lower),
        Some(upper) != no_tag
    );
    let left = Label {
        tag: upper,
        weight: 1,
    };
    let right = Label {
        tag: lower,
        weight: 1,
    };
    let heavier = Label {
        tag: lower,
        weight: 2,
    };
    println!("label = {} {}", left == right, left == heavier);
    println!("tuple = {}", (upper, 1) == (lower, 1));
    println!("vec = {}", vec![upper, lower] == vec![lower, upper]);
    println!("array = {}", [upper] == [lower]);
    println!("contains = {}", [Tag('x'), Tag('Y')].contains(&Tag('y')));
}

fn derived_order() {
    let old = Version {
        major: 1,
        name: ABOVE,
    };
    let new = Version {
        major: 1,
        name: BELOW,
    };
    println!("version = {} {:?}", old > new, old.partial_cmp(&new));
    let levels = [
        Level::High { boost: -1 },
        Level::Mid(200),
        Level::Low,
        Level::Mid(3),
    ];
    let mut sorted = levels;
    sorted.sort();
    println!("levels = {sorted:?}");
    println!(
        "level = {} {} {:?}",
        Level::Low < Level::Mid(0),
        Level::Mid(9) < Level::Mid(10),
        Level::High { boost: 1 }.cmp(&Level::High { boost: -1 })
    );
    println!(
        "level max = {:?} {:?}",
        levels.iter().max(),
        std::cmp::max(Level::Mid(1), Level::Low)
    );
    println!(
        "clamp = {:?}",
        Level::High { boost: 0 }.clamp(Level::Low, Level::Mid(5))
    );
}

fn semantics() {
    text_order();
    option_order();
    float_order();
    user_equality();
    derived_order();
}

/// Says which of its methods is asked, and of which values.
#[derive(Debug)]
struct Loud(u32, char);

impl PartialEq for Loud {
    fn eq(&self, other: &Self) -> bool {
        println!("eq {}{} {}{}", self.0, self.1, other.0, other.1);
        self.0 == other.0
    }
}

impl Eq for Loud {}

impl PartialOrd for Loud {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }

    fn lt(&self, other: &Self) -> bool {
        println!("lt {}{} {}{}", self.0, self.1, other.0, other.1);
        self.0 < other.0
    }

    fn gt(&self, other: &Self) -> bool {
        println!("gt {}{} {}{}", self.0, self.1, other.0, other.1);
        self.0 > other.0
    }
}

impl Ord for Loud {
    fn cmp(&self, other: &Self) -> Ordering {
        println!("cmp {}{} {}{}", self.0, self.1, other.0, other.1);
        self.0.cmp(&other.0)
    }
}

/// Drops loudly, and is ordered by its value.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

/// Overrides `max`, which `cmp::max` then calls.
#[derive(Debug, PartialEq, Eq)]
struct Picky(u32);

impl PartialOrd for Picky {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Picky {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }

    fn max(self, other: Self) -> Self {
        println!("own max");
        if self.0.is_multiple_of(2) {
            self
        } else {
            other
        }
    }
}

fn below<T: PartialOrd>(left: &T, right: &T) -> bool {
    left < right
}

fn differ<T: PartialEq>(left: &T, right: &T) -> bool {
    left != right
}

fn shared_equal<T: PartialEq>(left: &Rc<T>, right: &Rc<T>) -> bool {
    left == right
}

fn largest<T: Ord>(left: T, right: T) -> T {
    left.max(right)
}

fn order() {
    println!("{:?}", std::cmp::max(Loud(1, 'a'), Loud(1, 'b')));
    println!("{:?}", std::cmp::min(Loud(1, 'a'), Loud(1, 'b')));
    println!("{:?}", Loud(5, 'a').clamp(Loud(1, 'b'), Loud(3, 'c')));
    println!("{:?}", Loud(0, 'a').clamp(Loud(1, 'b'), Loud(3, 'c')));
    println!("{:?}", largest(Loud(2, 'x'), Loud(2, 'y')));
    println!("{:?}", largest(Picky(3), Picky(5)));
    println!("{:?}", std::cmp::max(Picky(4), Picky(5)));
    println!("{:?}", std::cmp::max(Noisy(7), Noisy(7)));
    println!("{:?}", std::cmp::min(Noisy(7), Noisy(8)));
    println!("{:?}", Noisy(6).max(Noisy(9)));
    println!("{:?}", Noisy(6).min(Noisy(9)));
    println!("{:?}", Noisy(9).clamp(Noisy(1), Noisy(4)));
    println!(
        "{:?}",
        std::cmp::max_by_key(Noisy(2), Noisy(8), |noisy| Reverse(noisy.0))
    );
    println!(
        "{:?}",
        std::cmp::min_by_key(Loud(4, 'a'), Loud(4, 'b'), |loud| loud.0)
    );

    let values = [Loud(1, 'a'), Loud(2, 'b'), Loud(3, 'c')];
    println!("{}", values.starts_with(&[Loud(1, 'p')]));
    println!("{}", values.ends_with(&[Loud(3, 's')]));
    println!("{}", values.contains(&Loud(2, 'q')));
    println!(
        "{}",
        values[..] == [Loud(1, 'x'), Loud(2, 'y'), Loud(3, 'z')]
    );

    println!("{}", below(&Loud(1, 'a'), &Loud(2, 'b')));
    println!("{}", differ(&Loud(1, 'a'), &Loud(1, 'b')));
    println!(
        "{}",
        below(&(Loud(1, 'a'), Loud(2, 'b')), &(Loud(1, 'c'), Loud(3, 'd')))
    );
    println!(
        "{}",
        differ(&(Loud(1, 'a'), Loud(2, 'b')), &(Loud(1, 'c'), Loud(2, 'd')))
    );
    println!("{}", below(&Reverse(Loud(1, 'a')), &Reverse(Loud(2, 'b'))));
    println!(
        "{:?}",
        [Loud(1, 'a'), Loud(3, 'b'), Loud(2, 'c')]
            .into_iter()
            .map(Reverse)
            .max()
    );
    println!("{}", below(&Rc::new(Loud(1, 'a')), &Rc::new(Loud(2, 'b'))));
    println!(
        "{}",
        below(&RefCell::new(Loud(1, 'a')), &RefCell::new(Loud(2, 'b')))
    );
    println!("{}", below(&Cell::new(1), &Cell::new(2)));
    println!("{}", below(&Some(Loud(1, 'a')), &Some(Loud(2, 'b'))));

    // An `Rc` of what is `Eq` is equal to itself without being asked; of a float, it is asked.
    let nan = Rc::new(f64::NAN);
    println!("{}", nan == Rc::clone(&nan));
    let loud = Rc::new(Loud(1, 'a'));
    println!("{} {}", loud == Rc::clone(&loud), loud != Rc::clone(&loud));
    println!("{}", loud == Rc::new(Loud(1, 'b')));
    println!("{}", shared_equal(&loud, &Rc::clone(&loud)));
    println!("{}", shared_equal(&loud, &Rc::new(Loud(1, 'c'))));
    println!("{}", shared_equal(&nan, &Rc::clone(&nan)));
}

pub fn panic_case_clamp_bounds_reversed() {
    println!("{:?}", Noisy(2).clamp(Noisy(5), Noisy(3)));
}

pub struct Celsius(pub i32);

impl fmt::Debug for Celsius {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}°C", self.0)
    }
}

#[derive(Debug)]
pub struct Reading {
    pub station: String,
    pub hour: u8,
    pub temperature: Celsius,
    pub humidity: f64,
    pub gusts: Vec<u16>,
    pub note: Option<&'static str>,
    pub calibrated: bool,
}

#[derive(Debug)]
pub struct Six(
    pub u8,
    pub i16,
    pub char,
    pub &'static str,
    pub (u8, u8),
    pub [u8; 2],
);

#[derive(Debug)]
pub enum Event {
    Quiet,
    Storm {
        name: String,
        level: u8,
        wind: u16,
        rain: f32,
        cells: Vec<i8>,
        warned: bool,
    },
    Front(u8, u8, u8, u8, u8, Celsius),
}

#[derive(Debug)]
pub struct Wide<T> {
    pub first: T,
    pub second: T,
    pub third: Option<T>,
    pub fourth: Vec<T>,
    pub fifth: (T, u8),
    pub sixth: u8,
}

fn derives() {
    let reading = Reading {
        station: String::from("north"),
        hour: 7,
        temperature: Celsius(-3),
        humidity: 0.5,
        gusts: vec![12, 30],
        note: Some("icy"),
        calibrated: true,
    };
    println!("{reading:?}");
    println!("{reading:#?}");
    let six = Six(1, -2, 'c', "d", (5, 6), [7, 8]);
    println!("{six:?}");
    println!("{six:#?}");
    for event in [
        Event::Quiet,
        Event::Storm {
            name: String::from("ana"),
            level: 3,
            wind: 90,
            rain: 1.25,
            cells: vec![-1, 2],
            warned: false,
        },
        Event::Front(1, 2, 3, 4, 5, Celsius(18)),
    ] {
        println!("{event:?}");
    }
    let wide = Wide {
        first: Celsius(1),
        second: Celsius(2),
        third: None,
        fourth: vec![Celsius(4)],
        fifth: (Celsius(5), 5),
        sixth: 6,
    };
    println!("{wide:?}");
    println!(
        "{:>8?}",
        Wide {
            first: 1u8,
            second: 2,
            third: Some(3),
            fourth: Vec::new(),
            fifth: (5, 5),
            sixth: 6
        }
    );
}

pub fn main() {
    semantics();
    order();
    derives();
}
