//! Covers: fixtures::io_write, fixtures::io_errors, fixtures::ip_addr, fixtures::std_times,
//! fixtures::std_durations, fixtures::waker_debug, fixtures::std_try_from_char.
//! The standard streams through `io::Write` and their locks; `io::Error` kinds, custom errors,
//! their inner value and `?` conversion; `IpAddr` variants; `Duration` arithmetic, conversion
//! and formatting, `SystemTime`; a waker's and a context's `Debug`; `char` into integers.

use std::convert::TryFrom;
use std::error::Error;
use std::fmt::Debug;
use std::io::{StdoutLock, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::task::{Context, Waker};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{fmt, io};

fn report(out: &mut StdoutLock<'_>, value: u32) -> bool {
    writeln!(out, "value {value:>4}").is_ok()
}

#[expect(
    clippy::explicit_write,
    reason = "the fixture writes to a fresh handle of standard output through io::Write"
)]
fn streams() {
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    writeln!(out, "hello {}", 1).unwrap();
    println!("{}", report(&mut out, 42));
    out.write_all(b"bytes\n").unwrap();
    println!("{}", out.flush().is_ok());
    drop(out);
    write!(std::io::stdout(), "partial ").unwrap();
    std::io::stdout().flush().unwrap();
    println!("line");
    let stderr = std::io::stderr();
    writeln!(stderr.lock(), "to stderr").unwrap();
    std::io::stderr().write_all(b"raw stderr\n").unwrap();
    println!("{}", std::io::stderr().flush().is_ok());
}

#[derive(Debug)]
struct Root;

impl fmt::Display for Root {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("root")
    }
}

impl Error for Root {}

#[derive(Debug)]
struct Outer;

impl fmt::Display for Outer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("outer")
    }
}

impl Error for Outer {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&Root)
    }
}

fn kind_failure() -> Result<(), io::ErrorKind> {
    Err(io::ErrorKind::PermissionDenied)
}

fn converted() -> Result<(), io::Error> {
    kind_failure()?;
    Ok(())
}

fn errors() {
    let kind: io::Error = io::ErrorKind::NotFound.into();
    println!(
        "kind {:?} {} {}",
        kind,
        kind,
        kind.kind() == io::ErrorKind::NotFound
    );

    let other = io::Error::other("plain");
    println!(
        "other {:?} {} {:?}",
        other,
        other,
        other.get_ref().map(ToString::to_string)
    );

    let custom = io::Error::new(io::ErrorKind::InvalidData, Outer);
    println!("custom {:?} {}", custom, custom);
    println!(
        "inner {:?} source {:?}",
        custom.get_ref().map(ToString::to_string),
        custom.source().map(ToString::to_string)
    );
    println!(
        "owned {:?}",
        custom.into_inner().map(|error| error.to_string())
    );

    match converted() {
        Ok(()) => println!("converted ok"),
        Err(error) => println!("converted {:?} {}", error.kind(), error),
    }
}

fn version(address: IpAddr) -> u8 {
    match address {
        IpAddr::V4(_) => 4,
        IpAddr::V6(_) => 6,
    }
}

fn four_of(address: IpAddr) -> Option<Ipv4Addr> {
    if let IpAddr::V4(four) = address {
        Some(four)
    } else {
        None
    }
}

fn addresses() {
    let four = IpAddr::V4(Ipv4Addr::LOCALHOST);
    let six = IpAddr::V6(Ipv6Addr::LOCALHOST);
    println!("{} {}", version(four), version(six));
    println!("{} {}", four.is_ipv4(), four.is_ipv6());
    println!("{} {}", six.is_ipv4(), six.is_ipv6());
    println!("{} {}", four_of(four).is_some(), four_of(six).is_some());
    println!("{}", matches!(six, IpAddr::V6(_)));
}

