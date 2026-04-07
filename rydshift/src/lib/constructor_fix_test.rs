#![allow(warnings)]
// Test file to verify constructor logic, Result types, and method chaining fixes
pub struct TestClass {
    pub value: i32,
    pub name: String,
}

impl TestClass {
    // Static constructor method - should generate TestClass.new(), not new TestClass()
    pub fn new(value: i32) -> Self {
        TestClass {
            value,
            name: "Test".to_string(),
        }
    }

    // Static factory method
    pub fn create_default() -> Self {
        TestClass::new(0)
    }

    // Instance method returning &mut Self for chaining - should return TestClass type
    pub fn increment(&mut self) -> &mut Self {
        self.value += 1;
        self
    }

    // Instance method returning &mut Self for chaining
    pub fn multiply(&mut self, factor: i32) -> &mut Self {
        self.value *= factor;
        self
    }

    // Instance method returning void Result - should use { ok: undefined }
    pub fn validate(&mut self) -> Result<(), String> {
        if self.value >= 0 {
            Ok(())
        } else {
            Err("Value cannot be negative".to_string())
        }
    }

    // Instance method returning value Result
    pub fn get_doubled(&self) -> Result<i32, String> {
        if self.value <= 1000 {
            Ok(self.value * 2)
        } else {
            Err("Value too large to double".to_string())
        }
    }

    // Instance method that uses void Result internally
    pub fn reset_if_valid(&mut self) -> Result<(), String> {
        match self.validate() {
            Ok(()) => {
                self.value = 0;
                Ok(())
            }
            Err(e) => Err(e),
        }
    }
}

// Test function demonstrating proper constructor calls
pub fn test_constructor_calls() -> TestClass {
    // This should call TestClass.new(42), not new TestClass(42)
    let instance = TestClass::new(42);

    // This should call TestClass.createDefault(), not new TestClass()
    let _default_instance = TestClass::create_default();

    instance
}

// Test function demonstrating method chaining
pub fn test_method_chaining() -> i32 {
    let mut instance = TestClass::new(5);

    // Method chaining should work properly with correct return types
    instance.increment().multiply(3).increment();

    instance.value
}

// Test function demonstrating void Result handling
pub fn test_void_result() -> String {
    let mut instance = TestClass::new(10);

    match instance.validate() {
        Ok(()) => "Validation passed".to_string(),
        Err(e) => format!("Validation failed: {}", e),
    }
}

// Test function demonstrating value Result handling
pub fn test_value_result() -> String {
    let instance = TestClass::new(25);

    match instance.get_doubled() {
        Ok(doubled) => format!("Doubled value: {}", doubled),
        Err(e) => format!("Error: {}", e),
    }
}

// Test function with complex Result chains
pub fn test_result_chain() -> String {
    let mut instance = TestClass::new(-5);

    // This should handle void Result properly
    match instance.reset_if_valid() {
        Ok(()) => "Reset successful".to_string(),
        Err(e) => format!("Reset failed: {}", e),
    }
}

// Main function to test all functionality
pub fn main() {
    // Test constructor calls
    let test_instance = test_constructor_calls();
    println!("Constructor test: {}", test_instance.value);

    // Test method chaining
    let chained_result = test_method_chaining();
    println!("Method chaining result: {}", chained_result);

    // Test void Result
    let void_result = test_void_result();
    println!("Void Result test: {}", void_result);

    // Test value Result
    let value_result = test_value_result();
    println!("Value Result test: {}", value_result);

    // Test Result chain
    let chain_result = test_result_chain();
    println!("Result chain test: {}", chain_result);

    // Additional method chaining test
    let mut final_test = TestClass::new(1);
    final_test.increment().multiply(10).increment();
    println!("Final chaining test: {}", final_test.value);
}
