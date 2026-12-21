//! Generic island functions the program calls with its own types. In the island each type
//! parameter is a proxy, which implements every trait the parameter's bounds require, their
//! supertraits among them, by calling the program's implementation: of a method that reads its
//! value, changes it, takes it, or has none, a provided one included. A value the island owns is
//! dropped by the program when the island lets go of it, one it gives back is the program's
//! again, and a panic of the program's code in a method unwinds through the island as the
//! program's own. An associated type a bound leaves to the program's impl is a proxy of its own,
//! which the island drops or gives back, and a bound may name the function's lifetimes. A value
//! of a slot inside a record of the crate generic over it, an option or a result crosses as its
//! entry, moved, lent or lent to change, and a record generic over a type crosses at each
//! instantiation. A bound may ask a trait of another type at a slot's, which the island
//! implements for that type by calling the program's impl. A bound may name a trait a macro of
//! the same name beside it implements, which the crate exports at its root, as `syn`'s `Token!`
//! and `Token` are. A method of an impl generic over a type is the island's at that type's proxy.
//! A record holding one generic record at two instantiations reaches the codec of each argument.
//! The island's values a proxy's generic methods hand the program are `island_value_generics`.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &raw const value;
        // SAFETY: the pointer is to a local that is alive.
        let _ = unsafe { pointer.read() };
    };
}

/// What a tally of the program's does.
pub trait Tally: PartialEq {
    fn total(&self) -> u32;
    fn add(&mut self, amount: u32);
    fn named(&self, prefix: &str) -> String;
    fn into_total(self) -> u64
    where
        Self: Sized;
    fn zero() -> Self
    where
        Self: Sized;
    fn split(&self) -> Self
    where
        Self: Sized;
}

/// A tally that says when it is dropped.
#[derive(Debug, PartialEq)]
pub struct Coins {
    count: u32,
    label: String,
}

impl Drop for Coins {
    fn drop(&mut self) {
        println!("dropped {} at {}", self.label, self.count);
    }
}

impl PartialEq<Coins> for u32 {
    fn eq(&self, other: &Coins) -> bool {
        *self == other.count
    }
}

impl PartialOrd<Coins> for u32 {
    fn partial_cmp(&self, other: &Coins) -> Option<std::cmp::Ordering> {
        println!("comparing {self} with {}", other.label);
        self.partial_cmp(&other.count)
    }
}

impl Tally for Coins {
    fn total(&self) -> u32 {
        self.count
    }

    fn add(&mut self, amount: u32) {
        self.count += amount;
    }

    fn named(&self, prefix: &str) -> String {
        format!("{prefix} {} of {}", self.label, self.count)
    }

    fn into_total(self) -> u64 {
        u64::from(self.count) * 100
    }

    fn zero() -> Self {
        Coins {
            count: 0,
            label: String::from("zero"),
        }
    }

    fn split(&self) -> Self {
        Coins {
            count: self.count / 2,
            label: format!("half of {}", self.label),
        }
    }
}

/// A tally of marks, compared by what it holds.
#[derive(Debug)]
pub struct Marks(Vec<u8>);

impl PartialEq for Marks {
    fn eq(&self, other: &Self) -> bool {
        self.0.len() == other.0.len()
    }

    /// The program's own, which the island calls in place of the default.
    #[expect(
        clippy::partialeq_ne_impl,
        reason = "the fixture holds an impl of `ne` the island must call"
    )]
    fn ne(&self, other: &Self) -> bool {
        println!("marks compared unequal");
        self.0.len() != other.0.len()
    }
}

impl Tally for Marks {
    fn total(&self) -> u32 {
        self.0.iter().map(|mark| u32::from(*mark)).sum()
    }

    fn add(&mut self, amount: u32) {
        self.0.push(u8::try_from(amount % 256).unwrap_or(u8::MAX));
    }

    fn named(&self, prefix: &str) -> String {
        format!("{prefix} marks {:?}", self.0)
    }

    fn into_total(self) -> u64 {
        u64::from(self.total())
    }

    fn zero() -> Self {
        Marks(Vec::new())
    }

    fn split(&self) -> Self {
        Marks(self.0.iter().step_by(2).copied().collect())
    }
}

/// Adds what `first` counts to `second`, compares it with `third`, takes `first`, and gives back
/// half of a fresh tally that counts what `third` does.
fn combined<Counted: Tally>(first: Counted, second: &mut Counted, third: &Counted) -> Counted {
    set_aside!();
    second.add(first.total());
    println!(
        "{}: equal {} unequal {}",
        second.named("second"),
        *second == *third,
        *second != *third
    );
    let mut made = Counted::zero();
    made.add(third.total());
    println!("first was {}", first.into_total());
    made.split()
}

