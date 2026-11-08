//! Covers: fixtures::bin::binary_exit_status, fixtures::bin::binary_exit_skips_drops,
//! fixtures::bin::binary_exit_wraps.
//! `std::process::exit` from a function that never returns: no live local is dropped, and the
//! status the operating system keeps is the low eight bits of the one asked for.

use testground::kit::Loud;

fn leave(code: i32) -> ! {
    println!("leaving with {code}");
    std::process::exit(code)
}

fn main() {
    let _outer = Loud("outer");
    {
        let _inner = Loud("inner");
    }
    leave("258".parse().unwrap_or(0));
}
