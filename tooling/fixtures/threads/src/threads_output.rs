//! What threads print: the process's streams, behind whatever the program left of a line.

use std::thread;

/// Each of `count` threads prints a line, one after another.
pub fn lines(count: u32) {
    for index in 0..count {
        thread::spawn(move || println!("thread {index} says hello"))
            .join()
            .unwrap();
    }
}

/// A thread finishes a line the program started, and starts one the program finishes.
pub fn finish_and_start() {
    thread::spawn(|| {
        println!("finished by a thread");
        print!("started by a thread, ");
    })
    .join()
    .unwrap();
}

/// A thread writes to standard error.
pub fn warn(code: u32) {
    thread::spawn(move || eprintln!("thread warning {code}"))
        .join()
        .unwrap();
}

pub fn main() {
    lines(3);
    print!("the program starts a line, ");
    finish_and_start();
    println!("finished by the program");
    warn(7);
}
