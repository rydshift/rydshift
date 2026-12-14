//! Covers: fixtures_islands::island_dependency, fixtures_islands::island_dependency_handles,
//! fixtures_islands::island_program, fixtures_islands::island_helpers,
//! fixtures_islands::island_no_std, fixtures_islands::runtime_kernels.
//! What an island is compiled from: a dependency's island functions, reached from translated
//! code and from this crate's island functions, with one copy of their statics, those of one
//! without the standard library, one of which links `proc_macro`, and its generic
//! ones, which this crate's functions that name them instantiate as its exports; a dependency's
//! types whose values stay in the program's island, one of whose public fields this crate's own
//! island code reads, builds and matches, from a generic function taken as a value too, a generic method of its impl for one, called here or
//! through generic code that requires the trait, a type of it that holds one, and its impl of a
//! trait for text that gives a kept value borrowing the text, and a list only it can build,
//! generic over what it holds, lent with such values in it, and a failure boxing one, generic over
//! its style by a marker alone, lent to its style's island function; text compared with text in
//! translated code beside impls only an island runs that compare it with other types; a function of a dependency that cannot
//! be translated, which sets what calls it aside; a dependency nothing is written into, compiled
//! as cargo asks, whose generic code holds only where traits are proved as stable Rust does; a
//! library's island state its binaries share
//! (`tickets`); what only island code names (raw pointers, a generic reader, a constant and a
//! static sized by layouts, and a routine kept as a raw pointer in a static declared, with the
//! aliases that name it, in a function's body), which needs no export of its own; and the float functions the
//! runtime runs on Rust's own code compiled to WebAssembly, at the edges and between them,
//! written to five digits as the host's math library can differ in the last.

use crate::aside::set_aside;
use fixtures_islands_dependency::{
    Parcel, allocated_bits, allocator, checksum, label, stamped, summed, tally, update,
};
use fixtures_islands_handle_dependency::{
    Bag, Failure, IslandValue, Lettered, Listed, Marked, Plain, Sack, Style, fill, first_letter,
};
use fixtures_islands_no_std_dependency::{inside_macro, weigh};
use fixtures_islands_plain_dependency::shared_total;
use std::cell::RefCell;
use std::fmt::Display;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicPtr, AtomicU32, Ordering};

/// Compares text with the dependency's list through the impl only an island runs.
fn as_long(text: &str, listed: &Listed<IslandValue, Bag>) -> bool {
    text == *listed
}

/// A value text is compared with in the island.
struct Tagged<T>(T);

impl<T: Display> PartialEq<Tagged<T>> for &str {
    fn eq(&self, tagged: &Tagged<T>) -> bool {
        set_aside!();
        *self == tagged.0.to_string()
    }
}

fn tags(text: &str, tag: u8) -> bool {
    text == Tagged(tag)
}

/// Looks for text among texts, which asks of `&str` only its comparison with itself: the impls
/// that compare it with what is above are the island's, and this is not. What it takes crosses to
/// no island.
fn known(texts: &RefCell<Vec<&'static str>>, text: &'static str) -> bool {
    texts.borrow().contains(&text)
}

static KNOWN: fn(&RefCell<Vec<&'static str>>, &'static str) -> bool = known;

/// The labels and totals of a list only the dependency can build, generic over what it lists,
/// lent to this crate's island: a copy of each value the list holds, read where the island keeps
/// it, and let go of without a destructor once the call is over.
fn listing(listed: &Listed<IslandValue, Bag>) -> String {
    set_aside!();
    let labels: Vec<&str> = listed.values().map(IslandValue::label).collect();
    let totals: Vec<u32> = listed.separators().map(Bag::total).collect();
    format!("{labels:?} {totals:?}")
}

/// Tallies in the island, through the dependency's own function there.
fn tally_inside(value: u32) -> u32 {
    set_aside!();
    tally(value)
}

/// Instantiates the dependency's generic sum at bytes, in this crate's island.
fn summed_bytes(values: &[u8]) -> u64 {
    summed(values)
}

