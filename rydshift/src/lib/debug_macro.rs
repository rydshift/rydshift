#![allow(warnings)]
// Simple test case to debug macro processing issues

pub struct TestStruct {
    pub field_name: String,
    pub number_value: i32,
    pub is_enabled: bool,
}

impl TestStruct {
    pub fn get_field_name(&self) -> String {
        self.field_name.clone()
    }

    pub fn get_number(&self) -> i32 {
        self.number_value
    }
}

pub fn test_simple_variables() {
    let user_name = "Alice";
    let user_age = 30;
    let account_balance = 150.75;

    // Simple variable in template literal
    println!("Name: {}", user_name);
    println!("Age: {}", user_age);
    println!("Balance: {}", account_balance);
}

pub fn test_precision_formatting() {
    let price_value = 99.99;
    let tax_rate = 0.08;

    // Format with precision
    println!("Price: ${:.2}", price_value);
    println!("Tax: {:.1}%", tax_rate);
}

pub fn test_struct_fields() {
    let test_obj = TestStruct {
        field_name: "test".to_string(),
        number_value: 42,
        is_enabled: true,
    };

    // Field access
    println!("Field: {}", test_obj.field_name);
    println!("Number: {}", test_obj.number_value);
    println!("Enabled: {}", test_obj.is_enabled);
}

pub fn test_method_calls() {
    let test_obj = TestStruct {
        field_name: "test".to_string(),
        number_value: 42,
        is_enabled: true,
    };

    // Method calls
    println!("Name: {}", test_obj.get_field_name());
    println!("Number: {}", test_obj.get_number());
}

pub fn test_multiple_args() {
    let first_name = "John";
    let last_name = "Doe";
    let user_id = 123;

    // Multiple arguments
    println!("User: {} {} (ID: {})", first_name, last_name, user_id);
}

pub fn main() {
    test_simple_variables();
    test_precision_formatting();
    test_struct_fields();
    test_method_calls();
    test_multiple_args();
}
