//! `resume_unwind` where the profile aborts on a panic: no hook runs, so nothing is reported,
//! and the process ends where it is called, with nothing dropped.

/// Says when it is dropped.
struct Guard;

impl Drop for Guard {
    fn drop(&mut self) {
        println!("dropped the guard");
    }
}

fn main() {
    let _guard = Guard;
    println!("resuming");
    std::panic::resume_unwind(Box::new(7_u8));
}
