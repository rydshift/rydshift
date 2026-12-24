//! Island functions an adapter carries across: one generic over a constant, and over one beside a
//! closure or a type a function declares; an `async` one, one that never returns, a trait's
//! provided method, a method of an impl a macro wrote and of one that names its type by a path from
//! its own module; and ones that take a function pointer, more of one signature than 256, a future
//! answering a trait object, a trait object by reference or lent mutably, and a cell, or give back
//! a boxed trait object, one whose bound names the function's own type parameter, or a struct or an
//! enum holding one, a generic struct whose fields are private to its module among them; one that
//! tracks its caller; `const fn`s, a method of a `const` trait's impl and one giving an `impl
//! Trait` among them, and functions a macro writes, an `async` one among them; and
//! statics and constants whose initializers read through raw pointers.

use std::cell::Cell;
use std::fmt::{self, Debug, Write};
use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

fn generic_over_a_constant<const N: usize>(base: usize) -> usize {
    set_aside!();
    base * N
}

/// Generic over a constant beside a closure, and a type a function declares, which no island
/// names: each instance is one at its constant, the type a host proxy.
fn repeated_over<const N: usize, F: Fn(usize) -> usize>(apply: F) -> usize {
    set_aside!();
    (0..N).map(apply).sum()
}

fn measured_over<const N: usize, M: Measured>(measured: &M) -> usize {
    set_aside!();
    measured.measure() * N
}

trait Measured {
    fn measure(&self) -> usize;
}

async fn asynchronous(value: u32) -> u32 {
    set_aside!();
    value + 1
}

/// Awaits a future the program hands it, whose answer is itself a trait object.
async fn awaits_an_object(future: Pin<Box<dyn Future<Output = Box<dyn Debug>>>>) -> usize {
    set_aside!();
    format!("{:?}", future.await).len()
}

fn takes_a_function(apply: fn(u32) -> u32) -> u32 {
    set_aside!();
    apply(4) + apply(5)
}

fn doubled(value: u32) -> u32 {
    value * 2
}

/// Calls each function it is handed, more of one signature than an island holds trampolines of
/// before it knows how many the program makes.
fn applies_each(functions: Vec<fn(u32) -> u32>) -> u32 {
    set_aside!();
    functions.iter().map(|function| function(1)).sum()
}

fn offset<const N: u32>(value: u32) -> u32 {
    value + N
}

/// Picks one of two functions, in const code as well as in the program's: rustc evaluates its body
/// for a constant, and the program calls the island.
const fn picked(first: fn(u32) -> u32, second: fn(u32) -> u32, take_first: bool) -> fn(u32) -> u32 {
    set_aside!();
    if take_first { first } else { second }
}

/// Which of two functions it picks.
struct Picker {
    takes_first: bool,
}

impl Picker {
    /// The same picked through a method, of a pair taken apart where it is taken.
    #[expect(
        clippy::type_complexity,
        reason = "the island function takes this signature as written, which is what crosses"
    )]
    const fn pick(&self, (first, second): (fn(u32) -> u32, fn(u32) -> u32)) -> fn(u32) -> u32 {
        set_aside!();
        if self.takes_first { first } else { second }
    }
}

/// Picks one of two functions through a trait const code may call.
const trait Picking {
    fn picked_by(&self, first: fn(u32) -> u32, second: fn(u32) -> u32) -> fn(u32) -> u32;
}

const impl Picking for Picker {
    fn picked_by(&self, first: fn(u32) -> u32, second: fn(u32) -> u32) -> fn(u32) -> u32 {
        set_aside!();
        if self.takes_first { first } else { second }
    }
}

/// Gives what calls the function it is handed, which const code may make as well.
const fn picked_opaquely(first: fn(u32) -> u32) -> impl Fn(u32) -> u32 {
    set_aside!();
    move |value| first(value)
}

const PICKED_BY_TRAIT: fn(u32) -> u32 =
    Picker { takes_first: true }.picked_by(doubled, offset::<3>);

/// Writes a function that applies the function it is handed twice, its body the macro's.
macro_rules! applier {
    ($name:ident) => {
        fn $name(function: fn(u32) -> u32, value: u32) -> u32 {
            set_aside!();
            function(function(value))
        }
    };
}

