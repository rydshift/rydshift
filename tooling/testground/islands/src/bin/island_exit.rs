//! Covers: fixtures_islands::bin::island_binary_exit.
//! A binary whose island function ends the process: the program exits with the island's status,
//! after what it printed, and without running the destructors still alive.

/// Says when it is dropped, which an exit never lets it.
struct Guard;

impl Drop for Guard {
    fn drop(&mut self) {
        println!("never dropped");
    }
}

fn leave(status: i32) {
    let _ = std::mem::size_of::<i32>();
    print!("leaving with {status}");
    std::process::exit(status);
}

fn main() {
    let _guard = Guard;
    println!("started");
    leave(3);
    println!("never printed");
}
