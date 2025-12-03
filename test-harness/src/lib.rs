//! Test Harness for Rust-to-TypeScript Transpilation Verification
//!
//! This module provides a WASM-compatible test harness that can run the same
//! test cases against both the original Rust code and the transpiled TypeScript.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

// Re-export the rust2ts test lib functions for testing
pub use tests::advanced_features;
pub use tests::closure_types_test;
pub use tests::console_test;
pub use tests::mathematical_operations;
pub use tests::match_expressions;
pub use tests::option_types;
pub use tests::parameter_destructuring;
pub use tests::result_types;
pub use tests::shadowing_test;
pub use tests::simple_functions;
pub use tests::test_macros;

// Dynamic dispatch module for parity testing
pub mod dispatch;

#[cfg(feature = "console_error_panic_hook")]
pub use console_error_panic_hook::set_once as set_panic_hook;

/// Test result structure
#[derive(Debug, Clone, Serialize, Deserialize)]
#[wasm_bindgen]
pub struct TestResult {
    name: String,
    passed: bool,
    expected: String,
    actual: String,
    error: Option<String>,
}

#[wasm_bindgen]
impl TestResult {
    #[wasm_bindgen(getter)]
    pub fn name(&self) -> String {
        self.name.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn passed(&self) -> bool {
        self.passed
    }

    #[wasm_bindgen(getter)]
    pub fn expected(&self) -> String {
        self.expected.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn actual(&self) -> String {
        self.actual.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn error(&self) -> Option<String> {
        self.error.clone()
    }
}

/// Test suite results
#[derive(Debug, Clone, Serialize, Deserialize)]
#[wasm_bindgen]
pub struct TestSuiteResult {
    total: u32,
    passed: u32,
    failed: u32,
    results: Vec<TestResult>,
}

#[wasm_bindgen]
impl TestSuiteResult {
    #[wasm_bindgen(getter)]
    pub fn total(&self) -> u32 {
        self.total
    }

    #[wasm_bindgen(getter)]
    pub fn passed(&self) -> u32 {
        self.passed
    }

    #[wasm_bindgen(getter)]
    pub fn failed(&self) -> u32 {
        self.failed
    }

    /// Get results as JSON string
    #[wasm_bindgen(js_name = toJson)]
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// Get a specific result by index
    pub fn get_result(&self, index: usize) -> Option<TestResult> {
        self.results.get(index).cloned()
    }

    /// Get the number of results
    #[wasm_bindgen(js_name = resultCount)]
    pub fn result_count(&self) -> usize {
        self.results.len()
    }
}

// =============================================================================
// Test Cases - These run the same logic on both Rust and TypeScript sides
// =============================================================================

/// Run all Rust-side tests
#[wasm_bindgen(js_name = runRustTests)]
pub fn run_rust_tests() -> TestSuiteResult {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();

    let mut results = Vec::new();

    // Test 1: BigInt literals
    results.push(test_bigint_literals_rust());

    // Test 2: BigInt arithmetic
    results.push(test_bigint_arithmetic_rust());

    // Test 3: Static variables
    results.push(test_static_number_rust());

    // Test 4: Point methods
    results.push(test_point_methods_rust());

    // Test 5: Traffic light duration
    results.push(test_traffic_light_duration_rust());

    // Test 6: Drawable rectangle area
    results.push(test_drawable_rectangle_rust());

    // Test 7: Module functions
    results.push(test_module_functions_rust());

    // Test 8: Enum struct variant matching
    results.push(test_enum_struct_variant_rust());

    let passed = results.iter().filter(|r| r.passed).count() as u32;
    let failed = results.iter().filter(|r| !r.passed).count() as u32;

    TestSuiteResult {
        total: results.len() as u32,
        passed,
        failed,
        results,
    }
}

// =============================================================================
// Individual Test Functions (Rust side)
// =============================================================================

fn test_bigint_literals_rust() -> TestResult {
    let result = advanced_features::test_bigint_literals();
    let expected = 9007199254740993i64;
    TestResult {
        name: "test_bigint_literals".to_string(),
        passed: result == expected,
        expected: expected.to_string(),
        actual: result.to_string(),
        error: None,
    }
}

fn test_bigint_arithmetic_rust() -> TestResult {
    let result = advanced_features::test_bigint_arithmetic();
    let expected = 3000000000000i64;
    TestResult {
        name: "test_bigint_arithmetic".to_string(),
        passed: result == expected,
        expected: expected.to_string(),
        actual: result.to_string(),
        error: None,
    }
}

fn test_static_number_rust() -> TestResult {
    let result = advanced_features::get_static_number();
    let expected = 42;
    TestResult {
        name: "test_static_number".to_string(),
        passed: result == expected,
        expected: expected.to_string(),
        actual: result.to_string(),
        error: None,
    }
}

fn test_point_methods_rust() -> TestResult {
    let result = advanced_features::test_point_methods();
    let expected = 5.0; // sqrt(3^2 + 4^2) = 5
    TestResult {
        name: "test_point_methods".to_string(),
        passed: (result - expected).abs() < 0.0001,
        expected: expected.to_string(),
        actual: result.to_string(),
        error: None,
    }
}

fn test_traffic_light_duration_rust() -> TestResult {
    let result = advanced_features::test_traffic_light();
    let expected = 60; // Red light duration
    TestResult {
        name: "test_traffic_light_duration".to_string(),
        passed: result == expected,
        expected: expected.to_string(),
        actual: result.to_string(),
        error: None,
    }
}

fn test_drawable_rectangle_rust() -> TestResult {
    let result = advanced_features::test_drawable_rectangle();
    let expected = 50.0; // 10 * 5
    TestResult {
        name: "test_drawable_rectangle".to_string(),
        passed: (result - expected).abs() < 0.0001,
        expected: expected.to_string(),
        actual: result.to_string(),
        error: None,
    }
}

fn test_module_functions_rust() -> TestResult {
    let result = advanced_features::math_utils::math_add(10, 20);
    let expected = 30;
    TestResult {
        name: "test_module_functions".to_string(),
        passed: result == expected,
        expected: expected.to_string(),
        actual: result.to_string(),
        error: None,
    }
}

fn test_enum_struct_variant_rust() -> TestResult {
    let msg = advanced_features::Message::Move { x: 10, y: 20 };
    let result = advanced_features::process_message(msg);
    let expected = "Move to (10, 20)";
    TestResult {
        name: "test_enum_struct_variant".to_string(),
        passed: result == expected,
        expected: expected.to_string(),
        actual: result,
        error: None,
    }
}

// =============================================================================
// Exported test case definitions for TypeScript side
// =============================================================================

/// Get test case definitions as JSON for the TypeScript runner
#[wasm_bindgen(js_name = getTestCases)]
pub fn get_test_cases() -> String {
    let test_cases = vec![
        TestCaseDefinition {
            name: "test_bigint_literals".to_string(),
            function: "testBigintLiterals".to_string(),
            args: None,
            expected: "9007199254740993".to_string(),
            comparison: "bigint_eq".to_string(),
        },
        TestCaseDefinition {
            name: "test_bigint_arithmetic".to_string(),
            function: "testBigintArithmetic".to_string(),
            args: None,
            expected: "3000000000000".to_string(),
            comparison: "bigint_eq".to_string(),
        },
        TestCaseDefinition {
            name: "test_static_number".to_string(),
            function: "getStaticNumber".to_string(),
            args: None,
            expected: "42".to_string(),
            comparison: "eq".to_string(),
        },
        TestCaseDefinition {
            name: "test_point_methods".to_string(),
            function: "testPointMethods".to_string(),
            args: None,
            expected: "5".to_string(),
            comparison: "float_eq".to_string(),
        },
        TestCaseDefinition {
            name: "test_traffic_light_duration".to_string(),
            function: "testTrafficLight".to_string(),
            args: None,
            expected: "60".to_string(),
            comparison: "eq".to_string(),
        },
        TestCaseDefinition {
            name: "test_drawable_rectangle".to_string(),
            function: "testDrawableRectangle".to_string(),
            args: None,
            expected: "50".to_string(),
            comparison: "float_eq".to_string(),
        },
        TestCaseDefinition {
            name: "test_module_functions".to_string(),
            function: "mathUtils.add".to_string(),
            args: Some(vec!["10".to_string(), "20".to_string()]),
            expected: "30".to_string(),
            comparison: "eq".to_string(),
        },
        TestCaseDefinition {
            name: "test_enum_struct_variant".to_string(),
            function: "processMessage".to_string(),
            args: Some(vec![r#"{ "tag": "Move", "x": 10, "y": 20 }"#.to_string()]),
            expected: "Move to (10, 20)".to_string(),
            comparison: "eq".to_string(),
        },
    ];

    serde_json::to_string_pretty(&test_cases).unwrap_or_default()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct TestCaseDefinition {
    name: String,
    function: String,
    args: Option<Vec<String>>,
    expected: String,
    comparison: String,
}

// =============================================================================
// Utility functions
// =============================================================================

/// Initialize the WASM module
#[wasm_bindgen(start)]
pub fn init() {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

/// Get version info
#[wasm_bindgen(js_name = getVersion)]
pub fn get_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