applier!(applied_twice);

/// Writes a method that hands a function what it picks, its body the macro's.
macro_rules! handing {
    () => {
        fn handed(&self, function: fn(u32) -> u32) -> u32 {
            set_aside!();
            function(u32::from(self.takes_first) + 1)
        }
    };
}

impl Picker {
    handing!();
}

/// Writes an `async fn` that hands a function what it is given, its body the macro's.
macro_rules! awaiting {
    ($name:ident) => {
        async fn $name(function: fn(u32) -> u32, value: u32) -> u32 {
            set_aside!();
            function(value) + 1
        }
    };
}

awaiting!(applied_later);

/// Holds a function the program hands the island, a boxed object and a number.
struct Scaling {
    scale: fn(u32) -> u32,
    label: Box<dyn Debug>,
    count: u32,
}

/// A way to change a value, one of them a function.
enum Change {
    By(fn(u32) -> u32),
    Add { amount: u32 },
    Keep,
}

fn scaled(scaling: Scaling, value: u32) -> String {
    set_aside!();
    format!(
        "{:?} {}",
        scaling.label,
        (scaling.scale)(value) + scaling.count
    )
}

fn changed(changes: Vec<Change>, value: u32) -> u32 {
    set_aside!();
    changes.iter().fold(value, |value, change| match change {
        Change::By(function) => function(value),
        Change::Add { amount } => value + amount,
        Change::Keep => value,
    })
}

fn made_scaling(count: u32) -> Scaling {
    set_aside!();
    Scaling {
        scale: doubled,
        label: Box::new("made"),
        count,
    }
}

/// A record whose fields are private to its module, generic over what it scales.
mod sealing {
    use std::fmt::Debug;

    pub struct Sealed<T>
    where
        T: Copy,
    {
        scale: fn(T) -> T,
        label: Box<dyn Debug>,
        pub count: T,
    }

    impl<T: Copy> Sealed<T> {
        pub fn new(scale: fn(T) -> T, label: Box<dyn Debug>, count: T) -> Self {
            Self {
                scale,
                label,
                count,
            }
        }

        pub fn shown(&self, value: T) -> String
        where
            T: Debug,
        {
            format!("{:?} {:?}", self.label, (self.scale)(value))
        }
    }
}

fn sealed_scaled(sealed: sealing::Sealed<u32>, value: u32) -> String {
    set_aside!();
    format!("{} {}", sealed.shown(value), sealed.count)
}

fn made_sealed(count: u32) -> sealing::Sealed<u32> {
    set_aside!();
    sealing::Sealed::new(doubled, Box::new("sealed"), count)
}

const PICKED: fn(u32) -> u32 = picked(doubled, offset::<3>, true);
const PICKED_BY_METHOD: fn(u32) -> u32 = Picker { takes_first: false }.pick((doubled, offset::<3>));

fn takes_a_trait_object(shown: &dyn Debug) -> usize {
    set_aside!();
    format!("{shown:?}").len()
}

fn takes_a_cell(cell: &Cell<u32>) -> u32 {
    set_aside!();
    cell.set(cell.get() + 1);
    cell.get()
}

fn gives_a_boxed_object(value: u32) -> Box<dyn Debug> {
    set_aside!();
    Box::new(value * 3)
}

/// A label of the program's, which the island's iterator gives back each of its items as.
#[derive(Clone, Debug)]
#[expect(
    dead_code,
    reason = "the label is read by its `Debug` alone, which the lint does not count"
)]
struct Label(u32);

fn repeated_items<Item: Clone + 'static>(
    item: Item,
    times: usize,
) -> Box<dyn Iterator<Item = Item>> {
    set_aside!();
    Box::new(std::iter::repeat_n(item, times))
}

fn never_returns(code: u32) -> ! {
    set_aside!();
    panic!("gave up at {code}")
}

/// A reading the program keeps, which the island measures and writes out.
struct Meter {
    reading: u32,
}

impl Meter {
    fn poured(&self, into: &mut dyn Write) -> fmt::Result {
        set_aside!();
        write!(into, "[{}]", self.reading)
    }
}

trait Metered {
    fn reading(&self) -> u32;

    fn provided(&self) -> u32 {
        set_aside!();
        self.reading() * 2
    }
}

