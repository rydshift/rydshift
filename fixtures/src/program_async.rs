use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

type BoxFuture<T> = Pin<Box<dyn Future<Output = T>>>;

struct Countdown {
    name: &'static str,
    remaining: usize,
    value: i32,
}

impl Countdown {
    fn new(name: &'static str, remaining: usize, value: i32) -> Self {
        Self {
            name,
            remaining,
            value,
        }
    }
}

impl Future for Countdown {
    type Output = String;

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output> {
        if self.remaining == 0 {
            Poll::Ready(format!("{}={}", self.name, self.value))
        } else {
            self.remaining -= 1;
            context.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

#[derive(Default)]
struct YieldNow {
    yielded: bool,
}

impl Future for YieldNow {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output> {
        if self.yielded {
            Poll::Ready(())
        } else {
            self.yielded = true;
            context.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

async fn yield_now() {
    YieldNow::default().await;
}

async fn doubled(value: i32) -> i32 {
    yield_now().await;
    value * 2
}

async fn pipeline(value: i32) -> String {
    let first = doubled(value).await;
    yield_now().await;
    let second = doubled(first + 1).await;
    format!("pipeline:{second}")
}

async fn join<A, B>(left: A, right: B) -> (A::Output, B::Output)
where
    A: Future,
    B: Future,
{
    let left = left.await;
    let right = right.await;
    (left, right)
}

fn run_all<T>(mut futures: Vec<BoxFuture<T>>) -> Vec<T> {
    let waker = Waker::noop();
    let mut context = Context::from_waker(waker);
    let mut completed = Vec::new();
    while !futures.is_empty() {
        let mut index = 0;
        let mut made_progress = false;
        while index < futures.len() {
            match futures[index].as_mut().poll(&mut context) {
                Poll::Ready(value) => {
                    let finished = futures.remove(index);
                    drop(finished);
                    completed.push(value);
                    made_progress = true;
                }
                Poll::Pending => index += 1,
            }
        }
        assert!(made_progress || !futures.is_empty(), "executor stalled");
    }
    completed
}

pub fn main() {
    let countdowns: Vec<BoxFuture<String>> = vec![
        Box::pin(Countdown::new("slow", 3, 30)),
        Box::pin(Countdown::new("fast", 0, 10)),
        Box::pin(Countdown::new("middle", 1, 20)),
    ];
    println!("completion {:?}", run_all(countdowns));

    let programs: Vec<BoxFuture<String>> = vec![
        Box::pin(pipeline(3)),
        Box::pin(async {
            yield_now().await;
            "block:done".to_owned()
        }),
        Box::pin(async move {
            let captured = String::from("moved");
            yield_now().await;
            format!("block:{captured}")
        }),
    ];
    println!("async {:?}", run_all(programs));

    let joined: Vec<BoxFuture<(i32, i32)>> = vec![
        Box::pin(join(doubled(4), doubled(7))),
        Box::pin(join(async { 5 }, async { 9 })),
    ];
    println!("join {:?}", run_all(joined));
}

pub fn panic_case_async_assertion() {
    let results = run_all(vec![Box::pin(Countdown::new("only", 1, 1))]);
    assert_eq!(results, ["wrong=1"], "async result mismatch");
}
