//! `Poll`'s methods, and `?` on a `Poll` of a `Result`, in what gives a `Poll` or a `Result`.

use std::task::Poll;

#[derive(Debug)]
struct Failure(u8);

impl Failure {
    fn code(&self) -> u8 {
        self.0
    }
}

impl From<u8> for Failure {
    fn from(code: u8) -> Failure {
        Failure(code)
    }
}

fn ready_value(polled: Poll<Result<u8, u8>>) -> Poll<Result<u16, Failure>> {
    let value: Poll<u8> = polled?;
    value.map(|value| Ok(u16::from(value) * 10))
}

fn streamed(polled: Poll<Option<Result<u8, String>>>) -> Poll<Option<Result<usize, String>>> {
    let value: Poll<Option<u8>> = polled?;
    value.map(|item| item.map(|byte| Ok(usize::from(byte) + 1)))
}

fn in_result(polled: Poll<Result<u8, String>>) -> Result<bool, String> {
    let value = polled?;
    Ok(value.is_ready())
}

fn result_in_poll(value: Result<u8, u8>) -> Poll<Result<u8, Failure>> {
    let inner = value?;
    Poll::Ready(Ok(inner + 1))
}

fn result_in_stream(value: Result<u8, String>) -> Poll<Option<Result<u8, String>>> {
    let inner = value?;
    Poll::Ready(Some(Ok(inner * 2)))
}

pub fn main() {
    println!(
        "{:?} {:?} {:#?}",
        Poll::Ready(3).map(|value| value * 2),
        Poll::<u8>::Pending.map(|value| value * 2),
        Poll::Ready((1, 'x'))
    );
    println!(
        "{} {} {:?}",
        Poll::Ready(1) < Poll::Pending,
        Poll::Ready(2) == Poll::Ready(2),
        Poll::Ready(3).cmp(&Poll::Ready(1))
    );
    let succeeded: Poll<Result<u8, String>> = Poll::Ready(Ok(4));
    println!(
        "{:?} {:?}",
        succeeded.clone().map_ok(|value| value + 1),
        succeeded.map_err(|error| error.len())
    );
    let failed: Poll<Result<u8, String>> = Poll::Ready(Err(String::from("bad")));
    println!(
        "{:?} {:?}",
        failed.clone().map_ok(|value| value + 1),
        failed.map_err(|error| error.len())
    );
    let item: Poll<Option<Result<u8, String>>> = Poll::Ready(Some(Ok(7)));
    let ended: Poll<Option<Result<u8, String>>> = Poll::Ready(None);
    println!(
        "{:?} {:?}",
        item.map_ok(|value| u32::from(value) * 3),
        ended.map_err(|error| error.len())
    );
    println!(
        "{:?} {:?} {:?}",
        ready_value(Poll::Ready(Ok(5))),
        ready_value(Poll::Ready(Err(9))),
        ready_value(Poll::Pending)
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        streamed(Poll::Ready(Some(Ok(1)))),
        streamed(Poll::Ready(Some(Err(String::from("no"))))),
        streamed(Poll::Ready(None)),
        streamed(Poll::Pending)
    );
    println!(
        "{:?} {:?} {:?}",
        in_result(Poll::Ready(Ok(1))),
        in_result(Poll::Ready(Err(String::from("x")))),
        in_result(Poll::Pending)
    );
    if let Poll::Ready(Err(failure)) = ready_value(Poll::Ready(Err(42))) {
        println!("code {}", failure.code());
    }
    println!(
        "{:?} {:?} {:?} {:?}",
        result_in_poll(Ok(1)),
        result_in_poll(Err(2)),
        result_in_stream(Ok(3)),
        result_in_stream(Err(String::from("stop")))
    );
}
