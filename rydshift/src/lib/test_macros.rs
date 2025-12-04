#![allow(warnings)]
pub fn test_panic_macros() {
    panic!("This is a panic message");
}

pub fn test_assert_macros(x: i32, y: i32) {
    assert!(x > 0);
    assert!(x < y, "x should be less than y");
}

pub fn test_dbg_macros(value: i32) -> i32 {
    let result = dbg!(value * 2);
    dbg!(result, value);
    result
}

pub fn test_unreachable_macros() {
    if false {
        unreachable!();
    }
    if true {
        return;
    }
    unreachable!("This should never be reached");
}

pub fn main() {
    let x = 5;
    let _y = 10;

    // Test assert
    assert!(x > 0);

    // Test dbg
    let doubled = dbg!(x * 2);

    // Test conditional panic
    if x < 0 {
        panic!("x cannot be negative");
    }

    println!("All tests passed, x = {}, doubled = {}", x, doubled);
}