/// Twice the reading, through the provided method generic code calls.
fn provided_of<M: Metered>(meter: &M) -> u32 {
    meter.provided()
}

impl Metered for Meter {
    fn reading(&self) -> u32 {
        self.reading
    }
}

pub struct Wrapper<T>(pub T);

pub struct Inner;

impl Wrapper<self::Inner> {
    fn width() -> u32 {
        set_aside!();
        7
    }
}

// An impl a macro writes is named by the path rustc gives its type, which here passes through
// a module its own module cannot name.
mod gauges {
    mod inner {
        pub struct Gauge;
    }

    pub use inner::Gauge;
}

macro_rules! gauged {
    () => {
        impl gauges::Gauge {
            fn from_a_macro() -> u32 {
                set_aside!();
                9
            }
        }
    };
}

gauged!();

/// Reports a panic where it is called from, which is the program's code.
#[track_caller]
fn checked_width(width: u32) -> u32 {
    set_aside!();
    assert!(width < 100, "too wide: {width}");
    width
}

/// Read through raw pointers as the crate is compiled: the program has the values rustc
/// evaluated, whatever their initializers need.
pub static WIDTH: usize = std::ptr::null::<u8>().wrapping_add(0).is_null() as usize;

pub struct Reading {
    width: usize,
    label: &'static str,
    marks: &'static [u16],
    found: Option<char>,
    pair: (bool, i8),
    apply: fn(u32) -> u32,
}

const READING: Reading = Reading {
    width: if std::ptr::null::<u32>().wrapping_add(3).is_null() {
        0
    } else {
        12
    },
    label: "rows",
    marks: &[1, 2, 3],
    found: Some('x'),
    pair: (std::ptr::null::<u8>().is_null(), -4),
    apply: doubled,
};

static READ: &Reading = &READING;

