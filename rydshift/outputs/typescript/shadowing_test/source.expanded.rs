pub mod shadowing_test {
    #![allow(warnings)]
    /// Basic shadowing - same type
    pub fn basic_shadow() -> i32 {
        let x = 5;
        let x = x + 10;
        x * 2
    }
    /// Type-changing shadow (the classic Level 5 challenge)
    pub fn type_shadow() -> i32 {
        let x = "5";
        let x = x.parse::<i32>().unwrap();
        x + 5
    }
    /// Nested scope shadowing
    pub fn nested_shadow() -> i32 {
        let x = 1;
        let result = { 10 };
        x + result
    }
    /// Closure captures before shadow
    pub fn closure_shadow() -> i32 {
        let x = 5;
        let get_x = || x;
        let x = 100;
        get_x() + x
    }
    /// Parameter shadowing
    pub fn param_shadow(x: i32) -> i32 {
        let x = x * 2;
        x + 1
    }
    /// For-loop variable shadowing
    pub fn loop_shadow() -> i32 {
        let mut sum = 0;
        for x in [1, 2, 3] {
            let x = x * 10;
            sum += x;
        }
        sum
    }
    /// Multiple different variables shadowed
    pub fn multi_shadow() -> i32 {
        let a = 1;
        let b = 2;
        let a = a + b;
        let b = a + b;
        let a = a + b;
        a + b
    }
    /// Shadowing in match arms
    pub fn match_shadow(opt: Option<i32>) -> i32 {
        let x = 100;
        match opt {
            Some(x) => x + 1,
            None => x,
        }
    }
    /// Test runner
    pub fn run_tests() {
        {
            ::std::io::_print(format_args!("basic_shadow: {0}\n", basic_shadow()));
        };
        {
            ::std::io::_print(format_args!("type_shadow: {0}\n", type_shadow()));
        };
        {
            ::std::io::_print(format_args!("nested_shadow: {0}\n", nested_shadow()));
        };
        {
            ::std::io::_print(format_args!("closure_shadow: {0}\n", closure_shadow()));
        };
        {
            ::std::io::_print(format_args!("param_shadow(5): {0}\n", param_shadow(5)));
        };
        {
            ::std::io::_print(format_args!("loop_shadow: {0}\n", loop_shadow()));
        };
        {
            ::std::io::_print(format_args!("multi_shadow: {0}\n", multi_shadow()));
        };
        {
            ::std::io::_print(
                format_args!("match_shadow(Some(10)): {0}\n", match_shadow(Some(10))),
            );
        };
        {
            ::std::io::_print(
                format_args!("match_shadow(None): {0}\n", match_shadow(None)),
            );
        };
    }
}
