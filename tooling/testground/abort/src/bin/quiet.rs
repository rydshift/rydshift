//! Covers: fixtures_abort::bin::abort_quiet.
//! A program that never panics runs as it would anywhere, where the profile aborts on a panic:
//! its destructors run when `main` returns, and what waits on a line is written.

/// Says when it is dropped.
struct Guard(&'static str);

impl Drop for Guard {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

fn main() {
    let _first = Guard("first");
    let values: Vec<Guard> = ["second", "third"].into_iter().map(Guard).collect();
    println!("holding {} guards", values.len());
    drop(values);
    let _last = Guard("last");
    print!("a line never ended");
}
