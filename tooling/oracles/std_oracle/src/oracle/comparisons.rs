//! The comparison every element of a case answers with, and what the case saw of them: how
//! many there were, and a hash of who was compared with whom, in order.

use std::cell::Cell;
use std::cmp::Ordering;

/// How a case's comparisons answer.
#[derive(Clone, Copy)]
pub enum Mode {
    /// By the keys, a total order.
    Keys,
    /// From a generator seeded with the value, whatever the keys: no order at all.
    Random(u32),
    /// By the keys, until the call of this number (from one), which panics.
    PanicAt(u64),
}

impl Mode {
    pub fn label(self) -> String {
        match self {
            Mode::Keys => "keys".to_owned(),
            Mode::Random(seed) => format!("random:{seed}"),
            Mode::PanicAt(call) => format!("panic:{call}"),
        }
    }
}

const FNV_OFFSET: u32 = 0x811c_9dc5;
const FNV_PRIME: u32 = 0x0100_0193;
/// What a call of a function a case hands, a key function or a predicate, is logged with in
/// place of a second element.
pub const KEY_CALL: u32 = u32::MAX;
/// What a drop is logged with.
pub const KEY_DROP: u32 = u32::MAX - 1;

thread_local! {
    static MODE: Cell<Mode> = const { Cell::new(Mode::Keys) };
    static STATE: Cell<u32> = const { Cell::new(1) };
    static CALLS: Cell<u64> = const { Cell::new(0) };
    static HASH: Cell<u32> = const { Cell::new(FNV_OFFSET) };
}

/// Starts a case.
pub fn start(mode: Mode) {
    MODE.set(mode);
    STATE.set(match mode {
        Mode::Random(seed) => seed,
        Mode::Keys | Mode::PanicAt(_) => 1,
    });
    CALLS.set(0);
    HASH.set(FNV_OFFSET);
}

/// How many comparisons the case made, and the hash of what it logged.
pub fn seen() -> (u64, u32) {
    (CALLS.get(), HASH.get())
}

pub fn log(value: u32) {
    HASH.set((HASH.get() ^ value).wrapping_mul(FNV_PRIME));
}

/// `xorshift32`, which the replay runs the same.
fn random() -> u32 {
    let mut state = STATE.get();
    state ^= state << 13;
    state ^= state >> 17;
    state ^= state << 5;
    STATE.set(state);
    state
}

/// A comparison of `left` with `right`, as the mode answers it.
pub fn compare(left: (u32, u32), right: (u32, u32)) -> Ordering {
    let calls = CALLS.get().saturating_add(1);
    CALLS.set(calls);
    log(left.1);
    log(right.1);
    match MODE.get() {
        Mode::Keys => left.0.cmp(&right.0),
        Mode::Random(_) => match random() % 3 {
            0 => Ordering::Less,
            1 => Ordering::Equal,
            _ => Ordering::Greater,
        },
        Mode::PanicAt(call) => {
            if call == calls {
                // Unwinds as a panic does, which is what the case tests.
                std::panic::resume_unwind(Box::new("comparator panic"));
            }
            left.0.cmp(&right.0)
        }
    }
}
