pub fn add_two_numbers(first_number: i32, second_number: i32) -> i32 {
    first_number + second_number
}

pub fn calculate_discount_price(original_price: f64, discount_rate: f64) -> f64 {
    let discount_amount = original_price * discount_rate;

    original_price - discount_amount
}

pub fn get_user_display_name(first_name: String, last_name: String) -> String {
    let full_name = format!("{} {}", first_name, last_name);
    full_name
}

pub fn validate_email_format(email_address: String) -> bool {
    let has_at_symbol = email_address.contains('@');
    let has_dot = email_address.contains('.');
    has_at_symbol && has_dot
}

pub fn process_list_items(input_list: Vec<String>) -> Vec<String> {
    let mut processed_items = Vec::new();

    for current_item in input_list {
        let trimmed_item = current_item.trim().to_string();
        if !trimmed_item.is_empty() {
            processed_items.push(trimmed_item);
        }
    }

    processed_items
}

pub fn convert_temperature_units(celsius_temp: f64) -> f64 {
    (celsius_temp * 9.0 / 5.0) + 32.0
}

pub fn main() {
    println!("add_two_numbers(5, 3) = {:?}", add_two_numbers(5, 3));
    println!("add_two_numbers(-10, 7) = {:?}", add_two_numbers(-10, 7));
    println!(
        "calculate_discount_price(100.0, 0.1) = {:?}",
        calculate_discount_price(100.0, 0.1)
    );
    println!(
        "calculate_discount_price(200.0, 0.25) = {:?}",
        calculate_discount_price(200.0, 0.25)
    );
    println!(
        "get_user_display_name(John, Doe) = {:?}",
        get_user_display_name("John".to_string(), "Doe".to_string())
    );
    for email in ["user@example.com", "userexample.com", "user@examplecom", ""] {
        println!(
            "validate_email_format({email:?}) = {:?}",
            validate_email_format(email.to_string())
        );
    }
    println!(
        "process_list_items(...) = {:?}",
        process_list_items(vec![
            " first ".to_string(),
            " ".to_string(),
            "second".to_string()
        ])
    );
    println!(
        "process_list_items(empty) = {:?}",
        process_list_items(Vec::new())
    );
    println!(
        "convert_temperature_units(0.0) = {:?}",
        convert_temperature_units(0.0)
    );
    println!(
        "convert_temperature_units(100.0) = {:?}",
        convert_temperature_units(100.0)
    );
}
