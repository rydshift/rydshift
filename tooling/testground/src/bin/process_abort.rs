//! Covers: fixtures::bin::binary_process_abort.
//! `std::process::abort` ends the process at once by `SIGABRT`: no destructor runs, and what of
//! a line waits on standard output is lost with the process.

use testground::kit::Loud;

fn main() {
    let _guard = Loud("guard");
    println!("a whole line");
    eprintln!("to stderr");
    print!("a line never ended");
    std::process::abort();
}
