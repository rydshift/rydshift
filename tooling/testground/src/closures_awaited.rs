//! Covers: fixtures::async_closures.
//! Async closures: called through each async function trait, of parameters and captures borrowed,
//! changed and moved into the future, lent to one future after another, held by a struct and an
//! `impl AsyncFn`, with an early `return` and a `?`, dropped before and after their future is
//! polled, and a plain function or closure that returns a future called as one.

use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

/// Ready the second time it is polled.
struct Later(bool);

impl Future for Later {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            return Poll::Ready(());
        }
        self.0 = true;
        context.waker().wake_by_ref();
        Poll::Pending
    }
}

fn run<Output>(future: impl Future<Output = Output>) -> Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    let mut polls = 0;
    loop {
        polls += 1;
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            println!("ready after {polls}");
            return output;
        }
    }
}

async fn shared<Call: AsyncFn(u32) -> u32>(call: &Call) -> u32 {
    call(1).await + call(2).await
}

async fn changed(mut call: impl AsyncFnMut(&str)) {
    call("one").await;
    call("two").await;
}

async fn once<Output>(call: impl AsyncFnOnce() -> Output) -> Output {
    call().await
}

async fn lent(text: &str, call: impl AsyncFn(&str) -> usize) -> usize {
    let longer = format!("{text}!");
    call(text).await + call(&longer).await
}

async fn doubled(value: u32) -> u32 {
    Later(false).await;
    value * 2
}

struct Handler<Call> {
    name: String,
    call: Call,
}

impl<Call: AsyncFn(&str) -> String> Handler<Call> {
    async fn handle(&self) -> String {
        (self.call)(&self.name).await
    }
}

fn adding(base: u32) -> impl AsyncFn(u32) -> u32 {
    async move |value| {
        Later(false).await;
        base + value
    }
}

async fn parsed(texts: &[&str]) -> Result<u32, std::num::ParseIntError> {
    let mut sum = 0;
    let mut add = async |text: &str| -> Result<(), std::num::ParseIntError> {
        if text.is_empty() {
            return Ok(());
        }
        sum += text.parse::<u32>()?;
        Ok(())
    };
    for text in texts {
        add(text).await?;
    }
    Ok(sum)
}

pub fn main() {
    let base = 10;
    println!(
        "{}",
        run(shared(&async |value| {
            Later(false).await;
            base + value
        }))
    );

    let mut seen = Vec::new();
    run(changed(async |text: &str| {
        Later(false).await;
        seen.push(text.to_owned());
    }));
    println!("{seen:?}");

    let noisy = Noisy("moved");
    println!(
        "{}",
        run(once(async move || {
            Later(false).await;
            noisy.0.len()
        }))
    );

    let prefix = String::from("ab");
    println!(
        "{}",
        run(lent("cde", async |text: &str| prefix.len() + text.len()))
    );
    println!("{}", run(shared(&doubled)));
    println!("{}", run(shared(&|value| doubled(value + 1))));
    println!("{}", run(shared(&adding(5))));

    let handler = Handler {
        name: "handled".to_owned(),
        call: async |name: &str| name.to_uppercase(),
    };
    println!("{}", run(handler.handle()));

    println!("{:?}", run(parsed(&["1", "", "41"])));
    println!("{:?}", run(parsed(&["1", "x", "41"])).is_err());

    let held = Noisy("unpolled");
    let closure = async move || held.0;
    drop(closure());
    println!("made");

    let kept = Noisy("kept");
    let closure = async || {
        let name = kept.0;
        Later(false).await;
        name
    };
    let first = closure();
    let second = closure();
    println!("{} {}", run(second), run(first));
    println!("end");
}
