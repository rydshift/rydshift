//! What only island code names needs no export of its own: it is compiled into the island
//! with everything else, whatever it takes and gives. Here that is a function of raw
//! pointers, a generic one, a method that gives one back, a constant and a static, and the
//! aliases and the static a function declares in its body to keep a routine as a raw pointer.

use std::sync::atomic::{AtomicPtr, Ordering};

/// How many bytes a word is, asked of a layout.
const WORD: usize = std::mem::size_of::<u64>();

/// A table as long as a layout says.
static TABLE: [u8; std::mem::size_of::<u32>()] = [10, 20, 30, 40];

struct Bytes(Vec<u8>);

impl Bytes {
    /// Translated.
    fn len(&self) -> u32 {
        self.0.len() as u32
    }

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

/// Calls another helper, as far from anything translated as it.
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

pub fn main() {
    let bytes = Bytes(vec![1, 2, 3, 250]);
    println!("sum: {} of {}", sum(&bytes), bytes.len());
    println!(
        "first word: {} {}",
        first_word(&[1, 0, 0, 0, 0, 0, 0, 128, 9]),
        first_word(&[1, 2, 3])
    );
    println!(
        "first half: {} {}",
        first_half(&[1, 2, 3]),
        first_half(&[9])
    );
    println!("table sum: {}", table_sum(2));
    println!(
        "position: {:?} {:?} {:?}",
        position(b'c', b"abcd"),
        position(b'z', b"abcd"),
        position(b'a', b"abcd")
    );
}
