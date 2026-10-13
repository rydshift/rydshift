pub fn panic_case_panic_macro() {
    panic!("This is a panic message");
}

pub fn test_assert() {
    assert!(std::hint::black_box(true));
}

pub fn test_dbg() -> i32 {
    let x = 5;
    dbg!(x * 2)
}

pub fn panic_case_unreachable_macro() {
    unreachable!();
}

pub fn main() {
    test_assert();
    let result = test_dbg();
    println!("test_assert() = {:?}", ());
    println!("test_dbg() = {:?}", result);
}
