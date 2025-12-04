#![allow(warnings)]
// Simple debug test to isolate macro parsing issues

pub fn test_single_variable() {
    let user_name = "Alice";
    println!("Name: {}", user_name);
}

pub fn test_precision() {
    let price = 99.99;
    println!("Price: ${:.2}", price);
}

pub fn test_two_variables() {
    let first_name = "John";
    let last_name = "Doe";
    println!("User: {} {}", first_name, last_name);
}

pub struct SimpleStruct {
    pub field_name: String,
}

impl SimpleStruct {
    pub fn get_name(&self) -> String {
        self.field_name.clone()
    }
}

pub fn test_field_access() {
    let obj = SimpleStruct {
        field_name: "test".to_string(),
    };
    println!("Field: {}", obj.field_name);
}

pub fn test_method_call() {
    let obj = SimpleStruct {
        field_name: "test".to_string(),
    };
    println!("Method: {}", obj.get_name());
}

pub fn main() {
    test_single_variable();
    test_precision();
    test_two_variables();
    test_field_access();
    test_method_call();
}
