//! Covers: fixtures_abort::bin::abort_thread.
//! A panic on a thread, where the profile aborts on one: the whole process ends, where Rust that
//! unwinds would hand the panic to the thread's `join`.

/// Says when it is dropped.
struct Guard(&'static str);

impl Drop for Guard {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

fn main() {
    let _guard = Guard("the program's guard");
    println!("starting");
    let worker = std::thread::spawn(|| -> u32 { panic!("the worker gave up") });
    println!("never printed: {}", worker.join().unwrap_or(7));
}
