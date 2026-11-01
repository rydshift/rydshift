//! Code of the main actor's that starts a thread: the thread computes on its own and sends what it
//! made over a channel, the main actor joins it, then hands AppKit what it was sent.

use std::sync::mpsc;
use std::thread;

use rydshift::apple::appkit::NsButton;
use rydshift::apple::host::MainThread;

/// What the thread computes: the sum of the squares up to `count`.
fn squares(count: u64) -> u64 {
    (1..=count).map(|value| value * value).sum()
}

pub fn main() {
    let Some(main) = MainThread::detect() else {
        return;
    };
    let (sender, receiver) = mpsc::channel();
    let worker = thread::spawn(move || {
        let made = squares(10);
        sender.send(made).unwrap();
        made * 2
    });
    let sent = receiver.recv().unwrap();
    let joined = worker.join().unwrap();
    println!("sent {sent}, joined {joined}");
    let button = NsButton::new(main);
    button.set_title(&format!("Sum {sent}"));
    println!("{}", button.title());
}
