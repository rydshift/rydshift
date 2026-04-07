#![allow(warnings)]
// Test file for console output functionality
pub fn test_basic_println() {
    println!();
    println!("Hello, world!");
    println!("This is a simple message");
}

pub fn test_println_with_variables() {
    let name = "Alice";
    let age = 30;
    let score = 95.5;

    println!("Name: {}", name);
    println!("Age: {}", age);
    println!("Score: {}", score);
    println!("User {} is {} years old with score {}", name, age, score);
}

pub fn test_println_with_expressions() {
    let x = 10;
    let y = 20;

    println!("x + y = {}", x + y);
    println!("x * y = {}", x * y);
    println!(
        "Result: {}",
        if x > y {
            "x is greater"
        } else {
            "y is greater"
        }
    );
}

pub fn test_print_without_newline() {
    print!("This is ");
    print!("printed ");
    print!("without newlines");
}

pub fn test_eprintln_error_output() {
    eprintln!("This is an error message");
    eprintln!("Error code: {}", 404);
    eprintln!("Failed to process: user_data.json");
}

pub fn test_complex_formatting() {
    let user_name = "Bob";
    let user_id = 12345;
    let is_active = true;
    let balance = 1250.75;

    println!("User Profile:");
    println!("  ID: {}", user_id);
    println!("  Name: {}", user_name);
    println!("  Active: {}", is_active);
    println!("  Balance: ${:.2}", balance);
}

pub struct User {
    pub name: String,
    pub age: i32,
    pub email: String,
}

pub fn test_println_with_structs() {
    let user = User {
        name: "Charlie".to_string(),
        age: 25,
        email: "charlie@example.com".to_string(),
    };

    println!("User: {} ({}) - {}", user.name, user.age, user.email);
}

pub fn test_println_with_arrays_and_vectors() {
    let numbers = [1, 2, 3, 4, 5];
    let names = vec!["Alice", "Bob", "Charlie"];

    println!("Numbers array: {:?}", numbers);
    println!("Names vector: {:?}", names);

    for (i, name) in names.iter().enumerate() {
        println!("  {}: {}", i, name);
    }
}

pub fn test_debug_output() {
    let point = (10, 20);
    let maybe_value: Option<i32> = Some(42);
    let result: Result<String, String> = Ok("success".to_string());

    println!("Point: {:?}", point);
    println!("Maybe value: {:?}", maybe_value);
    println!("Result: {:?}", result);
}

pub fn test_mixed_console_methods() {
    println!("Starting process...");
    print!("Loading");

    for i in 1..=3 {
        print!(".");
        println!(" Step {}", i);
    }

    println!("Process completed successfully!");
    eprintln!("Warning: Some non-critical errors occurred");
}

pub fn main() {
    test_basic_println();
    test_println_with_variables();
    test_println_with_expressions();
    test_print_without_newline();
    test_eprintln_error_output();
    test_complex_formatting();
    test_println_with_structs();
    test_println_with_arrays_and_vectors();
    test_debug_output();
    test_mixed_console_methods();
}
