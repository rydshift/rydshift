//! The values of the program's a generic island function holds, each by its entry in the call:
//! the export writes a proxy of each of the function's type parameters, which holds one of these
//! and implements each trait the parameter's bounds require by calling the program's own
//! implementation through the host. The program drops the value where the island lets go of it,
//! and takes it back where the island moves it into the program's code or gives it back.

use crate::__rydshift_extern_std::cell::RefCell;
use crate::__rydshift_extern_std::collections::BTreeMap;
use crate::__rydshift_extern_std::fmt;
use crate::__rydshift_extern_std::sync::atomic::{AtomicBool, Ordering};
use crate::__rydshift_extern_std::{convert::TryFrom, string::String, vec, vec::Vec};

use super::Malformed;

/// A value of the program's, by its entry in the call that handed it to the island.
pub struct Held {
    entry: u64,
    /// Whether the island owns the value: it is let go of once, or given back. A proxy is
    /// `Send` and `Sync`, as a bound may ask of it.
    owned: AtomicBool,
}

impl Held {
    /// The value at `entry`, which the island owns: it lets the program drop it as it drops it.
    pub fn owned(entry: u64) -> Self {
        Held {
            entry,
            owned: AtomicBool::new(true),
        }
    }

    /// The value at `entry`, which the island borrows: the program keeps it.
    pub fn lent(entry: u64) -> Self {
        Held {
            entry,
            owned: AtomicBool::new(false),
        }
    }

    /// The entry, which the program reads the value by without taking it.
    pub fn entry(&self) -> u64 {
        self.entry
    }

    /// The entry, with the value given back to the program: moved into its code, or given back
    /// by the function.
    pub fn into_entry(&self) -> u64 {
        self.owned.store(false, Ordering::Relaxed);
        self.entry
    }

    /// Lets go of the value where the island owns it, which the program drops: that its drop
    /// panicked, where it did.
    pub fn release(&self) -> Result<(), Called> {
        if !self.owned.swap(false, Ordering::Relaxed) {
            return Ok(());
        }
        let mut panicked = 0_u64;
        // SAFETY: the host writes `panicked` before it returns, and keeps the panic's message
        // until it is asked for it.
        let length = unsafe { host_release(self.entry, &raw mut panicked) };
        answered(length, panicked).map(|_| ())
    }

    /// The value of the program's this holds, held by the call that `types`, the entry of a
    /// slot's implementations, is of: the program dispatches what the island calls of it
    /// through that call's methods. A value the island owns leaves this call; one it borrows
    /// is borrowed by both until this call ends. Where the host holds neither, this still
    /// holds the value as it did.
    pub fn rehomed(&self, types: u64) -> Result<Held, Malformed> {
        // SAFETY: the host reads the two entries and answers another, or none.
        let entry = unsafe { host_rehome(self.entry, types) };
        if entry == 0 {
            return Err(Malformed::Proxy);
        }
        if self.owned.swap(false, Ordering::Relaxed) {
            Ok(Held::owned(entry))
        } else {
            Ok(Held::lent(entry))
        }
    }

    /// This value as another proxy holds it: the island's hold, owned or lent, moves to what this
    /// gives, and this lets go of nothing as it drops.
    fn moved(&self) -> Held {
        Held {
            entry: self.entry,
            owned: AtomicBool::new(self.owned.swap(false, Ordering::Relaxed)),
        }
    }

    /// Calls method `method` of the program's implementation, of the value at `entry` where
    /// the method has a receiver, with the arguments `input` holds: what it wrote, or that the
    /// program's code panicked, which the export then unwinds through the island as the
    /// program's panic.
    pub fn call(entry: u64, method: u32, input: &[u8]) -> Result<Vec<u8>, Called> {
        let mut panicked = 0_u64;
        // SAFETY: the host reads `input` for the call alone and writes `panicked` before it
        // returns; it keeps what the method wrote until it is asked for it, which follows.
        let length = unsafe {
            host_call(
                entry,
                method,
                input.as_ptr(),
                input.len(),
                &raw mut panicked,
            )
        };
        answered(length, panicked)
    }
}

/// A proxy of a slot: what it holds, and one made of what another holds. It crosses as its entry,
/// as every proxy does, so code generic over it crosses what holds it.
pub trait Proxy: Sized + super::Encode + super::Decode + super::Give + super::Forget {
    fn held(&self) -> &Held;
    fn of(held: Held) -> Self;
}

/// `value`, a proxy of one call's slot, as the proxy of the slot whose implementations' entry is
/// `types`.
pub fn rehome<From: Proxy, To: Proxy>(value: &From, types: u64) -> Result<To, Malformed> {
    value.held().rehomed(types).map(To::of)
}

/// `value` as the proxy `To` of the same value of the program's, which the host holds in the same
/// slot: a proxy of one call's slot as it is named generic over the slot types of the island value
/// it is handed to, or back.
pub fn recast<From: Proxy, To: Proxy>(value: From) -> To {
    To::of(value.held().moved())
}

