//! Covers: fixtures_abort::bin::abort_resume_unwind.
//! `resume_unwind` where the profile aborts on a panic: no hook runs, so nothing is reported, and
//! the process ends where it is called, with nothing dropped.

/// Says when it is dropped.
struct Guard(&'static str);

impl Drop for Guard {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

fn main() {
    let _guard = Guard("the program's guard");
    println!("resuming");
    std::panic::resume_unwind(Box::new(7_u8));
}
