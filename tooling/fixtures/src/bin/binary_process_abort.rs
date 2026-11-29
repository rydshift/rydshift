//! `std::process::abort` ends the process at once by `SIGABRT`: no destructor runs, and what
//! of a line waits on standard output is lost with the process.

/// Says when it is dropped, which an abort never lets it be.
struct Guard;

impl Drop for Guard {
    fn drop(&mut self) {
        println!("dropped the guard");
    }
}

fn main() {
    let _guard = Guard;
    println!("a whole line");
    eprintln!("to stderr");
    print!("a line never ended");
    std::process::abort();
}
