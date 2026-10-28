//! The proofs a binding takes: a translation runs on one of Apple's platforms, and its entries
//! on the main thread.

use rydshift::apple::host::{MainThread, Platform};

pub fn main() {
    println!("{}", Platform::detect().is_some());
    println!("{}", MainThread::detect().is_some());
}
