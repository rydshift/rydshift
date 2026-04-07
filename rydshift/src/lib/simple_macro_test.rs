#![allow(warnings)]
pub fn test_panic() {
    panic!("This is a panic message");
}

pub fn test_assert() {
    assert!(true);
}

pub fn test_dbg() -> i32 {
    let x = 5;
    dbg!(x * 2)
}

pub fn test_unreachable() {
    if false {
        unreachable!();
    }
}

pub fn main() {
    test_assert();
    let result = test_dbg();
    println!("Result: {}", result);
}
