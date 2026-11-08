//! The methods of `bool`, `Option` and `Result` that drop what they do not hand on: a fallback
//! that is not needed, a payload a filter rejects, the half of a result `ok` or `err` discards,
//! the value with no partner in `zip` and both values `xor` refuses. A closure that owns a value
//! is dropped where Rust drops it, called or not.

use std::cmp::Ordering;

#[derive(Debug)]
struct Noisy {
    name: &'static str,
    panic: bool,
}

impl Noisy {
    fn quiet(name: &'static str) -> Self {
        Self { name, panic: false }
    }

    fn panicking(name: &'static str) -> Self {
        Self { name, panic: true }
    }
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.name);
        if self.panic {
            panic!("drop {} panics", self.name);
        }
    }
}

fn some(name: &'static str) -> Option<Noisy> {
    Some(Noisy::quiet(name))
}

fn ok(name: &'static str) -> Result<Noisy, Noisy> {
    Ok(Noisy::quiet(name))
}

fn err(name: &'static str) -> Result<Noisy, Noisy> {
    Err(Noisy::quiet(name))
}

fn named(value: Option<Noisy>) -> &'static str {
    value.as_ref().map_or("none", |value| value.name)
}

#[expect(
    clippy::unnecessary_literal_unwrap,
    reason = "the fixture holds what a fallback of a known option drops"
)]
#[expect(
    clippy::map_or_identity,
    reason = "the fixture holds what a fallback of a known option drops"
)]
fn fallbacks() {
    let chosen = true.then_some(Noisy::quiet("then_some kept"));
    println!("then_some gave {}", named(chosen));
    let refused = false.then_some(Noisy::quiet("then_some refused"));
    println!("then_some gave {}", named(refused));
    let either = some("or first").or(some("or unused"));
    println!("or gave {}", named(either));
    let either = None.or(some("or second"));
    println!("or gave {}", named(either));
    let value = some("unwrap_or value").unwrap_or(Noisy::quiet("unwrap_or unused"));
    println!("unwrap_or gave {}", value.name);
    let value = None.unwrap_or(Noisy::quiet("unwrap_or fallback"));
    println!("unwrap_or gave {}", value.name);
    let result = some("ok_or value").ok_or(Noisy::quiet("ok_or unused error"));
    println!("ok_or gave ok {}", result.is_ok());
    let result: Result<Noisy, Noisy> = None.ok_or(Noisy::quiet("ok_or error"));
    println!("ok_or gave ok {}", result.is_ok());
    let name = some("map_or value").map_or(Noisy::quiet("map_or unused"), |value| {
        Noisy::quiet(if value.name.is_empty() {
            "empty"
        } else {
            "map_or mapped"
        })
    });
    println!("map_or gave {}", name.name);
    let name = None.map_or(Noisy::quiet("map_or fallback"), |value: Noisy| value);
    println!("map_or gave {}", name.name);
}

fn parts() {
    let kept = some("filter kept").filter(|value| value.name.ends_with("kept"));
    println!("filter gave {}", named(kept));
    let rejected = some("filter rejected").filter(|value| value.name.ends_with("kept"));
    println!("filter gave {}", named(rejected));
    let value = ok("ok value").ok();
    println!("ok gave {}", named(value));
    let value = err("ok error").ok();
    println!("ok gave {}", named(value));
    let error = err("err error").err();
    println!("err gave {}", named(error));
    let error = ok("err value").err();
    println!("err gave {}", named(error));
    let value = ok("result unwrap_or value").unwrap_or(Noisy::quiet("result unwrap_or unused"));
    println!("result unwrap_or gave {}", value.name);
    let value = err("result unwrap_or error").unwrap_or(Noisy::quiet("result unwrap_or fallback"));
    println!("result unwrap_or gave {}", value.name);
}

#[expect(
    clippy::option_zip_none,
    reason = "the fixture holds what a zip with no partner drops"
)]
fn pairs() {
    let pair = some("zip left").zip(some("zip right"));
    println!("zip gave a pair {}", pair.is_some());
    drop(pair);
    let pair = some("zip alone left").zip(None::<Noisy>);
    println!("zip gave a pair {}", pair.is_some());
    let pair = None::<Noisy>.zip(some("zip alone right"));
    println!("zip gave a pair {}", pair.is_some());
    let one = some("xor only").xor(None);
    println!("xor gave {}", named(one));
    let none = some("xor first").xor(some("xor second"));
    println!("xor gave {}", named(none));
    let one = None.xor(some("xor other"));
    println!("xor gave {}", named(one));
}

