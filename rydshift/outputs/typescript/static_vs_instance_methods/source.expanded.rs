pub mod static_vs_instance_methods {
    #![allow(warnings)]
    pub struct Calculator {
        pub value: f64,
        pub precision: u8,
        pub name: String,
    }
    pub struct User {
        pub id: u32,
        pub username: String,
        pub email: String,
        pub is_active: bool,
    }
    pub struct Database {
        pub connection_string: String,
        pub max_connections: u32,
    }
    impl Calculator {
        pub fn new(initial_value: f64) -> Self {
            Calculator {
                value: initial_value,
                precision: 2,
                name: "Calculator".to_string(),
            }
        }
        pub fn create_scientific_calculator() -> Self {
            Calculator {
                value: 0.0,
                precision: 10,
                name: "Scientific Calculator".to_string(),
            }
        }
        pub fn get_pi() -> f64 {
            3.2342342343
        }
        pub fn create_with_precision(initial_value: f64, precision: u8) -> Self {
            Calculator {
                value: initial_value,
                precision,
                name: "Custom Calculator".to_string(),
            }
        }
        pub fn get_value(&self) -> f64 {
            self.value
        }
        pub fn set_value(&mut self, new_value: f64) {
            self.value = new_value;
        }
        pub fn reset(&mut self) -> &mut Self {
            self.value = 0.0;
            self
        }
        pub fn add(&mut self, other: f64) -> &mut Self {
            self.value += other;
            self
        }
        pub fn multiply(&mut self, factor: f64) -> &mut Self {
            self.value *= factor;
            self
        }
        pub fn display(&self) -> String {
            ::alloc::__export::must_use({
                ::alloc::fmt::format(
                    format_args!(
                        "{0}: {1:.2$}",
                        self.name,
                        self.value,
                        self.precision as usize,
                    ),
                )
            })
        }
        pub fn get_supported_operations() -> Vec<String> {
            <[_]>::into_vec(
                ::alloc::boxed::box_new([
                    "add".to_string(),
                    "subtract".to_string(),
                    "multiply".to_string(),
                    "divide".to_string(),
                ]),
            )
        }
    }
    impl User {
        pub fn new(username: String, email: String) -> Self {
            User {
                id: Self::generate_id(),
                username,
                email,
                is_active: true,
            }
        }
        fn generate_id() -> u32 {
            42
        }
        pub fn create_admin(username: String, email: String) -> Self {
            let mut user = Self::new(username, email);
            user.is_active = true;
            user
        }
        pub fn is_valid_email(email: &str) -> bool {
            email.contains("@") && email.contains(".")
        }
        pub fn get_display_name(&self) -> String {
            ::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!("{0}#{1}", self.username, self.id))
            })
        }
        pub fn deactivate(&mut self) {
            self.is_active = false;
        }
        pub fn activate(&mut self) -> &mut Self {
            self.is_active = true;
            self
        }
        pub fn update_email(&mut self, new_email: String) -> Result<(), String> {
            if Self::is_valid_email(&new_email) {
                self.email = new_email;
                Ok(())
            } else {
                Err("Invalid email format".to_string())
            }
        }
    }
    impl Database {
        pub fn new_with_connection(connection_string: String) -> Self {
            Database {
                connection_string,
                max_connections: 100,
            }
        }
        pub fn new_test() -> Self {
            Database {
                connection_string: "test://localhost:5432/test_db".to_string(),
                max_connections: 10,
            }
        }
        pub fn create_production_database(
            host: String,
            port: u16,
            database_name: String,
        ) -> Self {
            Database {
                connection_string: ::alloc::__export::must_use({
                    ::alloc::fmt::format(
                        format_args!(
                            "postgresql://{0}:{1}/{2}",
                            host,
                            port,
                            database_name,
                        ),
                    )
                }),
                max_connections: 1000,
            }
        }
        pub fn get_connection_info(&self) -> String {
            ::alloc::__export::must_use({
                ::alloc::fmt::format(
                    format_args!(
                        "Connected to: {0} (max connections: {1})",
                        self.connection_string,
                        self.max_connections,
                    ),
                )
            })
        }
        pub fn set_max_connections(&mut self, max: u32) {
            self.max_connections = max;
        }
        pub fn with_max_connections(&mut self, max: u32) -> &mut Self {
            self.max_connections = max;
            self
        }
        pub fn is_test_environment(&self) -> bool {
            self.connection_string.starts_with("test://")
        }
    }
    pub fn standalone_function() -> String {
        "This is a standalone function".to_string()
    }
    pub fn create_default_calculator() -> Calculator {
        Calculator::new(0.0)
    }
    pub fn main() {
        let mut calc = Calculator::new(10.0);
        let _scientific = Calculator::create_scientific_calculator();
        let _pi = Calculator::get_pi();
        {
            ::std::io::_print(format_args!("Initial value: {0}\n", calc.get_value()));
        };
        calc.set_value(20.0);
        calc.add(5.0).multiply(2.0);
        {
            ::std::io::_print(format_args!("Result: {0}\n", calc.display()));
        };
        let mut user = User::new("alice".to_string(), "alice@example.com".to_string());
        {
            ::std::io::_print(format_args!("User: {0}\n", user.get_display_name()));
        };
        user.activate();
        let mut db = Database::new_test();
        {
            ::std::io::_print(format_args!("Database: {0}\n", db.get_connection_info()));
        };
        db.with_max_connections(50);
        calc.reset().add(100.0).multiply(0.5);
        {
            ::std::io::_print(format_args!("Chained result: {0}\n", calc.display()));
        };
    }
}
