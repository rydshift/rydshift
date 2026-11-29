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

pub fn test_match_guard_let(left: Option<i32>, right: Option<i32>) -> String {
    match left {
        Some(first)
            if let Some(second) = right
                && first < second =>
        {
            format!("ordered: {first} {second}")
        }
        Some(first) => format!("one: {first}"),
        None => "none".to_string(),
    }
}

pub fn main() {
    for value in [Some(42), None] {
        println!(
            "test_basic_if_let({value:?}) = {:?}",
            test_basic_if_let(value)
        );
    }
    for result in [Ok("yes".to_string()), Err("no".to_string())] {
        println!(
            "test_if_let_result(result) = {:?}",
            test_if_let_result(result)
        );
    }
    for color in [
        Color::Red,
        Color::Green,
        Color::Blue,
        Color::Rgb(1, 2, 3),
        Color::Named {
            name: "navy".to_string(),
        },
    ] {
        println!("test_if_let_enum(color) = {:?}", test_if_let_enum(color));
    }
    for point in [Some((3, 4)), None] {
        println!(
            "test_if_let_tuple({point:?}) = {:?}",
            test_if_let_tuple(point)
        );
    }
    println!(
        "test_if_let_struct(Some) = {:?}",
        test_if_let_struct(Some(Point { x: 3, y: 4 }))
    );
    println!("test_if_let_struct(None) = {:?}", test_if_let_struct(None));
    for user in [
        User {
            name: "Ada".to_string(),
            age: 30,
            email: Some("ada@example.com".to_string()),
        },
        User {
            name: "Lin".to_string(),
            age: 12,
            email: None,
        },
    ] {
        println!(
            "test_if_let_nested_struct(user) = {:?}",
            test_if_let_nested_struct(user)
        );
    }
    for result in [
        Ok(Some(Point { x: 1, y: 2 })),
        Ok(None),
        Err("bad".to_string()),
    ] {
        println!(
            "test_complex_if_let(result) = {:?}",
            test_complex_if_let(result)
        );
    }
    for value in [Some(5), Some(20), None] {
        println!(
            "test_if_let_with_additional_conditions({value:?}) = {:?}",
            test_if_let_with_additional_conditions(value)
        );
    }
    println!(
        "test_multiple_if_let_chains(all) = {:?}",
        test_multiple_if_let_chains(Some(1), Some("two".to_string()), Ok(true))
    );
    println!(
        "test_multiple_if_let_chains(two) = {:?}",
        test_multiple_if_let_chains(Some(1), Some("two".to_string()), Err("bad".to_string()))
    );
    println!(
        "test_multiple_if_let_chains(one) = {:?}",
        test_multiple_if_let_chains(Some(1), None, Ok(true))
    );
    println!(
        "test_multiple_if_let_chains(none) = {:?}",
        test_multiple_if_let_chains(None, None, Ok(true))
    );
    for user in [
        Some(User {
            name: "Adult".to_string(),
            age: 18,
            email: None,
        }),
        Some(User {
            name: "Minor".to_string(),
            age: 17,
            email: None,
        }),
        None,
    ] {
        println!(
            "test_if_let_with_guard_like_logic(user) = {:?}",
            test_if_let_with_guard_like_logic(user)
        );
    }
    println!(
        "test_if_let_destructuring_complex(valid) = {:?}",
        test_if_let_destructuring_complex(Some(("point".to_string(), Point { x: 1, y: 2 }, Ok(3))))
    );
    println!(
        "test_if_let_destructuring_complex(invalid) = {:?}",
        test_if_let_destructuring_complex(None)
    );
    println!(
        "test_if_let_with_mutable_binding(Some) = {:?}",
        test_if_let_with_mutable_binding(Some(vec![]))
    );
    println!(
        "test_if_let_with_mutable_binding(None) = {:?}",
        test_if_let_with_mutable_binding(None)
    );
    for value in [Ok(Some(4)), Ok(None), Err("bad".to_string())] {
        println!(
            "test_if_let_pattern_alternatives(value) = {:?}",
            test_if_let_pattern_alternatives(value)
        );
    }
    for pair in [
        (Some(3), Some(4)),
        (Some(5), Some(4)),
        (Some(3), None),
        (None, Some(4)),
    ] {
        println!(
            "test_match_guard_let({pair:?}) = {:?}",
            test_match_guard_let(pair.0, pair.1)
        );
    }
}
