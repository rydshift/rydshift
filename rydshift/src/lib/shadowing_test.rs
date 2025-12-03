// Test file for Rust variable shadowing support
// Tests that the transpiler correctly renames shadowed variables

/// Basic shadowing - same type
pub fn basic_shadow() -> i32 {
    let x = 5;
    let x = x + 10;
    let x = x * 2;
    x // Should be 30
}

/// Type-changing shadow (the classic Level 5 challenge)
pub fn type_shadow() -> i32 {
    let x = "5";
    let x = x.parse::<i32>().unwrap();
    let x = x + 5;
    x // Should be 10
}

/// Nested scope shadowing
pub fn nested_shadow() -> i32 {
    let x = 1;
    let result = {
        let x = 10;
        x
    };
    x + result // Should be 11 (outer x=1, result=10)
}

/// Closure captures before shadow
pub fn closure_shadow() -> i32 {
    let x = 5;
    let get_x = || x; // Captures original x
    let x = 100;
    get_x() + x // Should be 105 (closure has 5, x is 100)
}

/// Parameter shadowing
pub fn param_shadow(x: i32) -> i32 {
    let x = x * 2;
    let x = x + 1;
    x
}

/// For-loop variable shadowing
pub fn loop_shadow() -> i32 {
    let mut sum = 0;
    for x in [1, 2, 3] {
        let x = x * 10;
        sum += x;
    }
    sum // Should be 60
}

/// Multiple different variables shadowed
pub fn multi_shadow() -> i32 {
    let a = 1;
    let b = 2;
    let a = a + b; // a shadows to 3
    let b = a + b; // b shadows to 5
    let a = a + b; // a shadows to 8
    a + b // Should be 13
}

/// Shadowing in match arms
pub fn match_shadow(opt: Option<i32>) -> i32 {
    let x = 100;
    match opt {
        Some(x) => {
            let x = x + 1;
            x
        }
        None => x,
    }
}

/// Test runner
pub fn run_tests() {
    println!("basic_shadow: {}", basic_shadow()); // 30
    println!("type_shadow: {}", type_shadow()); // 10
    println!("nested_shadow: {}", nested_shadow()); // 11
    println!("closure_shadow: {}", closure_shadow()); // 105
    println!("param_shadow(5): {}", param_shadow(5)); // 11
    println!("loop_shadow: {}", loop_shadow()); // 60
    println!("multi_shadow: {}", multi_shadow()); // 13
    println!("match_shadow(Some(10)): {}", match_shadow(Some(10))); // 11
    println!("match_shadow(None): {}", match_shadow(None)); // 100
}
