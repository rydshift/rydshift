pub mod slice_pattern_test {
    #![allow(warnings)]
    pub fn test_slice_patterns(arr: &[i32]) -> String {
        match arr {
            [] => "empty".to_string(),
            [first] => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("single: {0}", first))
                })
            }
            [first, second] => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("pair: {0}, {1}", first, second))
                })
            }
            [first, rest @ ..] => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(
                        format_args!("first {0} with {1} rest", first, rest.len()),
                    )
                })
            }
        }
    }
    pub fn test_slice_first_last(arr: &[i32]) -> String {
        match arr {
            [first, .., last] => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(
                        format_args!("first: {0}, last: {1}", first, last),
                    )
                })
            }
            [single] => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("single: {0}", single))
                })
            }
            [] => "empty".to_string(),
        }
    }
    pub fn main() {
        let a = <[_]>::into_vec(::alloc::boxed::box_new([1, 2, 3, 4, 5]));
        let b = <[_]>::into_vec(::alloc::boxed::box_new([1]));
        let c: Vec<i32> = ::alloc::vec::Vec::new();
        {
            ::std::io::_print(format_args!("{0}\n", test_slice_patterns(&a)));
        };
        {
            ::std::io::_print(format_args!("{0}\n", test_slice_patterns(&b)));
        };
        {
            ::std::io::_print(format_args!("{0}\n", test_slice_patterns(&c)));
        };
        {
            ::std::io::_print(format_args!("{0}\n", test_slice_first_last(&a)));
        };
        {
            ::std::io::_print(format_args!("{0}\n", test_slice_first_last(&b)));
        };
        {
            ::std::io::_print(format_args!("{0}\n", test_slice_first_last(&c)));
        };
    }
}
