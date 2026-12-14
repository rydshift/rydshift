//! The values the library's sites clone and compare: each tracked method trips when the case arms
//! its number, so the panic reports where the library called it.
use std::cmp::Ordering;
use std::io;
use std::process::Stdio;
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering as AtomicOrdering};

static PANIC_METHOD: AtomicU8 = AtomicU8::new(0);
static PANIC_AT: AtomicUsize = AtomicUsize::new(1);
static CALLS: AtomicUsize = AtomicUsize::new(0);

/// The methods of `PartialOrd` with defaults that a probe overrides, each tripping on its number.
macro_rules! tripping_order {
    () => {
        #[track_caller]
        fn lt(&self, other: &Self) -> bool {
            trip(4);
            self.0 < other.0
        }

        #[track_caller]
        fn le(&self, other: &Self) -> bool {
            trip(5);
            self.0 <= other.0
        }

        #[track_caller]
        fn gt(&self, other: &Self) -> bool {
            trip(6);
            self.0 > other.0
        }

        #[track_caller]
        fn ge(&self, other: &Self) -> bool {
            trip(7);
            self.0 >= other.0
        }
    };
}

/// A value whose clone and comparisons trip, `Ord` as keys, bounds and clamps need.
pub(super) struct Probe(pub(super) i8);

impl Clone for Probe {
    #[track_caller]
    fn clone(&self) -> Self {
        trip(1);
        Self(self.0)
    }
}

impl PartialEq for Probe {
    #[track_caller]
    fn eq(&self, other: &Self) -> bool {
        trip(2);
        self.0 == other.0
    }
}

impl Eq for Probe {}

impl PartialOrd for Probe {
    #[track_caller]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }

    tripping_order!();
}

// `partial_cmp` reaches here, which is where it trips.
impl Ord for Probe {
    #[track_caller]
    fn cmp(&self, other: &Self) -> Ordering {
        trip(3);
        self.0.cmp(&other.0)
    }
}

/// A probe that is `Copy`, as a `Cell` compares only what it copies out.
#[derive(Clone, Copy)]
pub(super) struct CopyProbe(pub(super) i8);

impl PartialEq for CopyProbe {
    #[track_caller]
    fn eq(&self, other: &Self) -> bool {
        trip(2);
        self.0 == other.0
    }
}

impl PartialOrd for CopyProbe {
    #[track_caller]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        trip(3);
        self.0.partial_cmp(&other.0)
    }

    tripping_order!();
}

/// A probe whose `lt`, `le`, `gt` and `ge` are `PartialOrd`'s defaults, which call `partial_cmp`.
#[derive(Clone, Copy)]
pub(super) struct DefaultProbe(pub(super) i8);

impl PartialEq for DefaultProbe {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl PartialOrd for DefaultProbe {
    #[track_caller]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        trip(3);
        self.0.partial_cmp(&other.0)
    }
}

/// A probe whose `ne` is `PartialEq`'s default, which calls `eq`.
#[derive(Clone, Copy)]
pub(super) struct NonEqProbe(pub(super) i8);

impl PartialEq for NonEqProbe {
    #[track_caller]
    fn eq(&self, other: &Self) -> bool {
        trip(2);
        self.0 == other.0
    }
}

/// A probe whose `clone_from` is its own and tracks its caller.
pub(super) struct CloneFromProbe(pub(super) i8);

impl Clone for CloneFromProbe {
    fn clone(&self) -> Self {
        Self(self.0)
    }

    #[track_caller]
    fn clone_from(&mut self, source: &Self) {
        trip(12);
        self.0 = source.0;
    }
}

/// What a probe converts to, by a `From` and a `TryFrom` that track their callers and trip.
pub(super) struct Converted;

impl From<Probe> for Converted {
    #[track_caller]
    fn from(_probe: Probe) -> Self {
        trip(10);
        Self
    }
}

impl From<Probe> for Stdio {
    #[track_caller]
    fn from(_probe: Probe) -> Self {
        trip(13);
        Self::null()
    }
}

impl TryFrom<NonEqProbe> for Converted {
    type Error = ();

    #[track_caller]
    fn try_from(_probe: NonEqProbe) -> Result<Self, ()> {
        trip(11);
        Ok(Self)
    }
}

/// An async body that tracks its caller: it trips where the poll that resumed it says.
#[track_caller]
pub(super) async fn tracked_body() {
    trip(9);
}

/// A `#[track_caller]` function the sites hand on as a value.
#[track_caller]
pub(super) fn tracked_value() {
    trip(8);
}

/// Panics at the location the probe's tracked method was called from, on the call the case arms.
#[track_caller]
fn trip(method: u8) {
    let armed = PANIC_METHOD.load(AtomicOrdering::Relaxed) == method
        && CALLS.fetch_add(1, AtomicOrdering::Relaxed) + 1
            == PANIC_AT.load(AtomicOrdering::Relaxed);
    assert!(!armed, "location oracle probe");
}

/// Records where `operation` panics, its `at`th call of method `method` armed to trip.
pub(super) fn site(name: &str, method: u8, at: usize, operation: impl FnOnce()) -> io::Result<()> {
    PANIC_METHOD.store(method, AtomicOrdering::Relaxed);
    PANIC_AT.store(at, AtomicOrdering::Relaxed);
    CALLS.store(0, AtomicOrdering::Relaxed);
    super::super::record_caught(name, operation)
}
