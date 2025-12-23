pub mod simple_macro_test {
    #![allow(warnings)]
    pub fn test_panic() {
        {
            ::core::panicking::panic_fmt(format_args!("This is a panic message"));
        };
    }
    pub fn test_assert() {
        if !true {
            ::core::panicking::panic("assertion failed: true")
        }
    }
    pub fn test_dbg() -> i32 {
        let x = 5;
        match x * 2 {
            tmp => {
                {
                    ::std::io::_eprint(
                        format_args!(
                            "[{0}:{1}:{2}] {3} = {4:#?}\n",
                            "rydshift/src/lib/simple_macro_test.rs",
                            12u32,
                            5u32,
                            "x * 2",
                            &&tmp as &dyn ::std::fmt::Debug,
                        ),
                    );
                };
                tmp
            }
        }
    }
    pub fn test_unreachable() {
        if false {
            ::core::panicking::panic("internal error: entered unreachable code");
        }
    }
    pub fn main() {
        test_assert();
        let result = test_dbg();
        {
            ::std::io::_print(format_args!("Result: {0}\n", result));
        };
    }
}