/// Names two tallies of two types.
fn paired<Left: Tally, Right: Tally>(left: &Left, right: &Right) -> String {
    set_aside!();
    format!("{} and {}", left.named("left"), right.named("right"))
}

/// Adds `amount` to `value` and gives what it then counts.
fn checked(value: &mut impl Tally, amount: u32) -> u32 {
    set_aside!();
    value.add(amount);
    value.total()
}

/// What a reading of the program's reads.
pub trait Gauge {
    fn level(&self) -> u32;
}

/// A source of the program's, whose readings are of a type its impl chooses.
pub trait Source {
    type Reading: Gauge;
    fn reading(&self, scale: u32) -> Self::Reading;
}

/// What labels itself, with a lifetime its bound names.
pub trait Labelled<'text> {
    fn label(&self) -> String;
}

/// A reading that says when it is dropped.
#[derive(Debug)]
pub struct Dial(u32);

impl Drop for Dial {
    fn drop(&mut self) {
        println!("dial at {} dropped", self.0);
    }
}

impl Gauge for Dial {
    fn level(&self) -> u32 {
        self.0
    }
}

/// A source whose readings are dials.
pub struct Meter {
    base: u32,
}

impl Source for Meter {
    type Reading = Dial;

    fn reading(&self, scale: u32) -> Dial {
        Dial(self.base * scale)
    }
}

impl<'text> Labelled<'text> for Meter {
    fn label(&self) -> String {
        format!("meter at {}", self.base)
    }
}

/// Sums two readings of `source`, which the island drops.
fn surveyed(source: &impl Source) -> u32 {
    set_aside!();
    let first = source.reading(2);
    let second = source.reading(3);
    first.level() + second.level()
}

/// A reading of `source`, which the program takes back.
fn read_out<Sourced: Source>(source: &Sourced) -> Sourced::Reading {
    set_aside!();
    source.reading(10)
}

/// The label of `value`, after `prefix`.
fn labelled<'text, Labels: Labelled<'text>>(value: &Labels, prefix: &'text str) -> String {
    set_aside!();
    format!("{prefix}: {}", value.label())
}

/// A value beside a note: a record of the crate, generic over what it holds.
#[derive(Debug)]
pub struct Noted<Held> {
    held: Held,
    note: String,
}

/// Takes `first`, lends `second`, and lends `third` to change, each a record that holds a tally,
/// and gives back an option and a record that hold tallies.
fn regrouped<Counted: Tally>(
    first: Noted<Counted>,
    second: &Noted<Counted>,
    third: &mut Noted<Counted>,
) -> (Option<Counted>, Result<Noted<Counted>, String>) {
    set_aside!();
    third.held.add(second.held.total());
    third.note.push_str(", added to");
    println!("{}: {}", first.note, second.held.named("second"));
    if first.held.total() == 0 {
        return (None, Err(first.note));
    }
    let made = Noted {
        held: Counted::zero(),
        note: format!("made beside {}", second.note),
    };
    (Some(first.held), Ok(made))
}

/// Doubles what `wrapped` holds, a record generic over it, at two instantiations.
fn doubled(wrapped: Noted<u32>) -> Noted<u64> {
    set_aside!();
    Noted {
        held: u64::from(wrapped.held) * 2,
        note: format!("{} doubled", wrapped.note),
    }
}

/// Gives back `value`, of a parameter with no bound, whose proxy implements no trait.
fn held_as_given<Held>(value: Held) -> Held {
    set_aside!();
    value
}

/// Compares `wanted`, of a type that is no slot, with a value of the slot, by the program's impl
/// of a trait of `u32` at the slot's type, its provided method included.
fn compared<Sought: Tally>(wanted: u32, sought: &Sought) -> String
where
    u32: PartialOrd<Sought>,
{
    set_aside!();
    format!(
        "{} {:?} {}",
        wanted == *sought,
        wanted.partial_cmp(sought),
        wanted < *sought
    )
}

pub mod marked {
    /// What the program marks a value of its own with.
    pub trait Marked {
        fn mark(&self) -> u32;
    }

    /// Implements `Marked`: exported at the crate's root under this module's path, as `syn`'s
    /// `Token!` is beside its trait `Token`.
    #[macro_export]
    macro_rules! Marked {
        ($marked:ty, $mark:expr) => {
            impl $crate::island_generics::marked::Marked for $marked {
                fn mark(&self) -> u32 {
                    $mark
                }
            }
        };
    }
}

crate::Marked!(Coins, 7);

pub mod sized {
    /// A width declared in a module of its own, which the module that calls an island function
    /// of it names only in that function's instances.
    #[derive(Clone, Copy)]
    pub struct Width(pub u32);
}

/// A value widened by a width of another module's, at two instances.
fn widened<Value: Copy + Into<u64>>(value: Value, width: sized::Width) -> u64 {
    set_aside!();
    value.into() + u64::from(width.0)
}