/// And at wider values.
fn summed_words(values: &[u32]) -> u64 {
    summed(values)
}

/// Calls, in this crate's island, what borrows for as long as the program runs.
fn stamp() -> usize {
    stamped("stamp")
}

/// Calls what the dependency could not translate, which this crate's island calls as it is.
fn allocated_by(word: &str) -> String {
    allocator(word)
}

/// Calls generic code of the dependency that makes a function a value and fails with what it
/// calls: the instance runs in the island, and nothing translated holds its values.
fn allocated_width() -> String {
    allocated_bits::<u16>()
}

/// Totals through a dependency nothing is written into, which this crate's island compiles as
/// cargo asks: its generic code holds only where traits are proved as stable Rust proves them.
fn plain_total(values: Vec<u32>) -> u32 {
    set_aside!();
    shared_total(values)
}

/// Instantiates the dependency's generic method of its own type, in this crate's island.
fn weighed_in(parcel: &Parcel) -> String {
    parcel.weighed("kg")
}

/// Builds a value the dependency's island keeps, from this crate's own island code.
fn marked(label: &str, count: u32) -> Marked {
    Marked {
        pointer: NonNull::dangling(),
        label: label.to_owned(),
        count,
    }
}

/// Reads and changes its fields, in this crate's island.
fn marked_label(marked: &mut Marked) -> String {
    marked.count += 1;
    format!("{} {}", marked.label, marked.count)
}

/// Matches it, in this crate's island.
fn counted(marked: &Marked) -> bool {
    let Marked { pointer, count, .. } = marked;
    *pointer == NonNull::dangling() && *count > 2
}

/// Generic, and taken as a value: an island function, its type parameter standing for the
/// program's value by a proxy, reading the fields in this crate's island.
fn suffixed<T: Display>(marked: &Marked, suffix: T) -> String {
    format!("{}{suffix}", marked.label)
}

/// Extends a bag through the dependency's generic method, in this crate's island.
fn extended() -> u32 {
    let mut bag = Bag::new();
    bag.extend([4, 5]);
    bag.total()
}

/// Fills one through generic code that reaches the method by the trait, in the island too.
fn filled() -> u32 {
    let mut bag = Bag::new();
    fill(&mut bag, 3);
    bag.total()
}

/// Builds what holds a bag, in this crate's island.
fn sack(label: &str) -> Sack {
    Sack {
        label: label.to_owned(),
        bag: Bag::new(),
    }
}

/// Reads it where the island keeps it.
fn sacked(sack: &Sack) -> String {
    format!("{} holds {}", sack.label, sack.bag.total())
}

/// Counts letters through the dependency's impl of its trait for text, in this crate's island.
fn letter_count(text: &str) -> usize {
    text.letters().count()
}

/// Reaches that impl through generic code that requires the trait of text, in the island too.
fn initial(text: &str) -> Option<char> {
    first_letter(text)
}

fn moved(value: IslandValue) -> IslandValue {
    println!("moving value");
    value
}

/// The next ticket to hand out, which only island code reads.
static TICKETS: AtomicU32 = AtomicU32::new(0);

pub fn next_ticket() -> u32 {
    let _ = std::mem::size_of::<u32>();
    TICKETS.fetch_add(1, Ordering::Relaxed)
}

pub fn tickets_handed_out() -> u32 {
    let _ = std::mem::size_of::<u32>();
    TICKETS.load(Ordering::Relaxed)
}

/// How many bytes a word is, asked of a layout.
const WORD: usize = std::mem::size_of::<u64>();

/// A table as long as a layout says.
static TABLE: [u8; std::mem::size_of::<u32>()] = [10, 20, 30, 40];

struct Bytes(Vec<u8>);

impl Bytes {
    /// Gives a raw pointer, which only island code can take.
    fn start(&self) -> *const u8 {
        self.0.as_ptr()
    }
}

