#![allow(warnings)]
// Test file to reproduce template literal and format string issues

pub struct TestUser {
    pub user_name: String,
    pub user_id: u32,
    pub email_address: String,
    pub is_active: bool,
    pub account_balance: f64,
}

impl TestUser {
    pub fn new(user_name: String, user_id: u32, email_address: String) -> Self {
        TestUser {
            user_name,
            user_id,
            email_address,
            is_active: true,
            account_balance: 0.0,
        }
    }

    pub fn get_display_name(&self) -> String {
        format!("User: {}", self.user_name)
    }

    pub fn get_user_id(&self) -> u32 {
        self.user_id
    }

    pub fn update_balance(&mut self, new_balance: f64) {
        self.account_balance = new_balance;
    }

    pub fn is_premium_user(&self) -> bool {
        self.account_balance > 100.0
    }
}

pub fn test_template_literal_issues() {
    let mut test_user = TestUser::new(
        "john_doe".to_string(),
        12345,
        "john@example.com".to_string(),
    );

    test_user.update_balance(250.75);

    let user_display_name = test_user.get_display_name();
    let current_user_id = test_user.get_user_id();
    let is_premium = test_user.is_premium_user();

    // These should have camelCase variables in template literals
    println!("User Info: {}", user_display_name);
    println!("ID: {}", current_user_id);
    println!("Premium Status: {}", is_premium);

    // These should convert snake_case variables to camelCase in template literals
    println!("User: {} (ID: {})", test_user.user_name, test_user.user_id);
    println!("Email: {}", test_user.email_address);
    println!("Active: {}", test_user.is_active);
    println!("Balance: ${:.2}", test_user.account_balance);

    // Method calls in template literals should be converted
    println!("Display: {}", test_user.get_display_name());
    println!("User ID: {}", test_user.get_user_id());
    println!("Is Premium: {}", test_user.is_premium_user());

    // Complex expressions in template literals
    println!(
        "Status: {} - Balance: ${:.2}",
        if test_user.is_active {
            "Active"
        } else {
            "Inactive"
        },
        test_user.account_balance
    );

    // Multiple variables and method calls
    println!(
        "Summary: {} ({}) has ${:.2} and is {}",
        test_user.get_display_name(),
        test_user.user_id,
        test_user.account_balance,
        if test_user.is_premium_user() {
            "premium"
        } else {
            "standard"
        }
    );
}

pub fn test_constructor_parameters() {
    // Constructor calls with snake_case parameters
    let user_one = TestUser::new(
        "alice_smith".to_string(),
        1001,
        "alice@test.com".to_string(),
    );
    let user_two = TestUser::new("bob_jones".to_string(), 1002, "bob@test.com".to_string());

    println!(
        "Created users: {} and {}",
        user_one.user_name, user_two.user_name
    );
}

pub fn test_format_string_edge_cases() {
    let base_price = 99.99;
    let tax_rate = 0.08;
    let final_price = base_price * (1.0 + tax_rate);

    // Format strings with precision specifiers
    println!("Base price: ${:.2}", base_price);
    println!("Tax rate: {:.1}%", tax_rate * 100.0);
    println!("Final price: ${:.2}", final_price);

    // Variables in format strings
    let product_name = "Premium Widget";
    let product_code = "PW-001";
    let stock_count = 42;

    println!("Product: {} (Code: {})", product_name, product_code);
    println!("Stock: {} units available", stock_count);
    println!("Price: ${:.2} per unit", base_price);
}

pub fn main() {
    test_template_literal_issues();
    test_constructor_parameters();
    test_format_string_edge_cases();
}
