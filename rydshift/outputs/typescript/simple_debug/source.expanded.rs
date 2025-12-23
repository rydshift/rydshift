pub mod simple_debug {
    #![allow(warnings)]
    pub fn test_single_variable() {
        let user_name = "Alice";
        {
            ::std::io::_print(format_args!("Name: {0}\n", user_name));
        };
    }
    pub fn test_precision() {
        let price = 99.99;
        {
            ::std::io::_print(format_args!("Price: ${0:.2}\n", price));
        };
    }
    pub fn test_two_variables() {
        let first_name = "John";
        let last_name = "Doe";
        {
            ::std::io::_print(format_args!("User: {0} {1}\n", first_name, last_name));
        };
    }
    pub struct SimpleStruct {
        pub field_name: String,
    }
    impl SimpleStruct {
        pub fn get_name(&self) -> String {
            self.field_name.clone()
        }
    }
    pub fn test_field_access() {
        let obj = SimpleStruct {
            field_name: "test".to_string(),
        };
        {
            ::std::io::_print(format_args!("Field: {0}\n", obj.field_name));
        };
    }
    pub fn test_method_call() {
        let obj = SimpleStruct {
            field_name: "test".to_string(),
        };
        {
            ::std::io::_print(format_args!("Method: {0}\n", obj.get_name()));
        };
    }
    pub fn main() {
        test_single_variable();
        test_precision();
        test_two_variables();
        test_field_access();
        test_method_call();
    }
}
