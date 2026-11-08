//! Covers: fixtures_threads::threads_channels_generic.
//! Channels and generic code: a receiver handed to code taking `impl IntoIterator`, given up or
//! borrowed, looped over until a `break` and then owned; and channels generic code makes of its
//! type parameter's messages, with and without destructors, piped from threads, copied, and
//! dropped with messages still in them (the receiver drops those oldest first), a bounded one
//! full, and an inbox that keeps what it took.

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

fn total<I: IntoIterator<Item = u32>>(items: I) -> u32 {
    let mut sum = 0;
    for item in items {
        sum += item;
    }
    sum
}

fn first<I: IntoIterator>(items: I) -> Option<I::Item> {
    items.into_iter().next()
}

fn counted<I: IntoIterator>(items: I) -> usize {
    items.into_iter().count()
}

fn receiver_counted<T: Send + 'static>(receiver: Receiver<T>) -> usize {
    counted(receiver)
}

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

fn copied_through<T: Copy + Send + 'static>(value: T) -> T {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || sender.send(value).unwrap())
        .join()
        .unwrap();
    receiver.recv().unwrap()
}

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
}

/// A receiver kept with what it has received so far, which it drops after the receiver.
struct Inbox<T> {
    receiver: Receiver<T>,
    received: Vec<T>,
}

impl<T> Inbox<T> {
    fn opened() -> (Sender<T>, Inbox<T>) {
        let (sender, receiver) = mpsc::channel();
        (
            sender,
            Inbox {
                receiver,
                received: Vec::new(),
            },
        )
    }

    fn take_ready(&mut self) {
        while let Ok(value) = self.receiver.try_recv() {
            self.received.push(value);
        }
    }
}

fn sent<T: Send + 'static>(values: Vec<T>) -> (Sender<T>, Receiver<T>) {
    let (sender, receiver) = mpsc::channel();
    let worker = sender.clone();
    thread::spawn(move || {
        for value in values {
            worker.send(value).unwrap();
        }
    })
    .join()
    .unwrap();
    (sender, receiver)
}

fn borrowed_and_given() {
    let (sender, receiver) = mpsc::channel();
    let producer = thread::spawn(move || {
        for value in 1..=4 {
            sender.send(value).unwrap();
        }
    });
    println!("first borrowed {:?}", first(&receiver));
    producer.join().unwrap();
    println!(
        "rest borrowed {} then {}",
        total(&receiver),
        total(receiver)
    );
    let (sender, receiver) = sent(vec![1_u32, 2]);
    println!(
        "first given up {:?} send after it {}",
        first(receiver),
        sender.send(3).is_err()
    );
    let (sender, receiver) = sent(vec![Loud(1), Loud(2), Loud(3)]);
    drop(sender);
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

fn louds() {
    let (sender, receiver) = sent(vec![Loud(1), Loud(2), Loud(3)]);
    drop(sender);
    println!("counted {}", counted(receiver));
    let (sender, receiver) = mpsc::channel();
    sender.send(Loud(4)).unwrap();
    sender.send(Loud(5)).unwrap();
    drop(sender);
    println!("generic receiver counted {}", receiver_counted(receiver));
    let (sender, receiver) = sent(vec![Loud(1), Loud(2), Loud(3)]);
    println!("first loud {:?}", first(receiver));
    println!("send after it {}", sender.send(Loud(4)).is_err());
}

fn generic() {
    let numbers = thread::spawn(|| pipe(vec![1_u32, 2, 3])).join().unwrap();
    let louds = thread::spawn(|| pipe(vec![Loud(1), Loud(2)]))
        .join()
        .unwrap();
    println!(
        "piped {numbers:?} {louds:?} copied {}",
        thread::spawn(|| copied_through(7_u64)).join().unwrap()
    );
    thread::spawn(|| abandoned(vec![Loud(1), Loud(2), Loud(3)], 1, Loud(9)))
        .join()
        .unwrap();
    thread::spawn(|| abandoned(vec![10_u32, 11], 1, 12))
        .join()
        .unwrap();
    thread::spawn(|| left_behind(vec![Loud(5), Loud(6)]))
        .join()
        .unwrap();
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
    println!("send after the inbox {}", sender.send(Loud(13)).is_err());
}

pub fn main() {
    borrowed_and_given();
    louds();
    generic();
}
