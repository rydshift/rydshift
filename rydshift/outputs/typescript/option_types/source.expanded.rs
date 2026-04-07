pub mod option_types {
    #![allow(warnings)]
    pub fn test_basic_if_let_some(maybe_number: Option<i32>) -> String {
        if let Some(value) = maybe_number {
            ::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!("Got number: {0}", value))
            })
        } else {
            "No number".to_string()
        }
    }
    pub fn test_basic_if_let_none(maybe_number: Option<i32>) -> String {
        if maybe_number.is_none() {
            "Value is None".to_string()
        } else {
            "Value exists".to_string()
        }
    }
    pub fn test_match_option_simple(maybe_text: Option<String>) -> String {
        match maybe_text {
            Some(text) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Text: {0}", text))
                })
            }
            None => "No text".to_string(),
        }
    }
    pub fn test_match_option_with_guard(maybe_age: Option<i32>) -> String {
        match maybe_age {
            Some(age) if age >= 18 => "Adult".to_string(),
            Some(age) if age < 18 => "Minor".to_string(),
            Some(age) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Age: {0}", age))
                })
            }
            None => "Age unknown".to_string(),
        }
    }
    pub fn test_nested_option(maybe_maybe_value: Option<Option<i32>>) -> String {
        match maybe_maybe_value {
            Some(Some(value)) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Nested value: {0}", value))
                })
            }
            Some(None) => "Inner None".to_string(),
            None => "Outer None".to_string(),
        }
    }
    pub fn test_option_tuple(maybe_pair: Option<(i32, String)>) -> String {
        match maybe_pair {
            Some((number, text)) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Pair: {0} and {1}", number, text))
                })
            }
            None => "No pair".to_string(),
        }
    }
    pub fn test_option_in_if_let_chain(
        first: Option<i32>,
        second: Option<String>,
    ) -> String {
        if let Some(num) = first {
            if let Some(text) = second {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Both: {0} and {1}", num, text))
                })
            } else {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Only number: {0}", num))
                })
            }
        } else {
            "No number".to_string()
        }
    }
    pub fn test_option_parameter_destructuring(option: Option<i32>) -> i32 {
        match option {
            Some(value) => value * 2,
            None => 0,
        }
    }
    pub fn test_multiple_option_match(
        first: Option<i32>,
        second: Option<i32>,
    ) -> String {
        match (first, second) {
            (Some(a), Some(b)) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Both values: {0} and {1}", a, b))
                })
            }
            (Some(a), None) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("First only: {0}", a))
                })
            }
            (None, Some(b)) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("Second only: {0}", b))
                })
            }
            (None, None) => "No values".to_string(),
        }
    }
    pub fn test_option_unwrap_or(maybe_value: Option<i32>) -> i32 {
        maybe_value.unwrap_or_default()
    }
    pub fn test_option_map_like(maybe_string: Option<String>) -> Option<usize> {
        maybe_string.map(|s| s.len())
    }
    pub fn test_option_and_then_like(maybe_num: Option<i32>) -> Option<String> {
        match maybe_num {
            Some(n) if n > 0 => {
                Some(
                    ::alloc::__export::must_use({
                        ::alloc::fmt::format(format_args!("Positive: {0}", n))
                    }),
                )
            }
            Some(_) => Some("Non-positive".to_string()),
            None => None,
        }
    }
    pub fn test_option_with_struct(maybe_user: Option<User>) -> String {
        match maybe_user {
            Some(User { name, age }) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("User: {0} ({1})", name, age))
                })
            }
            None => "No user".to_string(),
        }
    }
    pub struct User {
        pub name: String,
        pub age: i32,
    }
    pub fn test_option_is_some_none(maybe_value: Option<i32>) -> (bool, bool) {
        let is_some = maybe_value.is_some();
        let is_none = maybe_value.is_none();
        (is_some, is_none)
    }
    pub fn test_option_take_like(maybe_value: &mut Option<i32>) -> Option<i32> {
        match maybe_value {
            Some(_) => {
                let value = *maybe_value;
                *maybe_value = None;
                value
            }
            None => None,
        }
    }
    pub fn main() {
        let some_value = Some(42);
        let none_value: Option<i32> = None;
        {
            ::std::io::_print(format_args!("{0}\n", test_basic_if_let_some(some_value)));
        };
        {
            ::std::io::_print(format_args!("{0}\n", test_basic_if_let_none(none_value)));
        };
        {
            ::std::io::_print(
                format_args!(
                    "{0}\n",
                    test_match_option_simple(Some("hello".to_string())),
                ),
            );
        };
        {
            ::std::io::_print(
                format_args!("{0}\n", test_match_option_with_guard(Some(25))),
            );
        };
        {
            ::std::io::_print(format_args!("{0}\n", test_nested_option(Some(Some(10)))));
        };
        {
            ::std::io::_print(
                format_args!("{0}\n", test_option_tuple(Some((1, "world".to_string())))),
            );
        };
    }
}
