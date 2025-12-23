pub mod debug_macro {
    #![allow(warnings)]
    pub struct TestStruct {
        pub field_name: String,
        pub number_value: i32,
        pub is_enabled: bool,
    }
    impl TestStruct {
        pub fn get_field_name(&self) -> String {
            self.field_name.clone()
        }
        pub fn get_number(&self) -> i32 {
            self.number_value
        }
    }
    pub fn test_simple_variables() {
        let user_name = "Alice";
        let user_age = 30;
        let account_balance = 150.75;
        {
            ::std::io::_print(format_args!("Name: {0}\n", user_name));
        };
        {
            ::std::io::_print(format_args!("Age: {0}\n", user_age));
        };
        {
            ::std::io::_print(format_args!("Balance: {0}\n", account_balance));
        };
    }
    pub fn test_precision_formatting() {
        let price_value = 99.99;
        let tax_rate = 0.08;
        {
            ::std::io::_print(format_args!("Price: ${0:.2}\n", price_value));
        };
        {
            ::std::io::_print(format_args!("Tax: {0:.1}%\n", tax_rate));
        };
    }
    pub fn test_struct_fields() {
        let test_obj = TestStruct {
            field_name: "test".to_string(),
            number_value: 42,
            is_enabled: true,
        };
        {
            ::std::io::_print(format_args!("Field: {0}\n", test_obj.field_name));
        };
        {
            ::std::io::_print(format_args!("Number: {0}\n", test_obj.number_value));
        };
        {
            ::std::io::_print(format_args!("Enabled: {0}\n", test_obj.is_enabled));
        };
    }
    pub fn test_method_calls() {
        let test_obj = TestStruct {
            field_name: "test".to_string(),
            number_value: 42,
            is_enabled: true,
        };
        {
            ::std::io::_print(format_args!("Name: {0}\n", test_obj.get_field_name()));
        };
        {
            ::std::io::_print(format_args!("Number: {0}\n", test_obj.get_number()));
        };
    }
    pub fn test_multiple_args() {
        let first_name = "John";
        let last_name = "Doe";
        let user_id = 123;
        {
            ::std::io::_print(
                format_args!("User: {0} {1} (ID: {2})\n", first_name, last_name, user_id),
            );
        };
    }
    pub fn main() {
        test_simple_variables();
        test_precision_formatting();
        test_struct_fields();
        test_method_calls();
        test_multiple_args();
    }
}