/// Reads through a raw pointer, which nothing translated could hand it.
///
/// # Safety
///
/// `pointer` must be to at least `offset + 1` bytes.
unsafe fn read(pointer: *const u8, offset: usize) -> u8 {
    // SAFETY: the caller says the byte is there.
    unsafe { pointer.add(offset).read() }
}

/// Reads any plain value from bytes.
///
/// # Safety
///
/// `pointer` must be to as many bytes as a `Value` is.
unsafe fn read_as<Value: Copy>(pointer: *const u8) -> Value {
    // SAFETY: the caller says the bytes are there, and any bytes are a `Value`.
    unsafe { pointer.cast::<Value>().read_unaligned() }
}

fn total(pointer: *const u8, length: usize) -> u32 {
    // SAFETY: every caller hands a pointer to `length` bytes.
    (0..length)
        .map(|offset| u32::from(unsafe { read(pointer, offset) }))
        .sum()
}

fn sum(bytes: &Bytes) -> u32 {
    total(bytes.start(), bytes.0.len())
}

fn first_word(bytes: &[u8]) -> u64 {
    if bytes.len() < WORD {
        return 0;
    }
    // SAFETY: the slice is at least a word long.
    unsafe { read_as::<u64>(bytes.as_ptr()) }
}

fn first_half(bytes: &[u8]) -> u16 {
    if bytes.len() < 2 {
        return 0;
    }
    // SAFETY: the slice is at least two bytes long.
    unsafe { read_as::<u16>(bytes.as_ptr()) }
}

fn table_sum(scale: u32) -> u32 {
    total(TABLE.as_ptr(), TABLE.len()) * scale + WORD as u32
}

/// Finds a byte through a routine chosen once and kept as a raw pointer, as a crate that picks
/// its fastest routine does: the aliases and the static it declares in its body name raw
/// pointers, and are the island's with it.
fn position(needle: u8, haystack: &[u8]) -> Option<usize> {
    type Erased = *mut ();
    type Found = fn(u8, &[u8]) -> Option<usize>;
    static CHOSEN: AtomicPtr<()> = AtomicPtr::new(std::ptr::null_mut());

    fn scan(needle: u8, haystack: &[u8]) -> Option<usize> {
        haystack.iter().position(|byte| *byte == needle)
    }

    let mut chosen = CHOSEN.load(Ordering::Relaxed);
    if chosen.is_null() {
        chosen = scan as Found as Erased;
        CHOSEN.store(chosen, Ordering::Relaxed);
    }
    // SAFETY: the static only ever holds `scan`, a `Found`.
    let found = unsafe { std::mem::transmute::<Erased, Found>(chosen) };
    found(needle, haystack)
}