/// Asks the program's value for its mark through the trait the macro of its name implements.
fn marked<Value: marked::Marked>(value: &Value) -> u32 {
    set_aside!();
    value.mark()
}

/// A name the island compares with text of any type, by an impl generic over what it is compared
/// with: a proxy of that type's.
pub struct Tag(String);

impl<T: AsRef<str> + ?Sized> PartialEq<T> for Tag {
    fn eq(&self, other: &T) -> bool {
        set_aside!();
        self.0 == other.as_ref()
    }
}

/// Text of the program's, which the island reads through its proxy.
struct Spelled(&'static str);

impl AsRef<str> for Spelled {
    fn as_ref(&self) -> &str {
        self.0
    }
}

/// Ranges of what `Bound` is, a record generic over it crossing at each instantiation.
pub struct Ranges<Bound> {
    ranges: Vec<(Bound, Bound)>,
}

/// A bound of bytes, a record of its own.
pub struct Byte {
    value: u8,
}

/// A bound of letters, a record of its own.
pub struct Letter {
    value: char,
}

/// Holds the generic record at both instantiations, whose codecs reach both bounds.
pub struct Classes {
    bytes: Ranges<Byte>,
    letters: Ranges<Letter>,
}

/// Reads both instantiations in the island.
fn described(classes: &Classes) -> String {
    set_aside!();
    let bytes: Vec<String> = classes
        .bytes
        .ranges
        .iter()
        .map(|(low, high)| format!("{}-{}", low.value, high.value))
        .collect();
    let letters: Vec<String> = classes
        .letters
        .ranges
        .iter()
        .map(|(low, high)| format!("{}-{}", low.value, high.value))
        .collect();
    format!("{} {}", bytes.join(","), letters.join(","))
}

pub fn main() {
    let mut second = Coins {
        count: 5,
        label: String::from("second"),
    };
    let third = Coins {
        count: 9,
        label: String::from("third"),
    };
    let first = Coins {
        count: 4,
        label: String::from("first"),
    };
    let half = combined(first, &mut second, &third);
    println!("half: {half:?}, second: {second:?}");
    let mut marks = Marks(vec![1, 2, 3]);
    let other = Marks(vec![7]);
    let given = combined(Marks(vec![10]), &mut marks, &other);
    println!("marks: {given:?} {marks:?}");
    println!("{}", paired(&second, &marks));
    println!("checked: {}", checked(&mut marks, 300));
    let meter = Meter { base: 4 };
    println!("surveyed: {}", surveyed(&meter));
    let dial = read_out(&meter);
    println!("read out: {}", dial.level());
    println!("{}", labelled(&meter, "label"));
    let coins = |count: u32, label: &str| Coins {
        count,
        label: String::from(label),
    };
    let mut kept = Noted {
        held: coins(2, "kept"),
        note: String::from("kept"),
    };
    let lent = Noted {
        held: coins(3, "lent"),
        note: String::from("lent"),
    };
    let taken = Noted {
        held: coins(6, "taken"),
        note: String::from("taken"),
    };
    let (moved, made) = regrouped(taken, &lent, &mut kept);
    println!("moved {moved:?}, made {made:?}, kept {kept:?}");
    let empty = Noted {
        held: coins(0, "empty"),
        note: String::from("empty"),
    };
    let (none, refused) = regrouped(empty, &lent, &mut kept);
    println!("none {none:?}, refused {refused:?}, kept {kept:?}");
    println!("compared: {}", compared(3, &coins(5, "five")));
    println!("compared: {}", compared(5, &coins(5, "same")));
    println!("held as given: {:?}", held_as_given(coins(8, "whole")));
    println!("marked: {}", marked(&coins(1, "marked")));
    println!(
        "widened: {} {}",
        widened(3_u8, sized::Width(2)),
        widened(4_u16, sized::Width(5))
    );
    println!(
        "{:?}",
        doubled(Noted {
            held: 21,
            note: String::from("half"),
        })
    );
}

#[expect(
    clippy::cmp_owned,
    reason = "the fixture compares with an owned `String`, through its own `PartialEq<String>`"
)]
pub fn panic_case_program_panics_in_a_proxied_method() {
    let mut coins = Coins {
        count: u32::MAX,
        label: String::from("full"),
    };
    checked(&mut coins, 1);
    let tag = Tag(String::from("alpha"));
    println!(
        "{} {} {}",
        tag == "alpha",
        tag == String::from("beta"),
        tag == Spelled("alpha")
    );
    let classes = Classes {
        bytes: Ranges {
            ranges: vec![(Byte { value: 1 }, Byte { value: 9 })],
        },
        letters: Ranges {
            ranges: vec![
                (Letter { value: 'a' }, Letter { value: 'f' }),
                (Letter { value: 'x' }, Letter { value: 'z' }),
            ],
        },
    };
    println!("{}", described(&classes));
}