/// Holds each value the program hands the call whose slot's implementations' entry is `types`
/// in the slot whose entry is `onto`, of the call that gave an island value, whose type the two
/// slots are: the island's code names them as the island value's, which that call's methods
/// are called through.
pub fn alias(types: u64, onto: u64) -> Result<(), Malformed> {
    // SAFETY: the host reads the two entries alone.
    if unsafe { host_alias(types, onto) } == 0 {
        return Err(Malformed::Proxy);
    }
    Ok(())
}

std::thread_local! {
    /// How many island values keep each entry of a slot's implementations `retain` kept.
    static RETAINED: RefCell<BTreeMap<u64, usize>> = const { RefCell::new(BTreeMap::new()) };
}

/// Keeps the entry of a slot's implementations past the end of its call, for an island value
/// that names the slot's type, until every value that kept it lets go of it.
pub fn retain(types: u64) {
    let first = RETAINED.with_borrow_mut(|retained| {
        let count = retained.entry(types).or_insert(0);
        *count = count.saturating_add(1);
        *count == 1
    });
    if first {
        // SAFETY: the host reads the entry alone.
        unsafe { host_retain(types) };
    }
}

/// Lets go of the entry of a slot's implementations `retain` kept, the host with the last value
/// that kept it: that the host broke, where it answered it holds no such entry.
pub fn let_go(types: u64) -> Result<(), Called> {
    let last = RETAINED.with_borrow_mut(|retained| match retained.get_mut(&types) {
        Some(count) if *count > 1 => {
            *count = count.saturating_sub(1);
            false
        }
        Some(_) | None => {
            retained.remove(&types);
            true
        }
    });
    if last {
        Held::owned(types).release()
    } else {
        Ok(())
    }
}

/// The `length` bytes the host kept of a call: what the program's code wrote, or where
/// `panicked` numbers a panic, its message.
fn answered(length: u64, panicked: u64) -> Result<Vec<u8>, Called> {
    let length = usize::try_from(length).map_err(|_| Called::TooLong(length))?;
    let mut written = vec![0_u8; length];
    // SAFETY: `written` has room for the `length` bytes the host kept.
    unsafe { host_answer(written.as_mut_ptr()) };
    if panicked == 0 {
        return Ok(written);
    }
    // What the program kept is the panic's message, its own `String`.
    String::from_utf8(written)
        .map(|message| Called::Panicked {
            panic: panicked,
            message,
        })
        .map_err(|_| Called::Malformed(Malformed::Text))
        .and_then(Err)
}

/// What kept a call of the program's implementation from giving its answer.
#[derive(Debug)]
pub enum Called {
    /// The program's code panicked: the host keeps the panic by `panic`, and `message` is its.
    Panicked { panic: u64, message: String },
    /// The host answered more bytes than the island has room for.
    TooLong(u64),
    /// What the host answered is not what it says.
    Malformed(Malformed),
}

impl fmt::Display for Called {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Called::Panicked { message, .. } => {
                write!(formatter, "the program panicked: {message}")
            }
            Called::TooLong(length) => write!(
                formatter,
                "the program answered a call of its implementation with {length} bytes, more than the island has room for"
            ),
            Called::Malformed(malformed) => write!(
                formatter,
                "the program answered a call of its implementation with bytes that are not its answer: {malformed}"
            ),
        }
    }
}

#[cfg(target_family = "wasm")]
#[link(wasm_import_module = "rydshift")]
unsafe extern "C" {
    #[link_name = "proxy_call"]
    fn host_call(
        entry: u64,
        method: u32,
        input: *const u8,
        length: usize,
        panicked: *mut u64,
    ) -> u64;
    #[link_name = "proxy_answer"]
    fn host_answer(into: *mut u8);
    #[link_name = "proxy_release"]
    fn host_release(entry: u64, panicked: *mut u64) -> u64;
    #[link_name = "proxy_rehome"]
    fn host_rehome(entry: u64, types: u64) -> u64;
    #[link_name = "proxy_retain"]
    fn host_retain(types: u64);
    #[link_name = "proxy_alias"]
    fn host_alias(types: u64, onto: u64) -> u64;
}

#[cfg(not(target_family = "wasm"))]
unsafe extern "C" {
    #[link_name = "rydshift_proxy_call"]
    fn host_call(
        entry: u64,
        method: u32,
        input: *const u8,
        length: usize,
        panicked: *mut u64,
    ) -> u64;
    #[link_name = "rydshift_proxy_answer"]
    fn host_answer(into: *mut u8);
    #[link_name = "rydshift_proxy_release"]
    fn host_release(entry: u64, panicked: *mut u64) -> u64;
    #[link_name = "rydshift_proxy_rehome"]
    fn host_rehome(entry: u64, types: u64) -> u64;
    #[link_name = "rydshift_proxy_retain"]
    fn host_retain(types: u64);
    #[link_name = "rydshift_proxy_alias"]
    fn host_alias(types: u64, onto: u64) -> u64;
}
