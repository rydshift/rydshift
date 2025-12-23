pub mod test_macros {
    #![allow(warnings)]
    pub fn test_panic_macros() {
        {
            ::core::panicking::panic_fmt(format_args!("This is a panic message"));
        };
    }
    pub fn test_assert_macros(x: i32, y: i32) {
        if !(x > 0) {
            ::core::panicking::panic("assertion failed: x > 0")
        }
        if !(x < y) {
            {
                ::core::panicking::panic_fmt(format_args!("x should be less than y"));
            }
        }
    }
    pub fn test_dbg_macros(value: i32) -> i32 {
        let result = match value * 2 {
            tmp => {
                {
                    ::std::io::_eprint(
                        format_args!(
                            "[{0}:{1}:{2}] {3} = {4:#?}\n",
                            "rydshift/src/lib/test_macros.rs",
                            12u32,
                            18u32,
                            "value * 2",
                            &&tmp as &dyn ::std::fmt::Debug,
                        ),
                    );
                };
                tmp
            }
        };
        (
            match result {
                tmp => {
                    {
                        ::std::io::_eprint(
                            format_args!(
                                "[{0}:{1}:{2}] {3} = {4:#?}\n",
                                "rydshift/src/lib/test_macros.rs",
                                13u32,
                                5u32,
                                "result",
                                &&tmp as &dyn ::std::fmt::Debug,
                            ),
                        );
                    };
                    tmp
                }
            },
            match value {
                tmp => {
                    {
                        ::std::io::_eprint(
                            format_args!(
                                "[{0}:{1}:{2}] {3} = {4:#?}\n",
                                "rydshift/src/lib/test_macros.rs",
                                13u32,
                                5u32,
                                "value",
                                &&tmp as &dyn ::std::fmt::Debug,
                            ),
                        );
                    };
                    tmp
                }
            },
        );
        result
    }
    pub fn test_unreachable_macros() {
        if false {
            ::core::panicking::panic("internal error: entered unreachable code");
        }
        if true {
            return;
        }
        {
            ::core::panicking::panic_fmt(
                format_args!(
                    "internal error: entered unreachable code: {0}",
                    format_args!("This should never be reached"),
                ),
            );
        };
    }
    pub fn main() {
        let x = 5;
        let _y = 10;
        if !(x > 0) {
            ::core::panicking::panic("assertion failed: x > 0")
        }
        let doubled = match x * 2 {
            tmp => {
                {
                    ::std::io::_eprint(
                        format_args!(
                            "[{0}:{1}:{2}] {3} = {4:#?}\n",
                            "rydshift/src/lib/test_macros.rs",
                            35u32,
                            19u32,
                            "x * 2",
                            &&tmp as &dyn ::std::fmt::Debug,
                        ),
                    );
                };
                tmp
            }
        };
        if x < 0 {
            {
                ::core::panicking::panic_fmt(format_args!("x cannot be negative"));
            };
        }
        {
            ::std::io::_print(
                format_args!("All tests passed, x = {0}, doubled = {1}\n", x, doubled),
            );
        };
    }
}
