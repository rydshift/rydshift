//! Channels and generic code: a receiver handed to code that takes `impl IntoIterator`, given up
//! or borrowed, and channels generic code makes of its type parameter's messages, whose receiver
//! drops those the channel still holds, oldest first, as it goes.

use std::fmt::Debug;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

/// Says when it is dropped.
#[derive(Debug)]
struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop loud {}", self.0);
    }
}

/// The sum of what `items` gives.
fn total<I: IntoIterator<Item = u32>>(items: I) -> u32 {
    let mut sum = 0;
    for item in items {
        sum += item;
    }
    sum
}

/// The first value `items` gives, after which what it was made into is dropped.
fn first<I: IntoIterator>(items: I) -> Option<I::Item> {
    items.into_iter().next()
}

/// How many values `items` gives, each dropped as it is counted.
fn counted<I: IntoIterator>(items: I) -> usize {
    items.into_iter().count()
}

/// Counts messages of its own type parameter through generic `IntoIterator` code.
fn receiver_counted<T: Send + 'static>(receiver: Receiver<T>) -> usize {
    counted(receiver)
}

/// `values` sent through a channel from a thread of their own, and received in the order sent.
fn pipe<T: Send + Debug + 'static>(values: Vec<T>) -> Vec<T> {
    let (sender, receiver) = mpsc::channel();
    let producer = thread::spawn(move || {
        for value in values {
            println!("sending {value:?}");
            sender.send(value).unwrap();
        }
    });
    producer.join().unwrap();
    receiver.iter().collect()
}

/// A copy of `value` sent through a channel: messages of a type parameter that has no glue.
fn copied_through<T: Copy + Send + 'static>(value: T) -> T {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || sender.send(value).unwrap())
        .join()
        .unwrap();
    receiver.recv().unwrap()
}

/// Receives `taken` of `values`, which a thread sent, then drops the receiver with the rest in
/// the channel while a sender is left, whose send of `extra` then fails.
fn abandoned<T: Send + Debug + 'static>(values: Vec<T>, taken: usize, extra: T) {
    let (sender, receiver) = mpsc::channel();
    let worker = sender.clone();
    thread::spawn(move || {
        for value in values {
            worker.send(value).unwrap();
        }
    })
    .join()
    .unwrap();
    for _ in 0..taken {
        println!("received {:?}", receiver.recv().unwrap());
    }
    println!("dropping the receiver");
    drop(receiver);
    println!("send after the receiver {}", sender.send(extra).is_err());
}

/// Drops a receiver of a bounded channel that still holds `values`, every sender of it gone.
fn left_behind<T: Send + 'static>(values: Vec<T>) {
    let (sender, receiver) = mpsc::sync_channel(values.len());
    thread::spawn(move || {
        for value in values {
            sender.send(value).unwrap();
        }
    })
    .join()
    .unwrap();
    println!("dropping a full receiver");
    drop(receiver);
    println!("dropped it");
}

/// A receiver kept with what it has received so far, which it drops after the receiver.
struct Inbox<T> {
    receiver: Receiver<T>,
    received: Vec<T>,
}

impl<T> Inbox<T> {
    /// An empty inbox, and the sender of its channel.
    fn opened() -> (Sender<T>, Inbox<T>) {
        let (sender, receiver) = mpsc::channel();
        let inbox = Inbox {
            receiver,
            received: Vec::new(),
        };
        (sender, inbox)
    }

    /// Takes what the channel holds now.
    fn take_ready(&mut self) {
        while let Ok(value) = self.receiver.try_recv() {
            self.received.push(value);
        }
    }
}

/// What generic code sums of a channel's messages, from a receiver it borrows, which keeps the
/// rest, and from one it is given.
pub fn summed() {
    let (sender, receiver) = mpsc::channel();
    let producer = thread::spawn(move || {
        for value in 1..=4 {
            sender.send(value).unwrap();
        }
    });
    println!("first borrowed {:?}", first(&receiver));
    producer.join().unwrap();
    println!("rest borrowed {}", total(&receiver));
    println!("nothing left {}", total(receiver));
}

