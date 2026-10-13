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
    result.unwrap_or_default()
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
    let is_ok = result.is_ok();

    let is_err = result.is_err();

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
    let a = first?;

    let b = second?;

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
    for result in [Ok(42), Err("failed".to_string())] {
        println!(
            "test_basic_if_let_ok(result) = {:?}",
            test_basic_if_let_ok(result.clone())
        );
        println!(
            "test_basic_if_let_err(result) = {:?}",
            test_basic_if_let_err(result.clone())
        );
        println!(
            "test_result_parameter_destructuring_ok(result) = {:?}",
            test_result_parameter_destructuring_ok(result.clone())
        );
        println!(
            "test_result_parameter_destructuring_err(result) = {:?}",
            test_result_parameter_destructuring_err(result.clone())
        );
        println!(
            "test_result_unwrap_or(result) = {:?}",
            test_result_unwrap_or(result.clone())
        );
        println!(
            "test_result_is_ok_err(result) = {:?}",
            test_result_is_ok_err(result)
        );
    }
    println!(
        "test_match_result_simple(Ok) = {:?}",
        test_match_result_simple(Ok("hello".to_string()))
    );
    println!(
        "test_match_result_simple(Err) = {:?}",
        test_match_result_simple(Err("oops".to_string()))
    );
    for result in [Ok(-1), Ok(0), Ok(50), Ok(150), Err("bad".to_string())] {
        println!(
            "test_match_result_with_guards(result) = {:?}",
            test_match_result_with_guards(result)
        );
    }
    for result in [
        Ok(Ok(10)),
        Ok(Err("inner".to_string())),
        Err("outer".to_string()),
    ] {
        println!(
            "test_nested_result(result) = {:?}",
            test_nested_result(result)
        );
    }
    println!(
        "test_result_with_tuple(Ok) = {:?}",
        test_result_with_tuple(Ok((1, "world".to_string())))
    );
    println!(
        "test_result_with_tuple(Err) = {:?}",
        test_result_with_tuple(Err(7))
    );
    println!(
        "test_result_with_struct(Ok) = {:?}",
        test_result_with_struct(Ok(User {
            name: "Ada".to_string(),
            age: 30
        }))
    );
    println!(
        "test_result_with_struct(Err) = {:?}",
        test_result_with_struct(Err("bad".to_string()))
    );
    println!(
        "test_result_chain_if_let(both) = {:?}",
        test_result_chain_if_let(Ok(10), Ok("world".to_string()))
    );
    println!(
        "test_result_chain_if_let(first) = {:?}",
        test_result_chain_if_let(Ok(10), Err("bad".to_string()))
    );
    println!(
        "test_result_chain_if_let(failed) = {:?}",
        test_result_chain_if_let(Err("bad".to_string()), Ok("world".to_string()))
    );
    println!(
        "test_result_map_like(Ok) = {:?}",
        test_result_map_like(Ok("hello".to_string()))
    );
    println!(
        "test_result_map_like(Err) = {:?}",
        test_result_map_like(Err("bad".to_string()))
    );
    for result in [Ok(2), Ok(-1), Err("bad".to_string())] {
        println!(
            "test_result_and_then_like(result) = {:?}",
            test_result_and_then_like(result)
        );
    }
    for result in [Ok(Some(3)), Ok(None), Err("bad".to_string())] {
        println!(
            "test_result_with_option(result) = {:?}",
            test_result_with_option(result)
        );
    }
    println!(
        "test_multiple_result_match(ok, ok) = {:?}",
        test_multiple_result_match(Ok(1), Ok(2))
    );
    println!(
        "test_multiple_result_match(ok, err) = {:?}",
        test_multiple_result_match(Ok(1), Err("second".to_string()))
    );
    println!(
        "test_multiple_result_match(err, ok) = {:?}",
        test_multiple_result_match(Err("first".to_string()), Ok(2))
    );
    println!(
        "test_result_early_return(values) = {:?}",
        test_result_early_return(vec![1, 2, 3])
    );
    println!(
        "test_result_early_return(negative) = {:?}",
        test_result_early_return(vec![1, -2, 3])
    );
    println!(
        "test_result_early_return(empty) = {:?}",
        test_result_early_return(Vec::new())
    );
    println!(
        "test_result_question_mark_like(ok, ok) = {:?}",
        test_result_question_mark_like(Ok(10), Ok(20))
    );
    println!(
        "test_result_question_mark_like(err, ok) = {:?}",
        test_result_question_mark_like(Err("first failed".to_string()), Ok(20))
    );
    println!(
        "test_result_question_mark_like(ok, err) = {:?}",
        test_result_question_mark_like(Ok(10), Err("second failed".to_string()))
    );
    println!(
        "test_result_with_custom_types(Ok) = {:?}",
        test_result_with_custom_types(Ok(SuccessData {
            value: 7,
            message: "yes".to_string()
        }))
    );
    println!(
        "test_result_with_custom_types(Err) = {:?}",
        test_result_with_custom_types(Err(ErrorData {
            code: 500,
            description: "no".to_string()
        }))
    );
}
