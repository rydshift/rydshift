// Comprehensive test for static vs instance method handling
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
    // Static method - no self parameter (constructor)
    pub fn new(initial_value: f64) -> Self {
        Calculator {
            value: initial_value,
            precision: 2,
            name: "Calculator".to_string(),
        }
    }

    // Static method - no self parameter (factory method)
    pub fn create_scientific_calculator() -> Self {
        Calculator {
            value: 0.0,
            precision: 10,
            name: "Scientific Calculator".to_string(),
        }
    }

    // Static method - no self parameter (utility function)
    pub fn get_pi() -> f64 {
        3.2342342343
    }

    // Static method with parameters
    pub fn create_with_precision(initial_value: f64, precision: u8) -> Self {
        Calculator {
            value: initial_value,
            precision,
            name: "Custom Calculator".to_string(),
        }
    }

    // Instance method - has &self parameter
    pub fn get_value(&self) -> f64 {
        self.value
    }

    // Instance method - has &mut self parameter
    pub fn set_value(&mut self, new_value: f64) {
        self.value = new_value;
    }

    // Instance method returning Self
    pub fn reset(&mut self) -> &mut Self {
        self.value = 0.0;
        self
    }

    // Instance method with complex logic
    pub fn add(&mut self, other: f64) -> &mut Self {
        self.value += other;
        self
    }

    // Instance method
    pub fn multiply(&mut self, factor: f64) -> &mut Self {
        self.value *= factor;
        self
    }

    // Instance method returning formatted result
    pub fn display(&self) -> String {
        format!(
            "{}: {:.precision$}",
            self.name,
            self.value,
            precision = self.precision as usize
        )
    }

    // Static method returning a different type
    pub fn get_supported_operations() -> Vec<String> {
        vec![
            "add".to_string(),
            "subtract".to_string(),
            "multiply".to_string(),
            "divide".to_string(),
        ]
    }
}

impl User {
    // Static constructor
    pub fn new(username: String, email: String) -> Self {
        User {
            id: Self::generate_id(),
            username,
            email,
            is_active: true,
        }
    }

    // Static method called by constructor
    fn generate_id() -> u32 {
        42 // Simplified ID generation
    }

    // Static factory method
    pub fn create_admin(username: String, email: String) -> Self {
        let mut user = Self::new(username, email);
        user.is_active = true;
        user
    }

    // Static method with validation
    pub fn is_valid_email(email: &str) -> bool {
        email.contains("@") && email.contains(".")
    }

    // Instance method
    pub fn get_display_name(&self) -> String {
        format!("{}#{}", self.username, self.id)
    }

    // Instance method modifying state
    pub fn deactivate(&mut self) {
        self.is_active = false;
    }

    // Instance method returning Self
    pub fn activate(&mut self) -> &mut Self {
        self.is_active = true;
        self
    }

    // Instance method with parameters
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
    // Static constructor with default values
    pub fn new_with_connection(connection_string: String) -> Self {
        Database {
            connection_string,
            max_connections: 100,
        }
    }

    // Static factory for testing
    pub fn new_test() -> Self {
        Database {
            connection_string: "test://localhost:5432/test_db".to_string(),
            max_connections: 10,
        }
    }

    // Static factory for production
    pub fn create_production_database(host: String, port: u16, database_name: String) -> Self {
        Database {
            connection_string: format!("postgresql://{}:{}/{}", host, port, database_name),
            max_connections: 1000,
        }
    }

    // Instance method
    pub fn get_connection_info(&self) -> String {
        format!(
            "Connected to: {} (max connections: {})",
            self.connection_string, self.max_connections
        )
    }

    // Instance method modifying configuration
    pub fn set_max_connections(&mut self, max: u32) {
        self.max_connections = max;
    }

    // Instance method returning Self for method chaining
    pub fn with_max_connections(&mut self, max: u32) -> &mut Self {
        self.max_connections = max;
        self
    }

    // Instance method
    pub fn is_test_environment(&self) -> bool {
        self.connection_string.starts_with("test://")
    }
}

// Standalone functions for comparison (should not be affected by method logic)
pub fn standalone_function() -> String {
    "This is a standalone function".to_string()
}

pub fn create_default_calculator() -> Calculator {
    Calculator::new(0.0)
}

pub fn main() {
    // Test static method calls
    let mut calc = Calculator::new(10.0);
    let scientific = Calculator::create_scientific_calculator();
    let pi = Calculator::get_pi();
    let custom = Calculator::create_with_precision(1.2345, 3);
    println!("scientific.display() = {:?}", scientific.display());
    println!("Calculator::get_pi() = {:?}", pi);
    println!("custom.display() = {:?}", custom.display());
    println!(
        "Calculator::get_supported_operations() = {:?}",
        Calculator::get_supported_operations()
    );

    // Test instance method calls
    println!("Initial value: {}", calc.get_value());
    calc.set_value(20.0);
    calc.add(5.0).multiply(2.0);
    println!("Result: {}", calc.display());

    // Test user static and instance methods
    let mut user = User::new("alice".to_string(), "alice@example.com".to_string());
    println!("User: {}", user.get_display_name());
    user.activate();
    user.deactivate();
    println!("user.is_active after deactivate = {:?}", user.is_active);
    user.activate();
    println!(
        "user.update_email(valid) = {:?}",
        user.update_email("alice@new.example".to_string())
    );
    println!(
        "user.update_email(invalid) = {:?}",
        user.update_email("invalid".to_string())
    );
    let admin = User::create_admin("root".to_string(), "root@example.com".to_string());
    println!("admin.get_display_name() = {:?}", admin.get_display_name());

    // Test database methods
    let mut db = Database::new_test();
    println!("Database: {}", db.get_connection_info());
    db.with_max_connections(50);
    db.set_max_connections(25);
    println!("db.is_test_environment() = {:?}", db.is_test_environment());
    let connection = Database::new_with_connection("memory://local".to_string());
    println!(
        "connection.get_connection_info() = {:?}",
        connection.get_connection_info()
    );
    let production =
        Database::create_production_database("db.example".to_string(), 5432, "app".to_string());
    println!(
        "production.get_connection_info() = {:?}",
        production.get_connection_info()
    );
    println!(
        "production.is_test_environment() = {:?}",
        production.is_test_environment()
    );

    // Test method chaining
    calc.reset().add(100.0).multiply(0.5);
    println!("Chained result: {}", calc.display());
    println!("standalone_function() = {:?}", standalone_function());
    println!(
        "create_default_calculator().display() = {:?}",
        create_default_calculator().display()
    );
}