/// A receiver generic code takes one message of and drops, after which a send finds none.
pub fn given_up_early() {
    let (sender, receiver) = mpsc::channel();
    let worker = sender.clone();
    thread::spawn(move || {
        worker.send(1_u32).unwrap();
        worker.send(2).unwrap();
    })
    .join()
    .unwrap();
    println!("first given up {:?}", first(receiver));
    println!("send after it {}", sender.send(3).is_err());
}

/// `for` loops over a receiver's messages, borrowed until one ends early, then given up.
pub fn looped() {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        for value in 1..=3 {
            sender.send(Loud(value)).unwrap();
        }
    })
    .join()
    .unwrap();
    for loud in &receiver {
        println!("borrowed {loud:?}");
        if loud.0 == 2 {
            break;
        }
    }
    for loud in receiver {
        println!("owned {loud:?}");
    }
}

/// Messages with a destructor that generic code counts, dropping each as it goes.
pub fn louds_counted() {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        for value in 1..=3 {
            sender.send(Loud(value)).unwrap();
        }
    })
    .join()
    .unwrap();
    println!("counted {}", counted(receiver));

    let (sender, receiver) = mpsc::channel();
    sender.send(Loud(4)).unwrap();
    sender.send(Loud(5)).unwrap();
    drop(sender);
    println!("generic receiver counted {}", receiver_counted(receiver));
}

/// A receiver of messages with a destructor that generic code takes one message of and drops,
/// dropping the rest, while a sender is left.
pub fn louds_given_up_early() {
    let (sender, receiver) = mpsc::channel();
    let worker = sender.clone();
    thread::spawn(move || {
        for value in 1..=3 {
            worker.send(Loud(value)).unwrap();
        }
    })
    .join()
    .unwrap();
    println!("first loud {:?}", first(receiver));
    println!("send after it {}", sender.send(Loud(4)).is_err());
}

/// Numbers and values with a destructor piped through channels by generic code, each from a
/// thread of its own.
pub fn piped() {
    let numbers = thread::spawn(|| pipe(vec![1_u32, 2, 3])).join().unwrap();
    println!("piped {numbers:?}");
    let louds = thread::spawn(|| pipe(vec![Loud(1), Loud(2)]))
        .join()
        .unwrap();
    println!("piped {louds:?}");
}

/// A value of a type parameter that is `Copy`, through a channel of a thread of its own.
pub fn copied() {
    let copy = thread::spawn(|| copied_through(7_u64)).join().unwrap();
    println!("copied {copy}");
}

/// Messages a receiver is dropped with, which it drops oldest first.
pub fn abandoned_messages() {
    thread::spawn(|| abandoned(vec![Loud(1), Loud(2), Loud(3)], 1, Loud(9)))
        .join()
        .unwrap();
    thread::spawn(|| abandoned(vec![10_u32, 11], 1, 12))
        .join()
        .unwrap();
    thread::spawn(|| left_behind(vec![Loud(5), Loud(6)]))
        .join()
        .unwrap();
}

/// A generic inbox that takes what a thread sent, and is dropped with more in its channel.
pub fn inbox() {
    let (sender, mut inbox) = Inbox::<Loud>::opened();
    let early = sender.clone();
    thread::spawn(move || early.send(Loud(10)).unwrap())
        .join()
        .unwrap();
    inbox.take_ready();
    sender.send(Loud(11)).unwrap();
    sender.send(Loud(12)).unwrap();
    println!("inbox holds {:?}", inbox.received);
    drop(inbox);
    println!("inbox dropped");
    println!("send after the inbox {}", sender.send(Loud(13)).is_err());
}

pub fn main() {
    summed();
    given_up_early();
    looped();
    louds_counted();
    louds_given_up_early();
    piped();
    copied();
    abandoned_messages();
    inbox();
}
