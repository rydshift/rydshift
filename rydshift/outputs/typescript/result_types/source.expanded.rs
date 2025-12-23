pub mod result_types {
    #![allow(warnings)]
    use std::result::Result;
    pub fn test_basic_if_let_ok(result: Result<i32, String>) -> String {
        if let Ok(value) = result {
            ::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!("Success: {0}", value))
            })
        } else {
            "Failed".to_string()
        }
    }
    pub fn test_basic_if_let_err(result: Result<i32, String>) -> String {
        if let Err(error) = result {
            ::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!("Error: {0}", error))
            })
        } else {
            "Success".to_string()
        }
    }
    pub fn test_match_result_simple(result: Result<String, String>) -> String {
        match result {
            Ok(data) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Got data: {0}", data))
                })
            }
            Err(error) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Got error: {0}", error))
                })
            }
        }
    }
    pub fn test_match_result_with_guards(result: Result<i32, String>) -> String {
        match result {
            Ok(n) if n > 100 => "Large success".to_string(),
            Ok(n) if n > 0 => "Small success".to_string(),
            Ok(n) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(
                        format_args!("Zero or negative success: {0}", n),
                    )
                })
            }
            Err(e) if e.contains("critical") => "Critical error".to_string(),
            Err(e) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Regular error: {0}", e))
                })
            }
        }
    }
    pub fn test_nested_result(result: Result<Result<i32, String>, String>) -> String {
        match result {
            Ok(Ok(value)) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Nested success: {0}", value))
                })
            }
            Ok(Err(inner_error)) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Inner error: {0}", inner_error))
                })
            }
            Err(outer_error) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Outer error: {0}", outer_error))
                })
            }
        }
    }
    pub fn test_result_with_tuple(result: Result<(i32, String), i32>) -> String {
        match result {
            Ok((number, text)) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(
                        format_args!("Success: {0} and {1}", number, text),
                    )
                })
            }
            Err(code) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Error code: {0}", code))
                })
            }
        }
    }
    pub fn test_result_with_struct(result: Result<User, String>) -> String {
        match result {
            Ok(User { name, age }) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("User: {0} ({1})", name, age))
                })
            }
            Err(error) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Failed to get user: {0}", error))
                })
            }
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
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Both ok: {0} and {1}", num, text))
                })
            } else {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("First ok: {0}", num))
                })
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
    pub fn test_result_parameter_destructuring_err(
        result: Result<i32, String>,
    ) -> String {
        match result {
            Ok(_) => "Success".to_string(),
            Err(error) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Error was: {0}", error))
                })
            }
        }
    }
    pub fn test_result_unwrap_or(result: Result<i32, String>) -> i32 {
        result.unwrap_or_default()
    }
    pub fn test_result_map_like(
        result: Result<String, String>,
    ) -> Result<usize, String> {
        match result {
            Ok(s) => Ok(s.len()),
            Err(e) => Err(e),
        }
    }
    pub fn test_result_and_then_like(
        result: Result<i32, String>,
    ) -> Result<String, String> {
        match result {
            Ok(n) if n > 0 => {
                Ok(
                    ::alloc::__export::must_use({
                        ::alloc::fmt::format(format_args!("Positive: {0}", n))
                    }),
                )
            }
            Ok(_) => Err("Non-positive number".to_string()),
            Err(e) => Err(e),
        }
    }
    pub fn test_result_with_option(result: Result<Option<i32>, String>) -> String {
        match result {
            Ok(Some(value)) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Got value: {0}", value))
                })
            }
            Ok(None) => "Got None".to_string(),
            Err(error) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Error: {0}", error))
                })
            }
        }
    }
    pub fn test_multiple_result_match(
        first: Result<i32, String>,
        second: Result<i32, String>,
    ) -> String {
        match (first, second) {
            (Ok(a), Ok(b)) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Both ok: {0} and {1}", a, b))
                })
            }
            (Ok(a), Err(e)) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(
                        format_args!("First ok: {0}, second error: {1}", a, e),
                    )
                })
            }
            (Err(e), Ok(b)) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(
                        format_args!("First error: {0}, second ok: {1}", e, b),
                    )
                })
            }
            (Err(e1), Err(e2)) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(
                        format_args!("Both errors: {0} and {1}", e1, e2),
                    )
                })
            }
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
    pub fn test_result_with_custom_types(
        result: Result<SuccessData, ErrorData>,
    ) -> String {
        match result {
            Ok(SuccessData { value, message }) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(
                        format_args!("Success: {0} ({1})", value, message),
                    )
                })
            }
            Err(ErrorData { code, description }) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(
                        format_args!("Error {0}: {1}", code, description),
                    )
                })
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
        {
            ::std::io::_print(format_args!("{0}\n", test_basic_if_let_ok(ok_result)));
        };
        {
            ::std::io::_print(format_args!("{0}\n", test_basic_if_let_err(err_result)));
        };
        {
            ::std::io::_print(
                format_args!("{0}\n", test_match_result_simple(Ok("hello".to_string()))),
            );
        };
        {
            ::std::io::_print(
                format_args!("{0}\n", test_match_result_with_guards(Ok(150))),
            );
        };
        {
            ::std::io::_print(format_args!("{0}\n", test_nested_result(Ok(Ok(10)))));
        };
        {
            ::std::io::_print(
                format_args!(
                    "{0}\n",
                    test_result_with_tuple(Ok((1, "world".to_string()))),
                ),
            );
        };
    }
}
