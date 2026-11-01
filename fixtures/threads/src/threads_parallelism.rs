//! `thread::available_parallelism`, and the number of each thread's id, which is never zero and
//! grows with each thread made.

use std::thread;

pub fn main() {
    println!(
        "parallelism counted {:?}",
        thread::available_parallelism().map(|count| count.get() > 0)
    );
    let main_number = thread::current().id().as_u64();
    println!(
        "main is itself {}",
        main_number == thread::current().id().as_u64()
    );
    println!("main is numbered {}", main_number.get() >= 1);
    let spawned = thread::spawn(|| thread::current().id().as_u64())
        .join()
        .unwrap();
    println!("spawned after main {}", spawned > main_number);
    let later = thread::spawn(|| thread::current().id().as_u64())
        .join()
        .unwrap();
    println!(
        "later after spawned {} {}",
        later.get() > spawned.get(),
        later != spawned
    );
}
