pub mod parameter_destructuring {
    #![allow(warnings)]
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
    pub fn test_tuple_params((x, y): (i32, i32)) -> i32 {
        x + y
    }
    pub fn test_struct_params(Point { x, y }: Point) -> i32 {
        x * y
    }
    pub fn test_mixed_params(name: String, Point { x, y }: Point, age: i32) -> String {
        ::alloc::__export::must_use({
            ::alloc::fmt::format(
                format_args!(
                    "{0} is {1} years old and lives at ({2}, {3})",
                    name,
                    age,
                    x,
                    y,
                ),
            )
        })
    }
    pub fn test_nested_tuple_params(((a, b), (c, d)): ((i32, i32), (i32, i32))) -> i32 {
        a + b + c + d
    }
    pub fn test_nested_struct_params(
        Rectangle {
            top_left: Point { x: x1, y: y1 },
            bottom_right: Point { x: x2, y: y2 },
        }: Rectangle,
    ) -> i32 {
        (x2 - x1) * (y2 - y1)
    }
    pub fn test_struct_renamed_params(Point { x: width, y: height }: Point) -> i32 {
        width * height
    }
    pub fn test_tuple_struct_params(color: Color) -> u8 {
        match color {
            Color::Rgb(r, g, b) => (r + g + b) / 3,
            _ => 0,
        }
    }
    pub fn test_complex_nested_params(
        (User { name, age, email }, Point { x, y }): (User, Point),
    ) -> String {
        match email {
            Some(email_addr) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(
                        format_args!(
                            "{0} ({1}) at ({2}, {3}) - {4}",
                            name,
                            age,
                            x,
                            y,
                            email_addr,
                        ),
                    )
                })
            }
            None => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(
                        format_args!("{0} ({1}) at ({2}, {3})", name, age, x, y),
                    )
                })
            }
        }
    }
    pub fn test_multiple_tuple_params((a, b): (i32, i32), (c, d): (i32, i32)) -> i32 {
        a * c + b * d
    }
    pub fn test_multiple_struct_params(
        Point { x: x1, y: y1 }: Point,
        Point { x: x2, y: y2 }: Point,
    ) -> f64 {
        let dx = (x2 - x1) as f64;
        let dy = (y2 - y1) as f64;
        (dx * dx + dy * dy).sqrt()
    }
    pub fn test_partial_destructuring(Point { x, .. }: Point) -> i32 {
        x * 2
    }
    pub fn test_array_destructuring([first, second, third]: [i32; 3]) -> i32 {
        first + second + third
    }
    pub fn test_slice_pattern_destructuring(slice: &[i32]) -> i32 {
        match slice {
            [first, rest @ ..] => first + rest.len() as i32,
            _ => 0,
        }
    }
    pub fn test_reference_destructuring(&Point { x, y }: &Point) -> i32 {
        x + y
    }
    pub fn test_mut_reference_destructuring(point: &mut Point) -> i32 {
        point.x += 1;
        point.y += 1;
        point.x + point.y
    }
    pub fn test_option_destructuring(option: Option<i32>) -> i32 {
        match option {
            Some(value) => value * 2,
            None => 0,
        }
    }
    pub fn test_result_destructuring(result: Result<String, String>) -> String {
        match result {
            Ok(value) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Success: {0}", value))
                })
            }
            Err(_) => "Error occurred".to_string(),
        }
    }
    pub fn test_enum_destructuring(color: Color) -> String {
        match color {
            Color::Named { name } => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Color name: {0}", name))
                })
            }
            _ => "Other color".to_string(),
        }
    }
    pub fn test_triple_nested((user, rectangle): (User, Rectangle)) -> String {
        match user.email {
            Some(email) => {
                let Rectangle {
                    top_left: Point { x: x1, y: y1 },
                    bottom_right: Point { x: x2, y: y2 },
                } = rectangle;
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(
                        format_args!(
                            "{0} ({1}, {2}) owns rectangle from ({3},{4}) to ({5},{6})",
                            user.name,
                            user.age,
                            email,
                            x1,
                            y1,
                            x2,
                            y2,
                        ),
                    )
                })
            }
            None => "User has no email".to_string(),
        }
    }
    pub fn test_mixed_tuple_destructuring(
        (name, Point { x, y }, values): (String, Point, Vec<i32>),
    ) -> String {
        ::alloc::__export::must_use({
            ::alloc::fmt::format(
                format_args!(
                    "{0} at ({1}, {2}) with {3} values",
                    name,
                    x,
                    y,
                    values.len(),
                ),
            )
        })
    }
    pub fn test_closure_with_destructuring() -> i32 {
        let points = <[_]>::into_vec(::alloc::boxed::box_new([(1, 2), (3, 4), (5, 6)]));
        points.into_iter().map(|(x, y)| x + y).sum()
    }
    pub fn test_generic_destructuring<T>(option: Option<T>) -> Option<T> {
        option
    }
    pub fn test_where_clause_destructuring<T>(Point { x, y }: Point) -> T
    where
        T: From<i32>,
    {
        T::from(x + y)
    }
}