/// A value a closure owns, which says when it is dropped.
struct Held(&'static str);

impl Drop for Held {
    fn drop(&mut self) {
        println!("drop held {}", self.0);
    }
}

fn closures() {
    let held = Held("map_or_else fallback");
    let other = Held("map_or_else map");
    let value = ok("map_or_else value").map_or_else(
        move |error| {
            let _ = &held;
            error
        },
        move |value| {
            let _ = &other;
            value
        },
    );
    println!("map_or_else gave {}", value.name);
    let held = Held("unwrap_or_else uncalled");
    let value = ok("unwrap_or_else value").unwrap_or_else(move |error| {
        let _ = &held;
        error
    });
    println!("unwrap_or_else gave {}", value.name);
    let held = Held("unwrap_or_else called");
    let value = err("unwrap_or_else error").unwrap_or_else(move |error| {
        let _ = &held;
        println!("recovering from {}", error.name);
        Noisy::quiet("unwrap_or_else recovered")
    });
    println!("unwrap_or_else gave {}", value.name);
    let held = Held("inspect");
    let inspected = some("inspected").inspect(move |value| {
        let _ = &held;
        println!("inspecting {}", value.name);
    });
    println!("inspect gave {}", named(inspected));
    let held = Held("inspect uncalled");
    let inspected = None::<Noisy>.inspect(move |value| {
        let _ = &held;
        println!("inspecting {}", value.name);
    });
    println!("inspect gave {}", named(inspected));
    let held = Held("result inspect");
    let inspected = ok("result inspected").inspect(move |value| {
        let _ = &held;
        println!("inspecting {}", value.name);
    });
    println!("result inspect gave ok {}", inspected.is_ok());
    let held = Held("inspect_err uncalled");
    let inspected = ok("inspect_err value").inspect_err(move |error| {
        let _ = &held;
        println!("inspecting {}", error.name);
    });
    println!("inspect_err gave ok {}", inspected.is_ok());
    let held = Held("is_ok_and");
    let passed = ok("is_ok_and value").is_ok_and(move |value| {
        let _ = &held;
        value.name.ends_with("value")
    });
    println!("is_ok_and gave {passed}");
    let held = Held("is_ok_and uncalled");
    let passed = err("is_ok_and error").is_ok_and(move |value| {
        let _ = &held;
        value.name.ends_with("value")
    });
    println!("is_ok_and gave {passed}");
    let held = Held("filter predicate");
    let kept = some("filter by owning closure").filter(move |value| {
        let _ = &held;
        value.name.is_empty()
    });
    println!("filter gave {}", named(kept));
    let held = Held("then_with");
    let order = Ordering::Equal.then_with(move || {
        let _ = &held;
        Ordering::Less
    });
    println!("then_with gave {order:?}");
    let held = Held("then_with uncalled");
    let order = Ordering::Greater.then_with(move || {
        let _ = &held;
        Ordering::Less
    });
    println!("then_with gave {order:?}");
}

pub fn main() {
    fallbacks();
    parts();
    pairs();
    closures();
}

pub fn panic_case_then_some_refused_drop_panics() {
    let _refused = false.then_some(Noisy::panicking("then_some refused panics"));
}

pub fn panic_case_or_unused_drop_panics() {
    let _either = some("or first kept").or(Some(Noisy::panicking("or unused panics")));
}

pub fn panic_case_unwrap_or_unused_drop_panics() {
    let _value =
        some("unwrap_or value kept").unwrap_or(Noisy::panicking("unwrap_or unused panics"));
}

pub fn panic_case_ok_or_unused_drop_panics() {
    let _result = some("ok_or value kept").ok_or(Noisy::panicking("ok_or unused panics"));
}

pub fn panic_case_map_or_closure_panics() {
    let _value = some("map_or value handed").map_or(Noisy::quiet("map_or fallback held"), |_| {
        panic!("map_or closure panics")
    });
}

#[expect(
    clippy::map_or_identity,
    reason = "the fixture holds the drop of the fallback map_or does not need"
)]
pub fn panic_case_map_or_unused_drop_panics() {
    let _value =
        some("map_or value mapped").map_or(Noisy::panicking("map_or unused panics"), |value| value);
}

#[expect(
    clippy::some_filter,
    reason = "the fixture holds the drop of the payload filter rejects"
)]
pub fn panic_case_filter_rejected_drop_panics() {
    let _rejected = Some(Noisy::panicking("filter rejected panics")).filter(|_| false);
}

pub fn panic_case_filter_predicate_panics() {
    let held = Held("filter predicate panicking");
    let _kept = some("filter value held").filter(move |_| {
        let _ = &held;
        panic!("filter predicate panics")
    });
}

pub fn panic_case_ok_discarded_error_panics() {
    let failed: Result<Noisy, Noisy> = Err(Noisy::panicking("ok error panics"));
    let _value = failed.ok();
}

pub fn panic_case_err_discarded_value_panics() {
    let succeeded: Result<Noisy, Noisy> = Ok(Noisy::panicking("err value panics"));
    let _error = succeeded.err();
}

#[expect(
    clippy::unnecessary_literal_unwrap,
    reason = "the fixture holds the drop of the error unwrap_or discards"
)]
pub fn panic_case_result_unwrap_or_error_drop_panics() {
    let failed: Result<Noisy, Noisy> = Err(Noisy::panicking("result unwrap_or error panics"));
    let _value = failed.unwrap_or(Noisy::quiet("result unwrap_or fallback returned"));
}

#[expect(
    clippy::option_zip_none,
    reason = "the fixture holds the drop of the value zip finds no partner for"
)]
pub fn panic_case_zip_alone_drop_panics() {
    let _pair = Some(Noisy::panicking("zip alone panics")).zip(None::<Noisy>);
}

pub fn panic_case_xor_both_first_drop_panics() {
    let _none = Some(Noisy::panicking("xor first panics")).xor(some("xor second dropped"));
}

pub fn panic_case_unwrap_or_else_closure_panics() {
    let held = Held("unwrap_or_else panicking");
    let _value = err("unwrap_or_else error handed").unwrap_or_else(move |_| {
        let _ = &held;
        panic!("unwrap_or_else closure panics")
    });
}

pub fn panic_case_map_or_else_map_panics() {
    let held = Held("map_or_else fallback held");
    let other = Held("map_or_else map panicking");
    let _value = ok("map_or_else value handed").map_or_else(
        move |error| {
            let _ = &held;
            error
        },
        move |_| -> Noisy {
            let _ = &other;
            panic!("map_or_else map panics")
        },
    );
}

pub fn panic_case_then_with_panics() {
    let held = Held("then_with panicking");
    let _order = Ordering::Equal.then_with(move || -> Ordering {
        let _ = &held;
        panic!("then_with panics")
    });
}
