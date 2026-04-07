pub mod closure_types_test {
    #![allow(warnings)]
    pub fn test_closure_with_explicit_types() -> i32 {
        let add = |x: i32, y: i32| -> i32 { x + y };
        add(1, 2)
    }
    pub fn test_closure_in_iterator() {
        let nums = [1, 2, 3, 4, 5];
        let doubled: Vec<i32> = nums.iter().map(|x: &i32| x * 2).collect();
        {
            ::std::io::_print(format_args!("{0:?}\n", doubled));
        };
    }
    pub fn test_filter_closure() {
        let nums = [1, 2, 3, 4, 5];
        let evens: Vec<&i32> = nums.iter().filter(|n: &&i32| *n % 2 == 0).collect();
        {
            ::std::io::_print(format_args!("{0:?}\n", evens));
        };
    }
    pub fn main() {
        let result = test_closure_with_explicit_types();
        {
            ::std::io::_print(format_args!("Result: {0}\n", result));
        };
        test_closure_in_iterator();
        test_filter_closure();
    }
}