fn times() {
    println!(
        "{:?} {:?} {:?}",
        Duration::ZERO,
        Duration::MAX,
        Duration::ZERO.is_zero()
    );
    let parts = [
        Duration::from_millis(1500),
        Duration::from_secs(2),
        Duration::from_micros(250),
    ];
    let total: Duration = parts.iter().sum();
    let owned: Duration = parts.into_iter().sum();
    println!("{total:?} {owned:?}");
    println!(
        "{:?}",
        UNIX_EPOCH
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs())
            .ok()
    );
    println!("{}", SystemTime::now().duration_since(UNIX_EPOCH).is_ok());
    println!("{:?} {:?}", total + Duration::from_secs(1), total * 2);
    println!("{:?} {:?}", total - Duration::from_millis(500), total / 4);
    let mut running = Duration::from_secs(1);
    running += Duration::from_millis(250);
    running -= Duration::from_millis(50);
    running *= 3;
    running /= 2;
    println!("{running:?} {}", running > total);
}

fn durations() {
    let second = Duration::from_secs(1);
    let half = Duration::from_millis(500);
    let tiny = Duration::from_nanos(1);
    println!(
        "{:?} {:?} {:?}",
        second + half,
        second - half,
        second + tiny
    );
    println!(
        "{:?} {:?} {:?}",
        half * 3,
        second / 4,
        Duration::from_micros(1_500)
    );
    println!(
        "{:?} {:?}",
        half.checked_sub(second),
        second.checked_sub(half)
    );
    println!(
        "{:?} {:?}",
        half.saturating_sub(second),
        Duration::MAX.checked_add(tiny)
    );
    println!(
        "{} {} {} {}",
        (second + half).as_secs_f64(),
        half.as_millis(),
        half.as_micros(),
        tiny.as_nanos()
    );
    println!(
        "{} {}",
        (second + half).as_secs(),
        (second + half).subsec_millis()
    );
    println!(
        "{:?} {:?} {:?}",
        Duration::from_secs_f64(2.25),
        Duration::ZERO,
        Duration::from_secs(3_725)
    );
    println!(
        "{:.1?} {:.3?} {:>10?}|",
        half + tiny,
        Duration::from_nanos(1_234_567),
        half
    );
    println!(
        "{} {}",
        second > half,
        Duration::from_millis(1000) == second
    );
    let mut total = Duration::ZERO;
    for step in [half, half, tiny] {
        total += step;
    }
    println!("{total:?} {}", total.is_zero());
}

pub fn panic_case_subtraction_overflow() {
    let _ = Duration::from_millis(1) - Duration::from_secs(1);
}

fn shown<T: Debug>(value: T) -> String {
    format!("{value:?}")
}

/// Whether `text` is a pointer as `Debug` writes one: `0x`, then lowercase hex.
fn pointer(text: &str) -> bool {
    text.strip_prefix("0x").is_some_and(|digits| {
        !digits.is_empty()
            && digits
                .chars()
                .all(|digit| digit.is_ascii_digit() || ('a'..='f').contains(&digit))
    })
}

fn wakers() {
    let waker = Waker::noop();
    let text = format!("{waker:?}");
    match text.split_once(", vtable: ") {
        Some((data, rest)) => {
            println!("{data}");
            println!("{}", rest.strip_suffix(" }").is_some_and(pointer));
        }
        None => println!("no vtable in {text}"),
    }
    let pretty = format!("{waker:#?}");
    for line in pretty.lines() {
        match line.trim().strip_prefix("vtable: ") {
            Some(vtable) => println!(
                "vtable {} {}",
                vtable.len(),
                vtable.strip_suffix(',').is_some_and(pointer)
            ),
            None => println!("{line}"),
        }
    }
    let padded = format!("{waker:>8?}");
    println!("{}", padded.starts_with("Waker { data:      0x0, vtable: "));
    println!("{}", shown(waker.clone()) == text);
    let context = Context::from_waker(waker);
    println!(
        "{}",
        format!("{context:?}") == format!("Context {{ waker: {text} }}")
    );
}

fn char_conversions() {
    println!("{:?}", u8::try_from('A'));
    println!("{:?}", u8::try_from('€'));
    println!("{:?}", u16::try_from('⚧'));
    println!("{:?}", u16::try_from('🥷'));
    println!("{:?}", usize::try_from('􏿿'));
}

pub fn main() {
    streams();
    errors();
    addresses();
    times();
    durations();
    wakers();
    char_conversions();
}
