pub fn panic_case_panic_macro() {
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

pub fn panic_case_assert_failure() {
    test_assert_macros(10, 5);
}

pub fn panic_case_unreachable_macro() {
    unreachable!("This should never be reached");
}

pub fn main() {
    let x = 5;
    let y = 10;

    // Test assert
    assert!(x > 0);
    test_assert_macros(x, y);

    // Test dbg
    let doubled = dbg!(x * 2);

    println!("All tests passed, x = {}, doubled = {}", x, doubled);
    println!("test_dbg_macros(42) = {:?}", test_dbg_macros(42));
    test_unreachable_macros();
    println!("test_unreachable_macros() = {:?}", ());
}
