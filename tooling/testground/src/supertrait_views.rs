//! Covers: fixtures::std_supertrait_objects.
//! Trait objects of traits whose supertraits are the standard library's: formatting by each
//! specifier, comparison, `to_string`, views, dereferences, `fmt::Write`, `io::Write`,
//! `io::BufRead` and the `io::Read` it stands on, `io::Seek` and `Hasher`. Each is called through
//! the object, handed to generic code bound by the supertrait, and upcast to the supertrait's own
//! object where Rust has one; a `dyn Hasher` and a `dyn Termination` are handed to generic code
//! too.

use std::borrow::{Borrow, BorrowMut};
use std::collections::hash_map::DefaultHasher;
use std::fmt::{self, Binary, Display, LowerExp, LowerHex, Octal, UpperExp, UpperHex};
use std::hash::{Hash, Hasher};
use std::io::{self, BufRead, Read, Seek, SeekFrom};
use std::ops::{Deref, DerefMut};
use std::process::Termination;

/// What writes itself in every base.
trait Hexed: LowerHex + UpperHex + Octal + Binary {}

impl Hexed for u16 {}

/// What writes itself in every base, through what it stands on.
trait Wide: Hexed {}

impl Wide for u16 {}

/// What writes itself in both exponent forms.
trait Scientific: LowerExp + UpperExp {}

impl Scientific for f64 {}

/// What writes where it points.
trait Pointed: fmt::Pointer {}

/// A place that writes its own name where `{:p}` asks where it is, as the standard library's
/// impls would write an address, which changes from run to run.
struct Spot(u8);

impl fmt::Pointer for Spot {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "spot {}", self.0)
    }
}

impl Pointed for Spot {}

/// What `value` writes by its `Pointer`, which no `{:p}` reaches unsized.
struct Shown<'a, T: ?Sized>(&'a T);

impl<T: fmt::Pointer + ?Sized> Display for Shown<'_, T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Pointer::fmt(self.0, formatter)
    }
}

fn pointed_at<T: fmt::Pointer + ?Sized>(value: &T) -> String {
    Shown(value).to_string()
}

fn hex<T: LowerHex + ?Sized>(value: &T) -> String {
    format!("{value:#06x}")
}

fn formatting() {
    let hexed: &dyn Hexed = &255_u16;
    println!("{hexed:x} {hexed:X} {hexed:o} {hexed:b} {hexed:#x}");
    println!("{}", hex(hexed));
    let lower: &dyn LowerHex = hexed;
    println!("{lower:x}");
    let boxed: Box<dyn Hexed> = Box::new(4096_u16);
    let upper: Box<dyn UpperHex> = boxed;
    println!("{:X}", &*upper);
    let wide: &dyn Wide = &10_u16;
    println!("{wide:x} {wide:b} {}", hex(wide));
    let scientific: &dyn Scientific = &1500.0_f64;
    println!("{scientific:e} {scientific:E}");
    let pointed: &dyn Pointed = &Spot(3);
    println!("{:p} {}", Spot(2), pointed_at(pointed));
    let pointer: Box<dyn fmt::Pointer> = Box::new(Spot(4));
    let upcast: &dyn fmt::Pointer = pointed;
    println!("{} {}", pointed_at(&*pointer), pointed_at(upcast));
}

/// What compares with a byte and gives its own.
trait Matched: PartialEq<u8> {
    fn base(&self) -> u8;
}

impl Matched for u8 {
    fn base(&self) -> u8 {
        *self
    }
}

fn same<T: PartialEq<u8> + ?Sized>(value: &T, other: u8) -> bool {
    *value == other
}

/// What writes itself, and so is a string.
trait Labeled: Display {}

impl Labeled for char {}

/// What is a string, as its own trait says.
trait Stringy: ToString {}

impl Stringy for i32 {}

fn stringed<T: ToString + ?Sized>(value: &T) -> String {
    value.to_string()
}

fn comparisons() {
    let matched: &dyn Matched = &5_u8;
    println!("{} {} {}", *matched == 5, *matched != 5, matched.base());
    println!("{} {}", same(matched, 5), same(matched, 6));
    let equal: &dyn PartialEq<u8> = matched;
    println!("{}", *equal == 4);
    let labeled: &dyn Labeled = &'x';
    let label = labeled.to_string();
    println!("{label} {}", stringed(labeled));
    let stringy: &dyn Stringy = &-12_i32;
    let text = stringy.to_string();
    println!("{text} {}", stringed(stringy));
}

/// What is text by its own view.
trait Named: AsRef<str> {}

impl Named for String {}

/// What lends a byte it keeps.
trait Kept: Borrow<u8> {}

impl Kept for u8 {}

/// What lends its bytes to be changed.
trait Buffer: AsMut<[u8]> {}

impl Buffer for Vec<u8> {}

/// What lends a byte to be changed.
trait Slot: BorrowMut<u8> {}

impl Slot for u8 {}

fn length<T: AsRef<str> + ?Sized>(value: &T) -> usize {
    value.as_ref().len()
}

fn bumped<T: BorrowMut<u8> + ?Sized>(value: &mut T) -> u8 {
    *BorrowMut::<u8>::borrow_mut(value) += 1;
    *Borrow::<u8>::borrow(value)
}

