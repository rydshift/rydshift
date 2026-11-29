// Test file for function parameter destructuring patterns

pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub struct User {
    pub name: String,
    pub age: i32,
    pub email: Option<String>,
}

pub struct Rectangle {
    pub top_left: Point,
    pub bottom_right: Point,
}

pub enum Color {
    Red,
    Green,
    Blue,
    Rgb(u8, u8, u8),
    Named { name: String },
}

// Basic tuple destructuring
pub fn test_tuple_params((x, y): (i32, i32)) -> i32 {
    x + y
}

// Basic struct destructuring
pub fn test_struct_params(Point { x, y }: Point) -> i32 {
    x * y
}

// Mixed parameters with destructuring
pub fn test_mixed_params(name: String, Point { x, y }: Point, age: i32) -> String {
    format!("{} is {} years old and lives at ({}, {})", name, age, x, y)
}

// Nested tuple destructuring
pub fn test_nested_tuple_params(((a, b), (c, d)): ((i32, i32), (i32, i32))) -> i32 {
    a + b + c + d
}

// Nested struct destructuring
pub fn test_nested_struct_params(
    Rectangle {
        top_left: Point { x: x1, y: y1 },
        bottom_right: Point { x: x2, y: y2 },
    }: Rectangle,
) -> i32 {
    (x2 - x1) * (y2 - y1)
}

// Struct with renamed fields
pub fn test_struct_renamed_params(
    Point {
        x: width,
        y: height,
    }: Point,
) -> i32 {
    width * height
}

// Tuple struct destructuring - fixed to handle all cases
pub fn test_tuple_struct_params(color: Color) -> u8 {
    match color {
        Color::Rgb(r, g, b) => (r + g + b) / 3,
        _ => 0, // Default case for other colors
    }
}

// Complex nested destructuring
pub fn test_complex_nested_params(
    (User { name, age, email }, Point { x, y }): (User, Point),
) -> String {
    match email {
        Some(email_addr) => format!("{} ({}) at ({}, {}) - {}", name, age, x, y, email_addr),
        None => format!("{} ({}) at ({}, {})", name, age, x, y),
    }
}

// Multiple tuple parameters
pub fn test_multiple_tuple_params((a, b): (i32, i32), (c, d): (i32, i32)) -> i32 {
    a * c + b * d
}

// Multiple struct parameters
pub fn test_multiple_struct_params(
    Point { x: x1, y: y1 }: Point,
    Point { x: x2, y: y2 }: Point,
) -> f64 {
    let dx = (x2 - x1) as f64;
    let dy = (y2 - y1) as f64;
    (dx * dx + dy * dy).sqrt()
}

// Partial destructuring with ignored fields
pub fn test_partial_destructuring(Point { x, .. }: Point) -> i32 {
    x * 2
}

// Array/slice destructuring
pub fn test_array_destructuring([first, second, third]: [i32; 3]) -> i32 {
    first + second + third
}

// Slice pattern destructuring - fixed to handle empty slices
pub fn test_slice_pattern_destructuring(slice: &[i32]) -> i32 {
    match slice {
        [first, rest @ ..] => first + rest.len() as i32,
        _ => 0, // Handle empty slice case
    }
}

// Reference destructuring
pub fn test_reference_destructuring(&Point { x, y }: &Point) -> i32 {
    x + y
}

// Mutable reference destructuring - fixed dereferencing issue
pub fn test_mut_reference_destructuring(point: &mut Point) -> i32 {
    point.x += 1;
    point.y += 1;
    point.x + point.y
}

// Option destructuring in parameters - fixed to handle None case
pub fn test_option_destructuring(option: Option<i32>) -> i32 {
    match option {
        Some(value) => value * 2,
        None => 0,
    }
}

// Result destructuring in parameters - fixed to handle Err case
pub fn test_result_destructuring(result: Result<String, String>) -> String {
    match result {
        Ok(value) => format!("Success: {}", value),
        Err(_) => "Error occurred".to_string(),
    }
}

// Complex enum destructuring - fixed to handle all cases
pub fn test_enum_destructuring(color: Color) -> String {
    match color {
        Color::Named { name } => format!("Color name: {}", name),
        _ => "Other color".to_string(),
    }
}

// Triple nested destructuring - fixed to handle None case
pub fn test_triple_nested((user, rectangle): (User, Rectangle)) -> String {
    match user.email {
        Some(email) => {
            let Rectangle {
                top_left: Point { x: x1, y: y1 },
                bottom_right: Point { x: x2, y: y2 },
            } = rectangle;
            format!(
                "{} ({}, {}) owns rectangle from ({},{}) to ({},{})",
                user.name, user.age, email, x1, y1, x2, y2
            )
        }
        None => "User has no email".to_string(),
    }
}

// Tuple with mixed types and destructuring
pub fn test_mixed_tuple_destructuring(
    (name, Point { x, y }, values): (String, Point, Vec<i32>),
) -> String {
    format!("{} at ({}, {}) with {} values", name, x, y, values.len())
}