/// A float function of one `f32`, named as Rust names it.
type Unary = (&'static str, fn(f32) -> f32);

fn shown<T: std::fmt::LowerExp>(values: impl Iterator<Item = T>) -> String {
    values
        .map(|value| format!("{value:.4e}"))
        .collect::<Vec<String>>()
        .join(" ")
}

fn kernels() {
    let mut values = vec![
        0.0,
        -0.0,
        1.0,
        -1.0,
        0.5,
        2.0,
        10.0,
        -10.0,
        100.0,
        1e-7,
        1e-40,
        1e30,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
    ];
    values.extend((0..41_u8).map(|step| (f32::from(step) - 20.0) / 3.7));
    let unary: [Unary; 12] = [
        ("acos", f32::acos),
        ("atan", f32::atan),
        ("sinh", f32::sinh),
        ("cosh", f32::cosh),
        ("tanh", f32::tanh),
        ("asinh", f32::asinh),
        ("atanh", f32::atanh),
        ("exp", f32::exp),
        ("exp_m1", f32::exp_m1),
        ("ln_1p", f32::ln_1p),
        ("log2", f32::log2),
        ("log10", f32::log10),
    ];
    for (name, function) in unary {
        println!(
            "{name} {}",
            shown(values.iter().map(|value| function(*value)))
        );
    }
    let pairs: Vec<(f32, f32)> = values
        .iter()
        .step_by(5)
        .flat_map(|value| values.iter().step_by(7).map(|other| (*value, *other)))
        .collect();
    println!(
        "atan2 {}",
        shown(pairs.iter().map(|(value, other)| value.atan2(*other)))
    );
    println!(
        "log {}",
        shown(pairs.iter().map(|(value, other)| value.log(*other)))
    );
    println!(
        "powf {}",
        shown(pairs.iter().map(|(value, other)| value.powf(*other)))
    );
    let wide: Vec<f64> = values
        .iter()
        .map(|value| f64::from(*value) * 1.75)
        .collect();
    println!("exp2 {}", shown(wide.iter().map(|value| value.exp2())));
    println!(
        "mul_add {}",
        shown(
            wide.iter()
                .step_by(3)
                .map(|value| value.mul_add(1.0 / 3.0, -0.1))
        )
    );
    let tanh: fn(f32) -> f32 = f32::tanh;
    println!("{}", shown([0.25_f32, 3.0].map(tanh).into_iter()));
}

pub fn main() {
    println!(
        "{} {} {} {}",
        checksum(b"hello"),
        label(tally(2)),
        label(tally_inside(3)),
        label(tally(4))
    );
    let parcel = update(Parcel {
        count: 4,
        label: String::from("parcel"),
    });
    println!("{} {}", parcel.count, parcel.label);
    println!("{} {}", summed_bytes(b"sum"), summed_words(&[u32::MAX, 1]));
    println!("{} {} {}", weigh(b"island"), weigh(&[]), inside_macro());
    println!("{} {}", weighed_in(&parcel), stamp());
    println!("{}", allocated_by("named"));
    println!("{}", allocated_width());
    println!("{}", plain_total(vec![1, 2, 3]));
    let mut first = IslandValue::new("first");
    first.rename("renamed");
    let second = moved(first);
    println!("moved {}", second.label());
    drop(second);
    let last = IslandValue::new("last");
    println!("leaving {}", last.label());
    let mut mark = marked("mark", 2);
    println!("{} {}", marked_label(&mut mark), counted(&mark));
    let suffix: fn(&Marked, u8) -> String = suffixed;
    println!("{} {}", suffix(&mark, 1), suffixed(&mark, "!"));
    println!("{} {}", extended(), filled());
    let held = sack("sack");
    println!("{}", sacked(&held));
    println!(
        "{} {:?} {:?}",
        letter_count("héllo"),
        initial("ünder"),
        initial("")
    );
    let mut listed = Listed::new();
    listed.push(IslandValue::new("one"), Bag::new());
    let mut filled_bag = Bag::new();
    fill(&mut filled_bag, 4);
    listed.push(IslandValue::new("two"), filled_bag);
    listed.push(IslandValue::new("three"), Bag::new());
    println!("{}", listing(&listed));
    println!("{}", listing(&Listed::new()));
    println!("{} {}", as_long("abc", &listed), as_long("ab", &listed));
    println!("{} {}", tags("7", 7), tags("8", 7));
    let texts = RefCell::new(vec!["one", "two"]);
    println!("{} {}", KNOWN(&texts, "two"), KNOWN(&texts, "three"));
    let failure: Failure = Failure::new("no input");
    println!("{} / {}", Plain::show(&failure), failure.shown());
    println!("{}", Failure::<Plain>::new("7").shown());
    let (ticket, another) = (next_ticket(), next_ticket());
    println!(
        "tickets: {ticket} {another}, {} handed out",
        tickets_handed_out()
    );
    println!(
        "{} {} {} {} {} {}",
        sum(&Bytes(vec![1, 2, 3, 250])),
        first_word(&[1, 0, 0, 0, 0, 0, 0, 128, 9]),
        first_word(&[1, 2, 3]),
        first_half(&[1, 2, 3]),
        first_half(&[9]),
        table_sum(2)
    );
    println!(
        "{:?} {:?} {:?}",
        position(b'c', b"abcd"),
        position(b'z', b"abcd"),
        position(b'a', b"abcd")
    );
    kernels();
}