pub fn main() {
    println!(
        "{} {}",
        generic_over_a_constant::<3>(2),
        generic_over_a_constant::<0>(2)
    );
    let added = 10;
    struct Local(usize);
    impl Measured for Local {
        fn measure(&self) -> usize {
            self.0 + 1
        }
    }
    println!(
        "{} {} {} {}",
        repeated_over::<3, _>(|value| value + added),
        repeated_over::<2, _>(|value| value * added),
        measured_over::<4, _>(&Local(2)),
        measured_over::<1, _>(&Local(5))
    );
    let mut context = Context::from_waker(Waker::noop());
    match pin!(asynchronous(41)).as_mut().poll(&mut context) {
        Poll::Ready(value) => println!("ready {value}"),
        Poll::Pending => println!("pending"),
    }
    let object: Pin<Box<dyn Future<Output = Box<dyn Debug>>>> =
        Box::pin(async { Box::new(12345_u32) as Box<dyn Debug> });
    match pin!(awaits_an_object(object)).as_mut().poll(&mut context) {
        Poll::Ready(length) => println!("ready {length}"),
        Poll::Pending => println!("pending"),
    }
    match pin!(applied_later(doubled, 20)).as_mut().poll(&mut context) {
        Poll::Ready(value) => println!("ready later {value}"),
        Poll::Pending => println!("pending later"),
    }
    println!("{}", takes_a_function(doubled));
    let offsets: Vec<fn(u32) -> u32> = vec![
        offset::<0>,
        offset::<1>,
        offset::<2>,
        offset::<3>,
        offset::<4>,
        offset::<5>,
        offset::<6>,
        offset::<7>,
        offset::<8>,
        offset::<9>,
        offset::<10>,
        offset::<11>,
        offset::<12>,
        offset::<13>,
        offset::<14>,
        offset::<15>,
        offset::<16>,
        offset::<17>,
        offset::<18>,
        offset::<19>,
        offset::<20>,
        offset::<21>,
        offset::<22>,
        offset::<23>,
        offset::<24>,
        offset::<25>,
        offset::<26>,
        offset::<27>,
        offset::<28>,
        offset::<29>,
        offset::<30>,
        offset::<31>,
        offset::<32>,
        offset::<33>,
        offset::<34>,
        offset::<35>,
        offset::<36>,
        offset::<37>,
        offset::<38>,
        offset::<39>,
        offset::<40>,
        offset::<41>,
        offset::<42>,
        offset::<43>,
        offset::<44>,
        offset::<45>,
        offset::<46>,
        offset::<47>,
        offset::<48>,
        offset::<49>,
        offset::<50>,
        offset::<51>,
        offset::<52>,
        offset::<53>,
        offset::<54>,
        offset::<55>,
        offset::<56>,
        offset::<57>,
        offset::<58>,
        offset::<59>,
        offset::<60>,
        offset::<61>,
        offset::<62>,
        offset::<63>,
        offset::<64>,
        offset::<65>,
        offset::<66>,
        offset::<67>,
        offset::<68>,
        offset::<69>,
        offset::<70>,
        offset::<71>,
        offset::<72>,
        offset::<73>,
        offset::<74>,
        offset::<75>,
        offset::<76>,
        offset::<77>,
        offset::<78>,
        offset::<79>,
        offset::<80>,
        offset::<81>,
        offset::<82>,
        offset::<83>,
        offset::<84>,
        offset::<85>,
        offset::<86>,
        offset::<87>,
        offset::<88>,
        offset::<89>,
        offset::<90>,
        offset::<91>,
        offset::<92>,
        offset::<93>,
        offset::<94>,
        offset::<95>,
        offset::<96>,
        offset::<97>,
        offset::<98>,
        offset::<99>,
        offset::<100>,
        offset::<101>,
        offset::<102>,
        offset::<103>,
        offset::<104>,
        offset::<105>,
        offset::<106>,
        offset::<107>,
        offset::<108>,
        offset::<109>,
        offset::<110>,
        offset::<111>,
        offset::<112>,
        offset::<113>,
        offset::<114>,
        offset::<115>,
        offset::<116>,
        offset::<117>,
        offset::<118>,
        offset::<119>,
        offset::<120>,
        offset::<121>,
        offset::<122>,
        offset::<123>,
        offset::<124>,
        offset::<125>,
        offset::<126>,
        offset::<127>,
        offset::<128>,
        offset::<129>,
        offset::<130>,
        offset::<131>,
        offset::<132>,
        offset::<133>,
        offset::<134>,
        offset::<135>,
        offset::<136>,
        offset::<137>,
        offset::<138>,
        offset::<139>,
        offset::<140>,
        offset::<141>,
        offset::<142>,
        offset::<143>,
        offset::<144>,
        offset::<145>,
        offset::<146>,
        offset::<147>,
        offset::<148>,
        offset::<149>,
        offset::<150>,
        offset::<151>,
        offset::<152>,
        offset::<153>,
        offset::<154>,
        offset::<155>,
        offset::<156>,
        offset::<157>,
        offset::<158>,
        offset::<159>,
        offset::<160>,
        offset::<161>,
        offset::<162>,
        offset::<163>,
        offset::<164>,
        offset::<165>,
        offset::<166>,
        offset::<167>,
        offset::<168>,
        offset::<169>,
        offset::<170>,
        offset::<171>,
        offset::<172>,
        offset::<173>,
        offset::<174>,
        offset::<175>,
        offset::<176>,
        offset::<177>,
        offset::<178>,
        offset::<179>,
        offset::<180>,
        offset::<181>,
        offset::<182>,
        offset::<183>,
        offset::<184>,
        offset::<185>,
        offset::<186>,
        offset::<187>,
        offset::<188>,
        offset::<189>,
        offset::<190>,
        offset::<191>,
        offset::<192>,
        offset::<193>,
        offset::<194>,
        offset::<195>,
        offset::<196>,
        offset::<197>,
        offset::<198>,
        offset::<199>,
        offset::<200>,
        offset::<201>,
        offset::<202>,
        offset::<203>,
        offset::<204>,
        offset::<205>,
        offset::<206>,
        offset::<207>,
        offset::<208>,
        offset::<209>,
        offset::<210>,
        offset::<211>,
        offset::<212>,
        offset::<213>,
        offset::<214>,
        offset::<215>,
        offset::<216>,
        offset::<217>,
        offset::<218>,
        offset::<219>,
        offset::<220>,
        offset::<221>,
        offset::<222>,
        offset::<223>,
        offset::<224>,
        offset::<225>,
        offset::<226>,
        offset::<227>,
        offset::<228>,
        offset::<229>,
        offset::<230>,
        offset::<231>,
        offset::<232>,
        offset::<233>,
        offset::<234>,
        offset::<235>,
        offset::<236>,
        offset::<237>,
        offset::<238>,
        offset::<239>,
        offset::<240>,
        offset::<241>,
        offset::<242>,
        offset::<243>,
        offset::<244>,
        offset::<245>,
        offset::<246>,
        offset::<247>,
        offset::<248>,
        offset::<249>,
        offset::<250>,
        offset::<251>,
        offset::<252>,
        offset::<253>,
        offset::<254>,
        offset::<255>,
        offset::<256>,
        offset::<257>,
        offset::<258>,
        offset::<259>,
        offset::<260>,
        offset::<261>,
        offset::<262>,
        offset::<263>,
        offset::<264>,
        offset::<265>,
        offset::<266>,
        offset::<267>,
        offset::<268>,
        offset::<269>,
        offset::<270>,
        offset::<271>,
        offset::<272>,
        offset::<273>,
        offset::<274>,
        offset::<275>,
        offset::<276>,
        offset::<277>,
        offset::<278>,
        offset::<279>,
        offset::<280>,
        offset::<281>,
        offset::<282>,
        offset::<283>,
        offset::<284>,
        offset::<285>,
        offset::<286>,
        offset::<287>,
        offset::<288>,
        offset::<289>,
        offset::<290>,
        offset::<291>,
        offset::<292>,
        offset::<293>,
        offset::<294>,
        offset::<295>,
        offset::<296>,
        offset::<297>,
        offset::<298>,
        offset::<299>,
    ];
    println!("{}", applies_each(offsets));
    println!("{} {}", PICKED(5), picked(doubled, offset::<3>, false)(5));
    let picker = Picker { takes_first: true };
    println!(
        "{} {}",
        PICKED_BY_METHOD(5),
        picker.pick((doubled, offset::<3>))(5)
    );
    println!(
        "{} {}",
        applied_twice(doubled, 3),
        picker.handed(offset::<3>)
    );
    let other = Picker { takes_first: false };
    println!(
        "{} {}",
        PICKED_BY_TRAIT(5),
        other.picked_by(doubled, offset::<3>)(5)
    );
    println!("{}", picked_opaquely(doubled)(21));
    let scaling = Scaling {
        scale: offset::<3>,
        label: Box::new(7_u8),
        count: 1,
    };
    println!("{}", scaled(scaling, 4));
    let changes = vec![Change::By(doubled), Change::Add { amount: 5 }, Change::Keep];
    println!("{}", changed(changes, 3));
    let made = made_scaling(2);
    println!("{:?} {}", made.label, (made.scale)(10) + made.count);
    let sealed = sealing::Sealed::new(offset::<3>, Box::new(9_u8), 4);
    println!("{}", sealed_scaled(sealed, 5));
    let made = made_sealed(6);
    println!("{} {}", made.shown(7), made.count);
    println!(
        "{} {}",
        takes_a_trait_object(&"text"),
        takes_a_trait_object(&[1, 2, 3])
    );
    let cell = Cell::new(10);
    println!("{} {}", takes_a_cell(&cell), cell.get());
    println!("{:?}", gives_a_boxed_object(5));
    let mut items = repeated_items(Label(8), 3);
    println!("{:?} {:?}", items.next(), items.size_hint());
    println!("{:?}", items.collect::<Vec<Label>>());
    let meter = Meter { reading: 6 };
    let mut written = String::from("meter ");
    println!("{:?} {written:?}", meter.poured(&mut written));
    println!("{} {}", meter.provided(), meter.reading());
    println!("{}", provided_of(&meter));
    println!(
        "{} {}",
        Wrapper::<Inner>::width(),
        gauges::Gauge::from_a_macro()
    );
    println!(
        "evaluated: {WIDTH} {} {} {:?} {:?} {:?} {} {}",
        READING.width,
        READING.label,
        READING.marks,
        READING.found,
        READING.pair,
        (READING.apply)(4),
        READ.label
    );
    println!("{}", checked_width(7));
}

pub fn panic_case_never_returns() {
    never_returns(3);
}

pub fn panic_case_tracked_caller() {
    checked_width(200);
}
