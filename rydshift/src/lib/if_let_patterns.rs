#![allow(warnings)]
// Test file for if let pattern compilation
use std::option::Option;
use std::result::Result;

pub enum Color {
    Red,
    Green,
    Blue,
    Rgb(u8, u8, u8),
    Named { name: String },
}

pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub struct User {
    pub name: String,
    pub age: i32,
    pub email: Option<String>,
}

pub fn test_basic_if_let(maybe_value: Option<i32>) -> String {
    if let Some(value) = maybe_value {
        format!("Got value: {}", value)
    } else {
        "No value".to_string()
    }
}

pub fn test_if_let_result(result: Result<String, String>) -> String {
    if let Ok(success) = result {
        format!("Success: {}", success)
    } else {
        "Failed".to_string()
    }
}

pub fn test_if_let_enum(color: Color) -> String {
    if let Color::Rgb(r, g, b) = color {
        format!("RGB color: ({}, {}, {})", r, g, b)
    } else if let Color::Named { name } = color {
        format!("Named color: {}", name)
    } else {
        "Basic color".to_string()
    }
}

pub fn test_if_let_tuple(point_tuple: Option<(i32, i32)>) -> String {
    if let Some((x, y)) = point_tuple {
        format!("Point at ({}, {})", x, y)
    } else {
        "No point".to_string()
    }
}

pub fn test_if_let_struct(maybe_point: Option<Point>) -> String {
    if let Some(Point { x, y }) = maybe_point {
        format!("Point with coordinates x={}, y={}", x, y)
    } else {
        "No point available".to_string()
    }
}

pub fn test_if_let_nested_struct(user: User) -> String {
    if let Some(email) = user.email {
        format!("User {} has email: {}", user.name, email)
    } else {
        format!("User {} has no email", user.name)
    }
}

pub fn test_complex_if_let(result: Result<Option<Point>, String>) -> String {
    if let Ok(Some(Point { x, y })) = result {
        format!("Successfully got point at ({}, {})", x, y)
    } else if let Ok(None) = result {
        "Successfully got no point".to_string()
    } else if let Err(error) = result {
        format!("Error occurred: {}", error)
    } else {
        "Unknown state".to_string()
    }
}

pub fn test_if_let_with_additional_conditions(maybe_value: Option<i32>) -> String {
    if let Some(value) = maybe_value {
        if value > 10 {
            format!("Large value: {}", value)
        } else {
            format!("Small value: {}", value)
        }
    } else {
        "No value to check".to_string()
    }
}

pub fn test_multiple_if_let_chains(
    first: Option<i32>,
    second: Option<String>,
    third: Result<bool, String>,
) -> String {
    if let Some(num) = first {
        if let Some(text) = second {
            if let Ok(flag) = third {
                format!("All values: {}, {}, {}", num, text, flag)
            } else {
                format!("First two values: {}, {}", num, text)
            }
        } else {
            format!("Only first value: {}", num)
        }
    } else {
        "No values available".to_string()
    }
}

pub fn test_if_let_with_guard_like_logic(maybe_user: Option<User>) -> String {
    if let Some(user) = maybe_user {
        if user.age >= 18 {
            format!("Adult user: {}", user.name)
        } else {
            format!("Minor user: {}", user.name)
        }
    } else {
        "No user".to_string()
    }
}

pub fn test_if_let_destructuring_complex(
    data: Option<(String, Point, Result<i32, String>)>,
) -> String {
    if let Some((name, Point { x, y }, Ok(value))) = data {
        format!(
            "Complex data: {} at ({}, {}) with value {}",
            name, x, y, value
        )
    } else {
        "Invalid or incomplete data".to_string()
    }
}

pub fn test_if_let_with_mutable_binding(mut maybe_vec: Option<Vec<i32>>) -> i32 {
    if let Some(ref mut vec) = maybe_vec {
        vec.push(42);
        vec.len() as i32
    } else {
        0
    }
}

pub fn test_if_let_pattern_alternatives(value: Result<Option<i32>, String>) -> String {
    if let Ok(Some(n)) = value {
        format!("Got number: {}", n)
    } else if let Ok(None) = value {
        "Got empty option".to_string()
    } else {
        "Got error".to_string()
    }
}
