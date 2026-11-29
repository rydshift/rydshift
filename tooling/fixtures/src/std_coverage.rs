//! Pieces of the standard library real code reaches: a deque split and joined, an exit code
//! formatted, `Infallible`, the platform's constants, inline constants that build values, sums
//! of options and results of durations, and a `Cow` of bytes.

use std::borrow::Cow;
use std::collections::VecDeque;
use std::convert::Infallible;
use std::process::ExitCode;
use std::time::Duration;

fn bytes(cow: Cow<'_, [u8]>) -> (usize, Vec<u8>) {
    (cow.len(), cow.into_owned())
}

fn total(durations: Vec<Option<Duration>>) -> Option<Duration> {
    durations.into_iter().sum()
}

fn total_results(durations: Vec<Result<Duration, String>>) -> Result<Duration, String> {
    durations.into_iter().sum()
}

pub fn main() {
    let mut deque: VecDeque<u8> = (1..=6).collect();
    let back = deque.split_off(4);
    let mut other: VecDeque<u8> = VecDeque::from([9, 8]);
    deque.append(&mut other);
    println!("{deque:?} {back:?} {other:?} {:?}", deque.split_off(6));

    println!(
        "{:?} {:?} {:#?}",
        ExitCode::SUCCESS,
        ExitCode::from(42),
        ExitCode::FAILURE
    );
    let parsed: Result<String, Infallible> = "text".parse();
    println!("{parsed:?}");
    println!(
        "{} {} {} {:?} {:?} {:?}",
        std::env::consts::OS,
        std::env::consts::FAMILY,
        std::env::consts::ARCH,
        std::env::consts::DLL_EXTENSION,
        std::env::consts::EXE_SUFFIX,
        std::env::consts::DLL_PREFIX
    );

    let built: Vec<String> = const { Vec::new() };
    let named = const { String::new() };
    let mut cleared = [const { Vec::<u8>::new() }; 3];
    cleared[1].push(7);
    println!("{built:?} {named:?} {cleared:?}");

    println!(
        "{:?} {:?}",
        total(vec![
            Some(Duration::from_millis(1500)),
            Some(Duration::from_secs(2))
        ]),
        total(vec![Some(Duration::from_secs(1)), None])
    );
    println!(
        "{:?} {:?}",
        total_results(vec![
            Ok(Duration::from_nanos(5)),
            Ok(Duration::from_nanos(7))
        ]),
        total_results(vec![Ok(Duration::ZERO), Err(String::from("late"))])
    );
    println!(
        "{:?} {:?}",
        bytes(Cow::Borrowed(&[1, 2, 3])),
        bytes(Cow::Owned(vec![4, 5]))
    );
}

pub fn panic_case_split_past_the_end() {
    let mut deque: VecDeque<u8> = VecDeque::from([1, 2]);
    let _ = deque.split_off(3);
}

pub fn panic_case_duration_sum_overflow() {
    let _ = total(vec![Some(Duration::MAX), Some(Duration::from_secs(1))]);
}