fn views() {
    let name = String::from("named");
    let named: &dyn Named = &name;
    println!("{} {}", named.as_ref(), length(named));
    let as_text: &dyn AsRef<str> = named;
    println!("{}", as_text.as_ref());
    let kept: &dyn Kept = &9_u8;
    let borrowed: &u8 = Borrow::<u8>::borrow(kept);
    println!("{borrowed}");
    let mut bytes = vec![1_u8, 2, 3];
    let buffer: &mut dyn Buffer = &mut bytes;
    if let Some(first) = buffer.as_mut().first_mut() {
        *first = 7;
    }
    println!("{bytes:?}");
    let mut byte = 4_u8;
    let slot: &mut dyn Slot = &mut byte;
    *BorrowMut::<u8>::borrow_mut(slot) += 2;
    println!("{}", bumped(slot));
    println!("{byte}");
}

/// What points at a number.
trait Handle: Deref<Target = u16> {}

impl Handle for Box<u16> {}

/// What points at a number it lends to be changed.
trait HandleMut: DerefMut<Target = u16> {}

impl HandleMut for Box<u16> {}

fn pointee<T: Deref<Target = u16> + ?Sized>(value: &T) -> u16 {
    **value
}

fn dereferences() {
    let held = Box::new(7_u16);
    let handle: &dyn Handle = &held;
    println!("{} {}", **handle, pointee(handle));
    let mut lent = Box::new(20_u16);
    let handle_mut: &mut dyn HandleMut = &mut lent;
    **handle_mut += 5;
    println!("{} {}", **handle_mut, pointee(handle_mut));
    println!("{lent}");
}

/// What text is written to, which counts what it holds.
trait Sink: fmt::Write {
    fn count(&self) -> usize;
}

impl Sink for String {
    fn count(&self) -> usize {
        self.len()
    }
}

fn filled<W: fmt::Write + ?Sized>(writer: &mut W) -> fmt::Result {
    writer.write_str("[")?;
    writer.write_char('-')?;
    write!(writer, "{}]", 3)
}

/// What bytes are written to.
trait Out: io::Write {}

impl Out for Vec<u8> {}

fn emitted<W: io::Write + ?Sized>(writer: &mut W) -> io::Result<()> {
    writer.write_all(b"cd")?;
    writer.flush()
}

fn writers() {
    let mut text = String::new();
    let sink: &mut dyn Sink = &mut text;
    println!("{:?} {}", write!(sink, "a{}", 1), sink.count());
    println!("{:?}", filled(sink));
    let upcast: &mut dyn fmt::Write = sink;
    println!("{:?}", upcast.write_str("!"));
    println!("{text}");
    let mut bytes = Vec::new();
    let out: &mut dyn Out = &mut bytes;
    println!("{:?}", out.write_all(b"ab").is_ok());
    println!("{:?}", emitted(out).is_ok());
    println!("{bytes:?}");
}

/// What lines are read from.
trait Lines: BufRead {}

impl Lines for io::Cursor<Vec<u8>> {}

/// What is read from a position it moves to.
trait Seeker: Seek + Read {}

impl Seeker for io::Cursor<Vec<u8>> {}

fn first_line<R: BufRead + ?Sized>(reader: &mut R) -> String {
    let mut line = String::new();
    match reader.read_line(&mut line) {
        Ok(count) => format!("{count} {line:?}"),
        Err(error) => format!("{error}"),
    }
}

fn read_some<R: Read + ?Sized>(reader: &mut R) -> String {
    let mut buffer = [0_u8; 2];
    match reader.read(&mut buffer) {
        Ok(count) => format!("{count} {buffer:?}"),
        Err(error) => format!("{error}"),
    }
}

fn positioned<S: Seek + ?Sized>(stream: &mut S) -> String {
    format!("{:?}", stream.seek(SeekFrom::End(-1)).ok())
}

fn readers() {
    let mut cursor = io::Cursor::new(b"one\ntwo\nthree".to_vec());
    let lines: &mut dyn Lines = &mut cursor;
    println!("{}", first_line(lines));
    println!("{}", read_some(lines));
    let mut rest = String::new();
    println!("{:?} {rest:?}", lines.read_line(&mut rest).ok());
    let mut seekable = io::Cursor::new(vec![5_u8, 6, 7, 8]);
    let seeker: &mut dyn Seeker = &mut seekable;
    println!("{:?}", seeker.seek(SeekFrom::Start(1)).ok());
    println!("{}", read_some(seeker));
    println!("{} {:?}", positioned(seeker), seeker.stream_position().ok());
}

/// What mixes what is hashed into it.
trait Mixer: Hasher {}

impl Mixer for DefaultHasher {}

fn mixed<H: Hasher + ?Sized>(hasher: &mut H) -> u64 {
    hasher.write_u8(1);
    hasher.write(&[2, 3]);
    hasher.finish()
}

fn reported<T: Termination + ?Sized>(value: &T) -> usize {
    std::mem::size_of_val(value)
}

fn hashers() {
    let mut hasher = DefaultHasher::new();
    let mut mixer: &mut dyn Mixer = &mut hasher;
    7_u32.hash(&mut mixer);
    println!("{}", mixed(mixer));
    let mut plain = DefaultHasher::new();
    let object: &mut dyn Hasher = &mut plain;
    println!("{}", mixed(object));
    let reporting: &dyn Termination = &();
    println!("{}", reported(reporting));
}

pub fn main() {
    formatting();
    comparisons();
    views();
    dereferences();
    writers();
    readers();
    hashers();
}
