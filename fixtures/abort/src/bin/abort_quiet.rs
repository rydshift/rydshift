//! A program that never panics runs as it would anywhere, where the profile aborts on a
//! panic: its destructors run when `main` returns, and what waits on a line is written.

/// Says when it is dropped.
struct Guard(u32);

impl Drop for Guard {
    fn drop(&mut self) {
        println!("dropped guard {}", self.0);
    }
}

fn main() {
    let _first = Guard(1);
    let values: Vec<Guard> = (2..5).map(Guard).collect();
    println!("holding {} guards", values.len());
    drop(values);
    let _last = Guard(5);
    print!("a line never ended");
}
