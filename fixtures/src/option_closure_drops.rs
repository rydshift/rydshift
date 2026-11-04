//! Closures that own a value with a destructor, handed to the methods of `Option`, `Result` and
//! `bool`, which take them by value: one that is called drops what its body leaves as that call
//! ends, one that is not is dropped as the method returns, and one whose body panics drops what
//! it owns as the panic leaves it.

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

/// The name of `noisy`, read through the whole value, so a closure that calls it captures all of
/// it rather than the field alone.
fn name(noisy: &Noisy) -> &'static str {
    noisy.0
}

fn some(value: u32) -> Option<u32> {
    Some(value)
}

fn none() -> Option<u32> {
    None
}

fn ok(value: u32) -> Result<u32, &'static str> {
    Ok(value)
}

fn err(error: &'static str) -> Result<u32, &'static str> {
    Err(error)
}

/// Keeps what it is handed, so a closure that moves its capture into it drops nothing itself.
fn kept(noisy: Noisy, value: u32) -> u32 {
    println!("kept {}", name(&noisy));
    let length = u32::try_from(name(&noisy).len()).unwrap_or(0);
    drop(noisy);
    value + length
}

#[expect(
    clippy::bind_instead_of_map,
    reason = "the fixture holds `and_then`, whose closure moves what it owns into what it gives"
)]
fn options() {
    let held = Noisy("map called");
    println!(
        "{:?}",
        some(1).map(move |value| value + u32::from(name(&held) == "x"))
    );
    let held = Noisy("map uncalled");
    println!(
        "{:?}",
        none().map(move |value| value + u32::from(name(&held) == "x"))
    );
    let held = Noisy("and_then moved");
    println!(
        "{:?}",
        some(2).and_then(move |value| Some(kept(held, value)))
    );
    let held = Noisy("or_else called");
    println!(
        "{:?}",
        none().or_else(move || Some(u32::from(name(&held) == "x")))
    );
    let held = Noisy("or_else uncalled");
    println!(
        "{:?}",
        some(3).or_else(move || Some(u32::from(name(&held) == "x")))
    );
    let held = Noisy("filter");
    println!(
        "{:?}",
        some(4).filter(move |value| *value > 1 && !name(&held).is_empty())
    );
    let held = Noisy("unwrap_or_else called");
    println!(
        "{}",
        none().unwrap_or_else(move || u32::from(name(&held).is_empty()))
    );
    let held = Noisy("unwrap_or_else uncalled");
    println!(
        "{}",
        some(5).unwrap_or_else(move || u32::from(name(&held).is_empty()))
    );
    let held = Noisy("ok_or_else");
    println!("{:?}", none().ok_or_else(move || name(&held).len()));
    let held = Noisy("map_or");
    println!(
        "{}",
        some(6).map_or(0, move |value| value + u32::from(name(&held) == "x"))
    );
    let held = Noisy("is_some_and");
    println!(
        "{}",
        some(7).is_some_and(move |value| value > 1 && !name(&held).is_empty())
    );
    let held = Noisy("is_none_or");
    println!(
        "{}",
        none().is_none_or(move |value| value > 1 && !name(&held).is_empty())
    );
    let mut slot: Option<u32> = None;
    let held = Noisy("get_or_insert_with");
    println!(
        "{}",
        slot.get_or_insert_with(move || u32::from(name(&held).is_empty()))
    );
    let mut slot = Some(8_u32);
    let held = Noisy("take_if");
    println!(
        "{:?}",
        slot.take_if(move |value| *value > 1 && !name(&held).is_empty())
    );
}

/// Of two closures, the one called drops what its body leaves as its call ends, before the one
/// left uncalled, which the method drops as it returns.
fn either_closure() {
    let default = Noisy("default");
    let mapped = Noisy("mapped");
    println!(
        "{}",
        some(9).map_or_else(
            move || u32::from(name(&default).is_empty()),
            move |value| value + u32::from(name(&mapped) == "x"),
        )
    );
    let default = Noisy("default called");
    let mapped = Noisy("mapped uncalled");
    println!(
        "{}",
        none().map_or_else(
            move || u32::from(name(&default).is_empty()),
            move |value| value + u32::from(name(&mapped) == "x"),
        )
    );
}

#[expect(
    clippy::bind_instead_of_map,
    reason = "the fixture holds `and_then`, whose closure moves what it owns into what it gives"
)]
fn results() {
    let held = Noisy("result map");
    println!(
        "{:?}",
        ok(1).map(move |value| value + u32::from(name(&held) == "x"))
    );
    let held = Noisy("result map uncalled");
    println!(
        "{:?}",
        err("e").map(move |value| value + u32::from(name(&held) == "x"))
    );
    let held = Noisy("map_err");
    println!(
        "{:?}",
        err("e").map_err(move |error| error.len() + name(&held).len())
    );
    let held = Noisy("result and_then moved");
    println!(
        "{:?}",
        ok(2).and_then(move |value| Ok::<u32, &str>(kept(held, value)))
    );
    let held = Noisy("result or_else");
    println!(
        "{:?}",
        err("e").or_else(move |_| Ok::<u32, &str>(u32::from(name(&held) == "x")))
    );
    let held = Noisy("then");
    println!("{:?}", true.then(move || name(&held).len()));
    let held = Noisy("then uncalled");
    println!("{:?}", false.then(move || name(&held).len()));
}

pub fn main() {
    options();
    either_closure();
    results();
}

#[expect(
    clippy::manual_inspect,
    reason = "the fixture holds `map`, whose closure panics while it owns what it captured"
)]
pub fn panic_case_map_panics() {
    let held = Noisy("panicking map");
    let _ = some(1).map(move |value| {
        if value > 0 {
            panic!("map of {}", name(&held));
        }
        value
    });
}

pub fn panic_case_uncalled_closure_then_panic() {
    let default = Noisy("left uncalled");
    let mapped = Noisy("panics");
    let _ = some(1).map_or_else(
        move || u32::from(name(&default).is_empty()),
        move |value| {
            if value > 0 {
                panic!("mapped {}", name(&mapped));
            }
            value
        },
    );
}