// Function that takes destructured closure parameters
pub fn test_closure_with_destructuring() -> i32 {
    let points = vec![(1, 2), (3, 4), (5, 6)];
    points.into_iter().map(|(x, y)| x + y).sum()
}

// Function with generic destructuring - fixed to handle None case
pub fn test_generic_destructuring<T>(option: Option<T>) -> Option<T> {
    option
}

// Function with where clause and destructuring
pub fn test_where_clause_destructuring<T>(Point { x, y }: Point) -> T
where
    T: From<i32>,
{
    T::from(x + y)
}

pub fn main() {
    println!(
        "test_tuple_params((3, 5)) = {:?}",
        test_tuple_params((3, 5))
    );
    println!(
        "test_struct_params(point) = {:?}",
        test_struct_params(Point { x: 10, y: 20 })
    );
    println!(
        "test_mixed_params(...) = {:?}",
        test_mixed_params("Ada".to_string(), Point { x: 1, y: 2 }, 30)
    );
    println!(
        "test_nested_tuple_params(...) = {:?}",
        test_nested_tuple_params(((1, 2), (3, 4)))
    );
    println!(
        "test_nested_struct_params(...) = {:?}",
        test_nested_struct_params(Rectangle {
            top_left: Point { x: 1, y: 2 },
            bottom_right: Point { x: 6, y: 8 }
        })
    );
    println!(
        "test_struct_renamed_params(...) = {:?}",
        test_struct_renamed_params(Point { x: 3, y: 4 })
    );
    for color in [
        Color::Red,
        Color::Green,
        Color::Blue,
        Color::Rgb(3, 6, 9),
        Color::Named {
            name: "blue".to_string(),
        },
    ] {
        println!(
            "test_tuple_struct_params(color) = {:?}",
            test_tuple_struct_params(color)
        );
    }
    for email in [Some("ada@example.com".to_string()), None] {
        let user = User {
            name: "Ada".to_string(),
            age: 30,
            email,
        };
        println!(
            "test_complex_nested_params(...) = {:?}",
            test_complex_nested_params((user, Point { x: 1, y: 2 }))
        );
    }
    println!(
        "test_multiple_tuple_params(...) = {:?}",
        test_multiple_tuple_params((1, 2), (3, 4))
    );
    println!(
        "test_multiple_struct_params(...) = {:?}",
        test_multiple_struct_params(Point { x: 0, y: 0 }, Point { x: 3, y: 4 })
    );
    println!(
        "test_partial_destructuring(...) = {:?}",
        test_partial_destructuring(Point { x: 4, y: 9 })
    );
    println!(
        "test_array_destructuring(...) = {:?}",
        test_array_destructuring([10, 20, 30])
    );
    println!(
        "test_slice_pattern_destructuring(nonempty) = {:?}",
        test_slice_pattern_destructuring(&[5, 6, 7])
    );
    println!(
        "test_slice_pattern_destructuring(empty) = {:?}",
        test_slice_pattern_destructuring(&[])
    );
    println!(
        "test_reference_destructuring(...) = {:?}",
        test_reference_destructuring(&Point { x: 2, y: 3 })
    );
    let mut mutable_point = Point { x: 2, y: 3 };
    println!(
        "test_mut_reference_destructuring(...) = {:?}",
        test_mut_reference_destructuring(&mut mutable_point)
    );
    println!(
        "test_option_destructuring(Some) = {:?}",
        test_option_destructuring(Some(5))
    );
    println!(
        "test_option_destructuring(None) = {:?}",
        test_option_destructuring(None)
    );
    println!(
        "test_result_destructuring(Ok) = {:?}",
        test_result_destructuring(Ok("yes".to_string()))
    );
    println!(
        "test_result_destructuring(Err) = {:?}",
        test_result_destructuring(Err("no".to_string()))
    );
    println!(
        "test_enum_destructuring(named) = {:?}",
        test_enum_destructuring(Color::Named {
            name: "red".to_string()
        })
    );
    println!(
        "test_enum_destructuring(other) = {:?}",
        test_enum_destructuring(Color::Red)
    );
    let user_with_email = User {
        name: "Ada".to_string(),
        age: 30,
        email: Some("ada@example.com".to_string()),
    };
    let rectangle = Rectangle {
        top_left: Point { x: 0, y: 0 },
        bottom_right: Point { x: 3, y: 4 },
    };
    println!(
        "test_triple_nested(...) = {:?}",
        test_triple_nested((user_with_email, rectangle))
    );
    println!(
        "test_mixed_tuple_destructuring(...) = {:?}",
        test_mixed_tuple_destructuring(("data".to_string(), Point { x: 1, y: 2 }, vec![3, 4]))
    );
    println!(
        "test_closure_with_destructuring() = {:?}",
        test_closure_with_destructuring()
    );
    println!(
        "test_generic_destructuring(Some) = {:?}",
        test_generic_destructuring(Some(5))
    );
    println!(
        "test_generic_destructuring(None) = {:?}",
        test_generic_destructuring::<i32>(None)
    );
    println!(
        "test_where_clause_destructuring::<i64>(...) = {:?}",
        test_where_clause_destructuring::<i64>(Point { x: 4, y: 5 })
    );
}
