//! Closures generic code is handed and gives back inside what threads and channels hand each
//! other: a join handle, a channel's ends and a failed send, matched and read by its field.

use std::sync::mpsc::{self, Receiver, SendError, Sender};
use std::thread::{self, JoinHandle};

fn offset(base: i32, by: i32) -> impl Fn() -> i32 + Copy + Send + 'static {
    move || base + by
}

fn joined<F: Fn() -> i32>(handle: JoinHandle<F>) -> i32 {
    handle.join().map_or(-1, |function| function())
}

fn spawned<F: Fn() -> i32 + Send + 'static>(function: F) -> JoinHandle<F> {
    thread::spawn(move || function)
}

fn send_all<F: Fn() -> i32>(sender: Sender<F>, functions: Vec<F>) {
    for function in functions {
        sender.send(function).unwrap();
    }
}

fn received<F: Fn() -> i32>(receiver: &Receiver<F>) -> Vec<i32> {
    receiver.iter().map(|function| function()).collect()
}

fn channel_of<F: Fn() -> i32>() -> (Sender<F>, Receiver<F>) {
    mpsc::channel()
}

fn send_failed<F: Fn() -> i32>(sender: &Sender<F>, function: F) -> i32 {
    match sender.send(function) {
        Ok(()) => 0,
        Err(SendError(function)) => function(),
    }
}

fn failed_back<F: Fn() -> i32>(sender: &Sender<F>, function: F) -> Option<SendError<F>> {
    sender.send(function).err()
}

pub fn main() {
    let base = 50;
    println!("{}", joined(thread::spawn(move || offset(base, 1))));
    println!(
        "{}",
        spawned(offset(base, 2))
            .join()
            .map_or(-1, |function| function())
    );
    let (sender, receiver) = mpsc::channel();
    send_all(sender, vec![offset(base, 3), offset(base, 4)]);
    println!("{:?}", received(&receiver));
    let (sender, receiver) = channel_of();
    sender.send(offset(base, 5)).unwrap();
    println!("{}", receiver.recv().map_or(-1, |function| function()));
    drop(receiver);
    println!("{}", send_failed(&sender, offset(base, 6)));
    println!(
        "{:?}",
        failed_back(&sender, offset(base, 7)).map(|error| (error.0)())
    );
}
