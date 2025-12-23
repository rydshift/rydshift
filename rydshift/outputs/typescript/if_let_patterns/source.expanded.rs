pub mod if_let_patterns {
    #![allow(warnings)]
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
            ::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!("Got value: {0}", value))
            })
        } else {
            "No value".to_string()
        }
    }
    pub fn test_if_let_result(result: Result<String, String>) -> String {
        if let Ok(success) = result {
            ::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!("Success: {0}", success))
            })
        } else {
            "Failed".to_string()
        }
    }
    pub fn test_if_let_enum(color: Color) -> String {
        if let Color::Rgb(r, g, b) = color {
            ::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!("RGB color: ({0}, {1}, {2})", r, g, b))
            })
        } else if let Color::Named { name } = color {
            ::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!("Named color: {0}", name))
            })
        } else {
            "Basic color".to_string()
        }
    }
    pub fn test_if_let_tuple(point_tuple: Option<(i32, i32)>) -> String {
        if let Some((x, y)) = point_tuple {
            ::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!("Point at ({0}, {1})", x, y))
            })
        } else {
            "No point".to_string()
        }
    }
    pub fn test_if_let_struct(maybe_point: Option<Point>) -> String {
        if let Some(Point { x, y }) = maybe_point {
            ::alloc::__export::must_use({
                ::alloc::fmt::format(
                    format_args!("Point with coordinates x={0}, y={1}", x, y),
                )
            })
        } else {
            "No point available".to_string()
        }
    }
    pub fn test_if_let_nested_struct(user: User) -> String {
        if let Some(email) = user.email {
            ::alloc::__export::must_use({
                ::alloc::fmt::format(
                    format_args!("User {0} has email: {1}", user.name, email),
                )
            })
        } else {
            ::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!("User {0} has no email", user.name))
            })
        }
    }
    pub fn test_complex_if_let(result: Result<Option<Point>, String>) -> String {
        if let Ok(Some(Point { x, y })) = result {
            ::alloc::__export::must_use({
                ::alloc::fmt::format(
                    format_args!("Successfully got point at ({0}, {1})", x, y),
                )
            })
        } else if let Ok(None) = result {
            "Successfully got no point".to_string()
        } else if let Err(error) = result {
            ::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!("Error occurred: {0}", error))
            })
        } else {
            "Unknown state".to_string()
        }
    }
    pub fn test_if_let_with_additional_conditions(maybe_value: Option<i32>) -> String {
        if let Some(value) = maybe_value {
            if value > 10 {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Large value: {0}", value))
                })
            } else {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Small value: {0}", value))
                })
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
                    ::alloc::__export::must_use({
                        ::alloc::fmt::format(
                            format_args!("All values: {0}, {1}, {2}", num, text, flag),
                        )
                    })
                } else {
                    ::alloc::__export::must_use({
                        ::alloc::fmt::format(
                            format_args!("First two values: {0}, {1}", num, text),
                        )
                    })
                }
            } else {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Only first value: {0}", num))
                })
            }
        } else {
            "No values available".to_string()
        }
    }
    pub fn test_if_let_with_guard_like_logic(maybe_user: Option<User>) -> String {
        if let Some(user) = maybe_user {
            if user.age >= 18 {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Adult user: {0}", user.name))
                })
            } else {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Minor user: {0}", user.name))
                })
            }
        } else {
            "No user".to_string()
        }
    }
    pub fn test_if_let_destructuring_complex(
        data: Option<(String, Point, Result<i32, String>)>,
    ) -> String {
        if let Some((name, Point { x, y }, Ok(value))) = data {
            ::alloc::__export::must_use({
                ::alloc::fmt::format(
                    format_args!(
                        "Complex data: {0} at ({1}, {2}) with value {3}",
                        name,
                        x,
                        y,
                        value,
                    ),
                )
            })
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
    pub fn test_if_let_pattern_alternatives(
        value: Result<Option<i32>, String>,
    ) -> String {
        if let Ok(Some(n)) = value {
            ::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!("Got number: {0}", n))
            })
        } else if let Ok(None) = value {
            "Got empty option".to_string()
        } else {
            "Got error".to_string()
        }
    }
}
