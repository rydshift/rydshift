#![allow(warnings)]
// Test file for match expression compilation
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

pub fn test_basic_match(value: i32) -> String {
    match value {
        0 => "zero".to_string(),
        1 => "one".to_string(),
        2 => "two".to_string(),
        _ => "other".to_string(),
    }
}

pub fn test_enum_match(color: Color) -> String {
    match color {
        Color::Red => "red".to_string(),
        Color::Green => "green".to_string(),
        Color::Blue => "blue".to_string(),
        Color::Rgb(r, g, b) => format!("rgb({}, {}, {})", r, g, b),
        Color::Named { name } => format!("named: {}", name),
    }
}

pub fn test_tuple_match(point: (i32, i32)) -> String {
    match point {
        (0, 0) => "origin".to_string(),
        (0, y) => format!("on y-axis at {}", y),
        (x, 0) => format!("on x-axis at {}", x),
        (x, y) => format!("point at ({}, {})", x, y),
    }
}

pub fn test_struct_match(point: Point) -> String {
    match point {
        Point { x: 0, y: 0 } => "origin".to_string(),
        Point { x: 0, y } => format!("on y-axis at {}", y),
        Point { x, y: 0 } => format!("on x-axis at {}", x),
        Point { x, y } => format!("point at ({}, {})", x, y),
    }
}

pub fn test_guard_clauses(value: i32) -> String {
    match value {
        x if x < 0 => "negative".to_string(),
        x if x == 0 => "zero".to_string(),
        x if x > 0 && x < 10 => "small positive".to_string(),
        x if x >= 10 => "large positive".to_string(),
        _ => "unknown".to_string(),
    }
}

pub fn test_range_match(value: i32) -> String {
    match value {
        1..=5 => "small".to_string(),
        6..=10 => "medium".to_string(),
        11..=20 => "large".to_string(),
        _ => "out of range".to_string(),
    }
}

pub fn test_or_patterns(value: char) -> String {
    match value {
        'a' | 'e' | 'i' | 'o' | 'u' => "vowel".to_string(),
        '0'..='9' => "digit".to_string(),
        'A'..='Z' | 'a'..='z' => "letter".to_string(),
        _ => "other".to_string(),
    }
}

pub fn test_nested_match(option_tuple: Option<(i32, i32)>) -> String {
    match option_tuple {
        None => "no value".to_string(),
        Some((0, 0)) => "origin".to_string(),
        Some((x, y)) if x == y => format!("diagonal at {}", x),
        Some((x, y)) => format!("point at ({}, {})", x, y),
    }
}

pub fn test_complex_enum_match(result: Result<Point, String>) -> String {
    match result {
        Ok(Point { x: 0, y: 0 }) => "successful origin".to_string(),
        Ok(Point { x, y }) if x > 0 && y > 0 => "successful positive quadrant".to_string(),
        Ok(point) => format!("successful point at ({}, {})", point.x, point.y),
        Err(msg) => format!("error: {}", msg),
    }
}

pub fn test_wildcard_with_binding(values: (i32, i32, i32)) -> i32 {
    match values {
        (x, _, _) if x > 10 => x,
        (_, y, _) if y > 10 => y,
        (_, _, z) if z > 10 => z,
        (x, y, z) => x + y + z,
    }
}
