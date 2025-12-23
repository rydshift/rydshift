pub mod comprehensive_snake_case {
    #![allow(warnings)]
    pub fn calculate_total_price(base_price: f64, tax_rate: f64) -> f64 {
        base_price + (base_price * tax_rate)
    }
    pub struct UserProfile {
        pub first_name: String,
        pub last_name: String,
        pub email_address: Option<String>,
        pub phone_number: Option<String>,
        pub is_active: bool,
        pub account_balance: f64,
    }
    pub struct DatabaseConnection {
        pub connection_string: String,
        pub max_pool_size: u32,
        pub connection_timeout: u32,
    }
    impl UserProfile {
        pub fn new(first_name: String, last_name: String) -> Self {
            UserProfile {
                first_name,
                last_name,
                email_address: None,
                phone_number: None,
                is_active: true,
                account_balance: 0.0,
            }
        }
        pub fn update_email_address(&mut self, new_email: String) {
            self.email_address = Some(new_email);
        }
        pub fn add_account_balance(&mut self, amount_to_add: f64) {
            self.account_balance += amount_to_add;
        }
        pub fn get_full_name(&self) -> String {
            ::alloc::__export::must_use({
                ::alloc::fmt::format(
                    format_args!("{0} {1}", self.first_name, self.last_name),
                )
            })
        }
        pub fn calculate_loyalty_points(&self, purchase_amount: f64) -> u32 {
            let base_points = (purchase_amount / 10.0) as u32;
            if self.is_active { base_points * 2 } else { base_points }
        }
    }
    impl DatabaseConnection {
        pub fn establish_connection(connection_string: String) -> Result<Self, String> {
            let default_pool_size = 10;
            let default_timeout = 30;
            Ok(DatabaseConnection {
                connection_string,
                max_pool_size: default_pool_size,
                connection_timeout: default_timeout,
            })
        }
        pub fn update_pool_settings(&mut self, new_pool_size: u32, new_timeout: u32) {
            self.max_pool_size = new_pool_size;
            self.connection_timeout = new_timeout;
        }
    }
    pub fn process_user_data(user_list: Vec<UserProfile>) -> Vec<String> {
        let mut processed_names = Vec::new();
        for current_user in user_list {
            let full_name = current_user.get_full_name();
            let loyalty_points = current_user.calculate_loyalty_points(100.0);
            let user_summary = ::alloc::__export::must_use({
                ::alloc::fmt::format(
                    format_args!("{0} - Points: {1}", full_name, loyalty_points),
                )
            });
            processed_names.push(user_summary);
        }
        processed_names
    }
    pub fn main() {
        let mut test_user = UserProfile::new(
            "john_doe".to_string(),
            "smith_jones".to_string(),
        );
        test_user.update_email_address("john.doe@example.com".to_string());
        test_user.add_account_balance(250.75);
        let calculated_total = calculate_total_price(100.0, 0.08);
        let user_points = test_user.calculate_loyalty_points(calculated_total);
        {
            ::std::io::_print(format_args!("User: {0}\n", test_user.get_full_name()));
        };
        {
            ::std::io::_print(
                format_args!("Balance: ${0}\n", test_user.account_balance),
            );
        };
        {
            ::std::io::_print(format_args!("Loyalty Points: {0}\n", user_points));
        };
    }
}
