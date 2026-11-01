use std::panic::Location;

fn one() -> u8 {
    1
}

macro_rules! panic_from_macro {
    () => {
        panic!("panic from macro")
    };
}

pub fn panic_case_tab_and_wide_before_panic() {
    let _wide = "界";
    panic!("tab and wide character");
}

pub fn panic_case_inside_macro() {
    panic_from_macro!();
}

pub fn panic_case_method_call_spread_over_lines() {
    let _found = [1_u8, 2, 3]
        .iter()
        .copied()
        .find(|value| *value > 5)
        .expect("method call spread over lines");
}

pub fn panic_case_assign_add_overflow() {
    let mut value = u8::MAX;
    value += one();
    println!("{value}");
}

pub fn panic_case_index_out_of_bounds() {
    let values = [0_u8];
    println!("{}", values[usize::from(one())]);
}

#[expect(
    clippy::unnecessary_literal_unwrap,
    reason = "the fixture holds where an `unwrap` of `None` reports its panic"
)]
pub fn panic_case_unwrap_none() {
    let _value = None::<u8>.unwrap();
}

#[expect(
    clippy::unnecessary_literal_unwrap,
    reason = "the fixture holds where an `expect` of `None` reports its panic"
)]
pub fn panic_case_expect_none() {
    let _value = None::<u8>.expect("expected a value");
}

#[track_caller]
fn tracked_leaf() {
    let caller = Location::caller();
    println!("{}:{}:{}", caller.file(), caller.line(), caller.column());
    panic!("tracked leaf");
}

#[track_caller]
fn tracked_middle() {
    tracked_leaf();
}

pub fn panic_case_nested_track_caller() {
    tracked_middle();
}

pub fn panic_case_track_caller_function_pointer() {
    let called: fn() = tracked_leaf;
    called();
}

#[track_caller]
fn tracked_with_closure() {
    let closure = || panic!("closure in tracked function");
    closure();
}

pub fn panic_case_closure_inside_track_caller() {
    tracked_with_closure();
}

pub fn main() {
    let caller = Location::caller();
    println!("{}:{}:{}", caller.file(), caller.line(), caller.column());
}

pub fn panic_case_hook_info_location() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(|info| {
        if let Some(location) = info.location() {
            println!(
                "{}:{}:{}",
                location.file(),
                location.line(),
                location.column()
            );
        }
    }));
    let _caught = std::panic::catch_unwind(|| panic!("caught by the fixture"));
    std::panic::set_hook(previous);
}

pub fn panic_case_sum_overflow() {
    let _sum = [u8::MAX, one()].into_iter().sum::<u8>();
}
