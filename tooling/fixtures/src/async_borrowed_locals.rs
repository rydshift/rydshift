//! Async blocks that borrow the locals around them, to read and to write, across suspensions and
//! through blocks and closures inside them.

use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

#[derive(Debug, Clone)]
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

#[derive(Debug, Default)]
struct Totals {
    count: usize,
    names: Vec<String>,
}

struct Later(u8);

impl Future for Later {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        if self.0 == 0 {
            return Poll::Ready(());
        }
        self.0 -= 1;
        context.waker().wake_by_ref();
        Poll::Pending
    }
}

fn finished<Output>(future: impl Future<Output = Output>) -> Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
    }
}

fn read() {
    let number = 5;
    let text = String::from("text");
    let held = Noisy("read");
    let mut changed = 1;
    changed += 1;
    let length = finished(async {
        Later(1).await;
        println!("{number} {text} {} {changed}", held.0);
        text.len() + number
    });
    println!("{length} {text} {}", held.0);
}

fn written() {
    let mut number = 1;
    let mut list = vec![1];
    let mut totals = Totals::default();
    let mut array = [0_u8; 3];
    let mut choice = None;
    let mut text = String::from("a");
    let result = finished(async {
        number += 1;
        Later(2).await;
        number *= 10;
        list.push(number);
        totals.count += 1;
        totals.names.push(format!("at {number}"));
        array[1] = 7;
        choice = Some(number);
        text = format!("{text}b");
        Later(1).await;
        text.push('c');
        list = list.iter().map(|value| value * 2).collect();
        number
    });
    println!("{result} {number} {list:?} {totals:?} {array:?} {choice:?} {text}");
}

fn replaced() {
    let mut held = Noisy("first");
    finished(async {
        held = Noisy("second");
        Later(1).await;
        println!("held {}", held.0);
        held = Noisy("third");
    });
    println!("after {}", held.0);
}

fn nested() {
    let mut total = 0;
    let step = 3;
    finished(async {
        let mut inner = 1;
        async {
            inner += step;
            Later(1).await;
            total += inner;
        }
        .await;
        let mut add = |value: i32| total += value;
        add(step);
        add(inner);
        async {
            total *= 2;
        }
        .await;
        println!("{inner} {total}");
    });
    println!("{total}");
}

fn through(list: &mut Vec<i32>, number: &mut i32, name: &str) -> usize {
    finished(async {
        list.push(*number);
        Later(1).await;
        *number += 1;
        list.push(*number);
        name.len() + list.len()
    })
}

fn parts() {
    let mut totals = Totals {
        count: 1,
        names: vec![String::from("one")],
    };
    let taken = finished(async {
        let names = std::mem::take(&mut totals.names);
        totals.count += names.len();
        Later(1).await;
        names
    });
    println!("{taken:?} {totals:?}");
}

fn unfinished() {
    let mut steps = 0;
    {
        let mut future = pin!(async {
            loop {
                steps += 1;
                Later(1).await;
            }
        });
        let mut context = Context::from_waker(Waker::noop());
        for _ in 0..3 {
            let polled: Poll<()> = future.as_mut().poll(&mut context);
            println!("{}", polled.is_pending());
        }
    }
    println!("{steps}");
}

#[expect(
    clippy::needless_late_init,
    reason = "a variable given its value in a branch"
)]
fn later_given() {
    let number;
    if std::env::args().count() > 100 {
        number = 1;
    } else {
        number = 2;
    }
    println!("{}", finished(async { number + 1 }));
}

fn looped() {
    let mut sum = 0;
    for step in 0..3 {
        finished(async {
            Later(step).await;
            sum += i32::from(step);
        });
    }
    println!("{sum}");
}

pub fn main() {
    read();
    written();
    replaced();
    nested();
    let mut list = vec![1];
    let mut number = 5;
    let length = through(&mut list, &mut number, "name");
    println!("{length} {list:?} {number}");
    parts();
    unfinished();
    later_given();
    looped();
}

pub fn panic_case_while_borrowed() {
    let mut steps = vec![Noisy("kept")];
    finished(async {
        steps.push(Noisy("pushed"));
        Later(1).await;
        let limit = steps.len();
        assert!(limit > 2, "only {limit}");
    });
}
