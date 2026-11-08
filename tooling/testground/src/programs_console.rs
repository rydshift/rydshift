//! Covers: fixtures::console_test, fixtures::debug_macro, fixtures::simple_debug.
//! The console: an empty line, text without a newline, the error stream, and the `Display` and
//! `Debug` of the basic values a program prints.

pub fn main() {
    println!();
    print!("partial ");
    print!("line");
    println!(" ends");
    eprintln!("stderr: {}", 404);
    let (name, age, active, balance, score) = ("text", 30, true, 1250.75, 95.5);
    println!("display: {name} {age} {active} {balance:.2} {score}");
    println!("debug: {:?} {:?} {:?}", [1, 2, 3], vec!["a", "b"], (10, 20));
    let some: Option<i32> = Some(42);
    let ok: Result<String, String> = Ok("success".to_owned());
    println!("enums: {some:?} {ok:?}");
    let record = Record {
        field_name: "test".to_owned(),
        number_value: 42,
        is_enabled: true,
    };
    let (first_name, last_name, user_id) = ("John", "Doe", 123);
    println!(
        "Field: {} Number: {} Enabled: {}",
        record.field_name, record.number_value, record.is_enabled
    );
    println!(
        "Name: {} User: {first_name} {last_name} (ID: {user_id})",
        record.field_name()
    );
}

struct Record {
    field_name: String,
    number_value: i32,
    is_enabled: bool,
}

impl Record {
    fn field_name(&self) -> String {
        self.field_name.clone()
    }
}
