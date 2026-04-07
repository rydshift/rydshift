// Vanilla Playground - Library generated from Rust
// Data models and business logic transpiled by rydshift

// Import web API modules from mirror library for DOM interaction
use mirror::web_api::{console, document, window};

/// Initialize the application - called from JavaScript
pub fn init_app() {
    console::log("App initialized!");
}

/// Show a greeting alert
pub fn show_alert(message: &str) {
    window::alert(message);
}

/// Get an element by ID and log it
pub fn get_element_and_log(id: &str) {
    let _element = document::get_element_by_id(id);
    console::log("Got element");
}

/// A simple user struct
#[derive(Debug, Clone)]
pub struct User {
    pub id: u32,
    pub name: String,
    pub email: String,
    pub active: bool,
}

impl User {
    pub fn new(id: u32, name: String, email: String) -> Self {
        Self {
            id,
            name,
            email,
            active: true,
        }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn deactivate(&mut self) {
        self.active = false;
    }

    pub fn display_name(&self) -> String {
        format!("{} ({})", self.name, self.email)
    }
}

/// Status enum for operations
#[derive(Debug)]
pub enum Status {
    Success,
    Pending,
    Failed(String),
}

/// Simple counter for testing state
#[derive(Debug, Default)]
pub struct Counter {
    value: i32,
}

impl Counter {
    pub fn new() -> Self {
        Self { value: 0 }
    }

    pub fn with_value(value: i32) -> Self {
        Self { value }
    }

    pub fn get(&self) -> i32 {
        self.value
    }

    pub fn increment(&mut self) {
        self.value += 1;
    }

    pub fn decrement(&mut self) {
        self.value -= 1;
    }

    pub fn add(&mut self, n: i32) {
        self.value += n;
    }

    pub fn reset(&mut self) {
        self.value = 0;
    }
}

// ============================================================================
// Utility Functions
// ============================================================================

/// Simple math utilities
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn multiply(a: i32, b: i32) -> i32 {
    a * b
}

pub fn factorial(n: u32) -> u32 {
    if n <= 1 {
        1
    } else {
        n * factorial(n - 1)
    }
}

pub fn is_even(n: i32) -> bool {
    n % 2 == 0
}

/// String utilities
pub fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}
