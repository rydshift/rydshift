// Test file focused on Result<T, E> type handling
use std::result::Result;

pub fn test_basic_if_let_ok(result: Result<i32, String>) -> String {
    if let Ok(value) = result {
        format!("Success: {}", value)
    } else {
        "Failed".to_string()
    }
}

pub fn test_basic_if_let_err(result: Result<i32, String>) -> String {
    if let Err(error) = result {
        format!("Error: {}", error)
    } else {
        "Success".to_string()
    }
}

pub fn test_match_result_simple(result: Result<String, String>) -> String {
    match result {
        Ok(data) => format!("Got data: {}", data),
        Err(error) => format!("Got error: {}", error),
    }
}

pub fn test_match_result_with_guards(result: Result<i32, String>) -> String {
    match result {
        Ok(n) if n > 100 => "Large success".to_string(),
        Ok(n) if n > 0 => "Small success".to_string(),
        Ok(n) => format!("Zero or negative success: {}", n),
        Err(e) if e.contains("critical") => "Critical error".to_string(),
        Err(e) => format!("Regular error: {}", e),
    }
}

pub fn test_nested_result(result: Result<Result<i32, String>, String>) -> String {
    match result {
        Ok(Ok(value)) => format!("Nested success: {}", value),
        Ok(Err(inner_error)) => format!("Inner error: {}", inner_error),
        Err(outer_error) => format!("Outer error: {}", outer_error),
    }
}

pub fn test_result_with_tuple(result: Result<(i32, String), i32>) -> String {
    match result {
        Ok((number, text)) => format!("Success: {} and {}", number, text),
        Err(code) => format!("Error code: {}", code),
    }
}

pub fn test_result_with_struct(result: Result<User, String>) -> String {
    match result {
        Ok(User { name, age }) => format!("User: {} ({})", name, age),
        Err(error) => format!("Failed to get user: {}", error),
    }
}

pub struct User {
    pub name: String,
    pub age: i32,
}

pub fn test_result_chain_if_let(
    first: Result<i32, String>,
    second: Result<String, String>,
) -> String {
    if let Ok(num) = first {
        if let Ok(text) = second {
            format!("Both ok: {} and {}", num, text)
        } else {
            format!("First ok: {}", num)
        }
    } else {
        "First failed".to_string()
    }
}

pub fn test_result_parameter_destructuring_ok(result: Result<i32, String>) -> i32 {
    match result {
        Ok(value) => value * 2,
        Err(_) => 0,
    }
}

pub fn test_result_parameter_destructuring_err(result: Result<i32, String>) -> String {
    match result {
        Ok(_) => "Success".to_string(),
        Err(error) => format!("Error was: {}", error),
    }
}

pub fn test_result_unwrap_or(result: Result<i32, String>) -> i32 {
    match result {
        Ok(value) => value,
        Err(_) => 0,
    }
}

pub fn test_result_map_like(result: Result<String, String>) -> Result<usize, String> {
    match result {
        Ok(s) => Ok(s.len()),
        Err(e) => Err(e),
    }
}

pub fn test_result_and_then_like(result: Result<i32, String>) -> Result<String, String> {
    match result {
        Ok(n) if n > 0 => Ok(format!("Positive: {}", n)),
        Ok(_) => Err("Non-positive number".to_string()),
        Err(e) => Err(e),
    }
}

pub fn test_result_with_option(result: Result<Option<i32>, String>) -> String {
    match result {
        Ok(Some(value)) => format!("Got value: {}", value),
        Ok(None) => "Got None".to_string(),
        Err(error) => format!("Error: {}", error),
    }
}

pub fn test_multiple_result_match(
    first: Result<i32, String>,
    second: Result<i32, String>,
) -> String {
    match (first, second) {
        (Ok(a), Ok(b)) => format!("Both ok: {} and {}", a, b),
        (Ok(a), Err(e)) => format!("First ok: {}, second error: {}", a, e),
        (Err(e), Ok(b)) => format!("First error: {}, second ok: {}", e, b),
        (Err(e1), Err(e2)) => format!("Both errors: {} and {}", e1, e2),
    }
}

pub fn test_result_is_ok_err(result: Result<i32, String>) -> (bool, bool) {
    let is_ok = match result {
        Ok(_) => true,
        Err(_) => false,
    };

    let is_err = match result {
        Err(_) => true,
        Ok(_) => false,
    };

    (is_ok, is_err)
}

pub fn test_result_early_return(values: Vec<i32>) -> Result<i32, String> {
    for value in &values {
        if *value < 0 {
            return Err("Negative value found".to_string());
        }
    }
    Ok(values.iter().sum())
}

pub fn test_result_question_mark_like(
    first: Result<i32, String>,
    second: Result<i32, String>,
) -> Result<i32, String> {
    let a = match first {
        Ok(val) => val,
        Err(e) => return Err(e),
    };

    let b = match second {
        Ok(val) => val,
        Err(e) => return Err(e),
    };

    Ok(a + b)
}

pub fn test_result_with_custom_types(result: Result<SuccessData, ErrorData>) -> String {
    match result {
        Ok(SuccessData { value, message }) => {
            format!("Success: {} ({})", value, message)
        }
        Err(ErrorData { code, description }) => {
            format!("Error {}: {}", code, description)
        }
    }
}

pub struct SuccessData {
    pub value: i32,
    pub message: String,
}

pub struct ErrorData {
    pub code: i32,
    pub description: String,
}

pub fn main() {
    let ok_result: Result<i32, String> = Ok(42);
    let err_result: Result<i32, String> = Err("Something went wrong".to_string());

    println!("{}", test_basic_if_let_ok(ok_result));
    println!("{}", test_basic_if_let_err(err_result));
    println!("{}", test_match_result_simple(Ok("hello".to_string())));
    println!("{}", test_match_result_with_guards(Ok(150)));
    println!("{}", test_nested_result(Ok(Ok(10))));
    println!("{}", test_result_with_tuple(Ok((1, "world".to_string()))));
}
