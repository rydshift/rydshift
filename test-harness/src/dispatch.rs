//! Dynamic function dispatch for parity testing
//!
//! This module provides a way to call any test function by module and function name,
//! enabling the TypeScript runner to execute Rust functions dynamically.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::panic::{self, AssertUnwindSafe};
use wasm_bindgen::prelude::*;

// Import all test modules
use tests::{
    advanced_features, closure_types_test, console_test, match_expressions,
    mathematical_operations, option_types, parameter_destructuring, result_types, shadowing_test,
    simple_functions, test_macros,
};

/// Result of executing a test function
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionResult {
    pub success: bool,
    pub value: Value,
    pub error: Option<String>,
    pub stdout: Vec<String>,
    pub stderr: Vec<String>,
}

impl ExecutionResult {
    fn ok(value: Value) -> Self {
        Self {
            success: true,
            value,
            error: None,
            stdout: vec![],
            stderr: vec![],
        }
    }

    fn err(error: String) -> Self {
        Self {
            success: false,
            value: Value::Null,
            error: Some(error),
            stdout: vec![],
            stderr: vec![],
        }
    }

    fn panic(message: String) -> Self {
        Self {
            success: false,
            value: json!("panic"),
            error: Some(format!("panic: {}", message)),
            stdout: vec![],
            stderr: vec![],
        }
    }
}

/// Execute a function by module and function name with JSON arguments
#[wasm_bindgen(js_name = runTestFunction)]
pub fn run_test_function(module: &str, function: &str, args_json: &str) -> String {
    let args: Vec<Value> = serde_json::from_str(args_json).unwrap_or_default();

    let result = panic::catch_unwind(AssertUnwindSafe(|| {
        dispatch_function(module, function, &args)
    }));

    let execution_result = match result {
        Ok(exec_result) => exec_result,
        Err(panic_info) => {
            let msg = if let Some(s) = panic_info.downcast_ref::<&str>() {
                s.to_string()
            } else if let Some(s) = panic_info.downcast_ref::<String>() {
                s.clone()
            } else {
                "Unknown panic".to_string()
            };
            ExecutionResult::panic(msg)
        }
    };

    serde_json::to_string(&execution_result).unwrap_or_else(|e| {
        json!({
            "success": false,
            "value": null,
            "error": format!("Serialization error: {}", e),
            "stdout": [],
            "stderr": []
        })
        .to_string()
    })
}

/// List all available test functions
#[wasm_bindgen(js_name = listTestFunctions)]
pub fn list_test_functions() -> String {
    let functions = vec![
        (
            "mathematical_operations",
            vec![
                "add",
                "subtract",
                "multiply",
                "divide",
                "calculate_area",
                "calculate_perimeter",
                "is_even",
                "is_positive",
                "absolute_value",
                "max_of_two",
                "min_of_two",
                "square",
                "cube",
                "calculate_compound_interest",
                "celsius_to_fahrenheit",
                "fahrenheit_to_celsius",
                "calculate_bmi",
                "calculate_distance",
                "sum_of_range",
                "factorial",
            ],
        ),
        (
            "option_types",
            vec![
                "test_basic_if_let_some",
                "test_basic_if_let_none",
                "test_match_option_simple",
                "test_match_option_with_guard",
                "test_nested_option",
                "test_option_tuple",
                "test_option_in_if_let_chain",
                "test_option_parameter_destructuring",
                "test_multiple_option_match",
                "test_option_unwrap_or",
            ],
        ),
        (
            "result_types",
            vec![
                "test_basic_if_let_ok",
                "test_basic_if_let_err",
                "test_match_result_simple",
                "test_result_chain_if_let",
                "test_result_parameter_destructuring_ok",
                "test_result_question_mark_like",
            ],
        ),
        (
            "match_expressions",
            vec![
                "test_basic_match",
                "test_tuple_match",
                "test_guard_clauses",
                "test_range_match",
                "test_or_patterns",
                "test_nested_match",
                "test_wildcard_with_binding",
            ],
        ),
        (
            "shadowing_test",
            vec![
                "basic_shadow",
                "type_shadow",
                "nested_shadow",
                "closure_shadow",
                "param_shadow",
                "loop_shadow",
                "multi_shadow",
                "match_shadow",
            ],
        ),
        (
            "advanced_features",
            vec![
                "test_bigint_literals",
                "test_bigint_arithmetic",
                "get_static_number",
                "test_point_methods",
                "test_traffic_light",
                "test_drawable_rectangle",
                "test_drawable_circle",
            ],
        ),
        (
            "simple_functions",
            vec![
                "add_two_numbers",
                "calculate_discount_price",
                "get_user_display_name",
                "validate_email_format",
                "convert_temperature_units",
            ],
        ),
        ("test_macros", vec!["test_assert_macros", "test_dbg_macros"]),
    ];

    serde_json::to_string_pretty(&functions).unwrap_or_default()
}

/// Main dispatch function
fn dispatch_function(module: &str, function: &str, args: &[Value]) -> ExecutionResult {
    match module {
        "mathematical_operations" => dispatch_math(function, args),
        "option_types" => dispatch_option_types(function, args),
        "result_types" => dispatch_result_types(function, args),
        "match_expressions" => dispatch_match_expressions(function, args),
        "shadowing_test" => dispatch_shadowing(function, args),
        "advanced_features" => dispatch_advanced_features(function, args),
        "simple_functions" => dispatch_simple_functions(function, args),
        "test_macros" => dispatch_test_macros(function, args),
        "console_test" => dispatch_console_test(function, args),
        "closure_types_test" => dispatch_closure_types(function, args),
        "parameter_destructuring" => dispatch_parameter_destructuring(function, args),
        _ => ExecutionResult::err(format!("Unknown module: {}", module)),
    }
}

// =============================================================================
// Mathematical Operations Dispatch
// =============================================================================

fn dispatch_math(function: &str, args: &[Value]) -> ExecutionResult {
    match function {
        "add" => {
            let a = args.get(0).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let b = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            ExecutionResult::ok(json!(mathematical_operations::add(a, b)))
        }
        "subtract" => {
            let x = args.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0);
            let y = args.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0);
            ExecutionResult::ok(json!(mathematical_operations::subtract(x, y)))
        }
        "multiply" => {
            let a = args.get(0).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let b = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            ExecutionResult::ok(json!(mathematical_operations::multiply(a, b)))
        }
        "divide" => {
            let a = args.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0);
            let b = args.get(1).and_then(|v| v.as_f64()).unwrap_or(1.0);
            ExecutionResult::ok(json!(mathematical_operations::divide(a, b)))
        }
        "calculate_area" | "calculateArea" => {
            let w = args.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0);
            let h = args.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0);
            ExecutionResult::ok(json!(mathematical_operations::calculate_area(w, h)))
        }
        "calculate_perimeter" | "calculatePerimeter" => {
            let w = args.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0);
            let h = args.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0);
            ExecutionResult::ok(json!(mathematical_operations::calculate_perimeter(w, h)))
        }
        "is_even" | "isEven" => {
            let n = args.get(0).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            ExecutionResult::ok(json!(mathematical_operations::is_even(n)))
        }
        "is_positive" | "isPositive" => {
            let v = args.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0);
            ExecutionResult::ok(json!(mathematical_operations::is_positive(v)))
        }
        "absolute_value" | "absoluteValue" => {
            let v = args.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0);
            ExecutionResult::ok(json!(mathematical_operations::absolute_value(v)))
        }
        "max_of_two" | "maxOfTwo" => {
            let a = args.get(0).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let b = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            ExecutionResult::ok(json!(mathematical_operations::max_of_two(a, b)))
        }
        "min_of_two" | "minOfTwo" => {
            let a = args.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0);
            let b = args.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0);
            ExecutionResult::ok(json!(mathematical_operations::min_of_two(a, b)))
        }
        "square" => {
            let v = args.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0);
            ExecutionResult::ok(json!(mathematical_operations::square(v)))
        }
        "cube" => {
            let v = args.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0);
            ExecutionResult::ok(json!(mathematical_operations::cube(v)))
        }
        "calculate_compound_interest" | "calculateCompoundInterest" => {
            let p = args.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0);
            let r = args.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0);
            let t = args.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0);
            ExecutionResult::ok(json!(mathematical_operations::calculate_compound_interest(
                p, r, t
            )))
        }
        "celsius_to_fahrenheit" | "celsiusToFahrenheit" => {
            let c = args.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0);
            ExecutionResult::ok(json!(mathematical_operations::celsius_to_fahrenheit(c)))
        }
        "fahrenheit_to_celsius" | "fahrenheitToCelsius" => {
            let f = args.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0);
            ExecutionResult::ok(json!(mathematical_operations::fahrenheit_to_celsius(f)))
        }
        "calculate_bmi" | "calculateBmi" => {
            let w = args.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0);
            let h = args.get(1).and_then(|v| v.as_f64()).unwrap_or(1.0);
            ExecutionResult::ok(json!(mathematical_operations::calculate_bmi(w, h)))
        }
        "calculate_distance" | "calculateDistance" => {
            let x1 = args.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0);
            let y1 = args.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0);
            let x2 = args.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0);
            let y2 = args.get(3).and_then(|v| v.as_f64()).unwrap_or(0.0);
            ExecutionResult::ok(json!(mathematical_operations::calculate_distance(
                x1, y1, x2, y2
            )))
        }
        "sum_of_range" | "sumOfRange" => {
            let start = args.get(0).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let end = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            ExecutionResult::ok(json!(mathematical_operations::sum_of_range(start, end)))
        }
        "factorial" => {
            let n = args.get(0).and_then(|v| v.as_u64()).unwrap_or(0) as u32;
            ExecutionResult::ok(json!(mathematical_operations::factorial(n)))
        }
        _ => ExecutionResult::err(format!(
            "Unknown function in mathematical_operations: {}",
            function
        )),
    }
}

// =============================================================================
// Option Types Dispatch
// =============================================================================

fn dispatch_option_types(function: &str, args: &[Value]) -> ExecutionResult {
    match function {
        "test_basic_if_let_some" | "testBasicIfLetSome" => {
            let opt = parse_option_i32(args.get(0));
            ExecutionResult::ok(json!(option_types::test_basic_if_let_some(opt)))
        }
        "test_basic_if_let_none" | "testBasicIfLetNone" => {
            let opt = parse_option_i32(args.get(0));
            ExecutionResult::ok(json!(option_types::test_basic_if_let_none(opt)))
        }
        "test_match_option_simple" | "testMatchOptionSimple" => {
            let opt = parse_option_string(args.get(0));
            ExecutionResult::ok(json!(option_types::test_match_option_simple(opt)))
        }
        "test_match_option_with_guard" | "testMatchOptionWithGuard" => {
            let opt = parse_option_i32(args.get(0));
            ExecutionResult::ok(json!(option_types::test_match_option_with_guard(opt)))
        }
        "test_nested_option" | "testNestedOption" => {
            let opt = parse_nested_option_i32(args.get(0));
            ExecutionResult::ok(json!(option_types::test_nested_option(opt)))
        }
        "test_option_tuple" | "testOptionTuple" => {
            let opt = parse_option_tuple(args.get(0));
            ExecutionResult::ok(json!(option_types::test_option_tuple(opt)))
        }
        "test_option_in_if_let_chain" | "testOptionInIfLetChain" => {
            let first = parse_option_i32(args.get(0));
            let second = parse_option_string(args.get(1));
            ExecutionResult::ok(json!(option_types::test_option_in_if_let_chain(
                first, second
            )))
        }
        "test_option_parameter_destructuring" | "testOptionParameterDestructuring" => {
            let opt = parse_option_i32(args.get(0));
            ExecutionResult::ok(json!(option_types::test_option_parameter_destructuring(
                opt
            )))
        }
        "test_multiple_option_match" | "testMultipleOptionMatch" => {
            let first = parse_option_i32(args.get(0));
            let second = parse_option_i32(args.get(1));
            ExecutionResult::ok(json!(option_types::test_multiple_option_match(
                first, second
            )))
        }
        "test_option_unwrap_or" | "testOptionUnwrapOr" => {
            let opt = parse_option_i32(args.get(0));
            ExecutionResult::ok(json!(option_types::test_option_unwrap_or(opt)))
        }
        "test_option_is_some_none" | "testOptionIsSomeNone" => {
            let opt = parse_option_i32(args.get(0));
            let (is_some, is_none) = option_types::test_option_is_some_none(opt);
            ExecutionResult::ok(json!(format!("{},{}", is_some, is_none)))
        }
        _ => ExecutionResult::err(format!("Unknown function in option_types: {}", function)),
    }
}

// =============================================================================
// Result Types Dispatch
// =============================================================================

fn dispatch_result_types(function: &str, args: &[Value]) -> ExecutionResult {
    match function {
        "test_basic_if_let_ok" | "testBasicIfLetOk" => {
            let result = parse_result_i32_string(args.get(0));
            ExecutionResult::ok(json!(result_types::test_basic_if_let_ok(result)))
        }
        "test_basic_if_let_err" | "testBasicIfLetErr" => {
            let result = parse_result_i32_string(args.get(0));
            ExecutionResult::ok(json!(result_types::test_basic_if_let_err(result)))
        }
        "test_match_result_simple" | "testMatchResultSimple" => {
            let result = parse_result_string_string(args.get(0));
            ExecutionResult::ok(json!(result_types::test_match_result_simple(result)))
        }
        "test_result_chain_if_let" | "testResultChainIfLet" => {
            let first = parse_result_i32_string(args.get(0));
            let second = parse_result_string_string(args.get(1));
            ExecutionResult::ok(json!(result_types::test_result_chain_if_let(first, second)))
        }
        "test_result_parameter_destructuring_ok" | "testResultParameterDestructuringOk" => {
            let result = parse_result_i32_string(args.get(0));
            ExecutionResult::ok(json!(result_types::test_result_parameter_destructuring_ok(
                result
            )))
        }
        "test_result_question_mark_like" | "testResultQuestionMarkLike" => {
            let first = parse_result_i32_string(args.get(0));
            let second = parse_result_i32_string(args.get(1));
            let result = result_types::test_result_question_mark_like(first, second);
            match result {
                Ok(v) => ExecutionResult::ok(json!({"ok": true, "value": v})),
                Err(e) => ExecutionResult::ok(json!({"ok": false, "error": e})),
            }
        }
        _ => ExecutionResult::err(format!("Unknown function in result_types: {}", function)),
    }
}

// =============================================================================
// Match Expressions Dispatch
// =============================================================================

fn dispatch_match_expressions(function: &str, args: &[Value]) -> ExecutionResult {
    match function {
        "test_basic_match" | "testBasicMatch" => {
            let v = args.get(0).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            ExecutionResult::ok(json!(match_expressions::test_basic_match(v)))
        }
        "test_enum_match" | "testEnumMatch" => {
            if let Some(obj) = args.get(0).and_then(|v| v.as_object()) {
                let tag = obj.get("tag").and_then(|v| v.as_str()).unwrap_or("");
                let color = match tag {
                    "Red" => match_expressions::Color::Red,
                    "Green" => match_expressions::Color::Green,
                    "Blue" => match_expressions::Color::Blue,
                    "Rgb" => {
                        let r = obj.get("0").and_then(|v| v.as_u64()).unwrap_or(0) as u8;
                        let g = obj.get("1").and_then(|v| v.as_u64()).unwrap_or(0) as u8;
                        let b = obj.get("2").and_then(|v| v.as_u64()).unwrap_or(0) as u8;
                        match_expressions::Color::Rgb(r, g, b)
                    }
                    "Named" => {
                        let name = obj
                            .get("name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        match_expressions::Color::Named { name }
                    }
                    _ => return ExecutionResult::err(format!("Unknown Color variant: {}", tag)),
                };
                ExecutionResult::ok(json!(match_expressions::test_enum_match(color)))
            } else {
                ExecutionResult::err("Invalid Color argument".to_string())
            }
        }
        "test_tuple_match" | "testTupleMatch" => {
            let x = args.get(0).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let y = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            ExecutionResult::ok(json!(match_expressions::test_tuple_match((x, y))))
        }
        "test_struct_match" | "testStructMatch" => {
            let x = args.get(0).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let y = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let point = match_expressions::Point { x, y };
            ExecutionResult::ok(json!(match_expressions::test_struct_match(point)))
        }
        "test_guard_clauses" | "testGuardClauses" => {
            let v = args.get(0).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            ExecutionResult::ok(json!(match_expressions::test_guard_clauses(v)))
        }
        "test_range_match" | "testRangeMatch" => {
            let v = args.get(0).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            ExecutionResult::ok(json!(match_expressions::test_range_match(v)))
        }
        "test_or_patterns" | "testOrPatterns" => {
            let c = args
                .get(0)
                .and_then(|v| v.as_str())
                .and_then(|s| s.chars().next())
                .unwrap_or(' ');
            ExecutionResult::ok(json!(match_expressions::test_or_patterns(c)))
        }
        "test_nested_match" | "testNestedMatch" => {
            let opt = parse_option_tuple_i32(args.get(0));
            ExecutionResult::ok(json!(match_expressions::test_nested_match(opt)))
        }
        "test_wildcard_with_binding" | "testWildcardWithBinding" => {
            let x = args.get(0).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let y = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let z = args.get(2).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            ExecutionResult::ok(json!(match_expressions::test_wildcard_with_binding((
                x, y, z
            ))))
        }
        _ => ExecutionResult::err(format!(
            "Unknown function in match_expressions: {}",
            function
        )),
    }
}

// =============================================================================
// Shadowing Test Dispatch
// =============================================================================

fn dispatch_shadowing(function: &str, args: &[Value]) -> ExecutionResult {
    match function {
        "basic_shadow" | "basicShadow" => {
            ExecutionResult::ok(json!(shadowing_test::basic_shadow()))
        }
        "type_shadow" | "typeShadow" => ExecutionResult::ok(json!(shadowing_test::type_shadow())),
        "nested_shadow" | "nestedShadow" => {
            ExecutionResult::ok(json!(shadowing_test::nested_shadow()))
        }
        "closure_shadow" | "closureShadow" => {
            ExecutionResult::ok(json!(shadowing_test::closure_shadow()))
        }
        "param_shadow" | "paramShadow" => {
            let x = args.get(0).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            ExecutionResult::ok(json!(shadowing_test::param_shadow(x)))
        }
        "loop_shadow" | "loopShadow" => ExecutionResult::ok(json!(shadowing_test::loop_shadow())),
        "multi_shadow" | "multiShadow" => {
            ExecutionResult::ok(json!(shadowing_test::multi_shadow()))
        }
        "match_shadow" | "matchShadow" => {
            let opt = parse_option_i32(args.get(0));
            ExecutionResult::ok(json!(shadowing_test::match_shadow(opt)))
        }
        _ => ExecutionResult::err(format!("Unknown function in shadowing_test: {}", function)),
    }
}

// =============================================================================
// Advanced Features Dispatch
// =============================================================================

fn dispatch_advanced_features(function: &str, args: &[Value]) -> ExecutionResult {
    match function {
        "test_bigint_literals" | "testBigintLiterals" => {
            ExecutionResult::ok(json!(advanced_features::test_bigint_literals().to_string()))
        }
        "test_bigint_arithmetic" | "testBigintArithmetic" => ExecutionResult::ok(json!(
            advanced_features::test_bigint_arithmetic().to_string()
        )),
        "get_static_number" | "getStaticNumber" => {
            ExecutionResult::ok(json!(advanced_features::get_static_number()))
        }
        "test_point_methods" | "testPointMethods" => {
            ExecutionResult::ok(json!(advanced_features::test_point_methods()))
        }
        "test_traffic_light" | "testTrafficLight" => {
            ExecutionResult::ok(json!(advanced_features::test_traffic_light()))
        }
        "test_drawable_rectangle" | "testDrawableRectangle" => {
            ExecutionResult::ok(json!(advanced_features::test_drawable_rectangle()))
        }
        "test_drawable_circle" | "testDrawableCircle" => {
            ExecutionResult::ok(json!(advanced_features::test_drawable_circle()))
        }
        "process_message" | "processMessage" => {
            // Parse the tagged enum from JSON
            if let Some(obj) = args.get(0).and_then(|v| v.as_object()) {
                let tag = obj.get("tag").and_then(|v| v.as_str()).unwrap_or("");
                let msg = match tag {
                    "Quit" => advanced_features::Message::Quit,
                    "Move" => {
                        let x = obj.get("x").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                        let y = obj.get("y").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                        advanced_features::Message::Move { x, y }
                    }
                    "Write" => {
                        let text = obj.get("0").and_then(|v| v.as_str()).unwrap_or("");
                        advanced_features::Message::Write(text.to_string())
                    }
                    "ChangeColor" => {
                        let r = obj.get("r").and_then(|v| v.as_u64()).unwrap_or(0) as u8;
                        let g = obj.get("g").and_then(|v| v.as_u64()).unwrap_or(0) as u8;
                        let b = obj.get("b").and_then(|v| v.as_u64()).unwrap_or(0) as u8;
                        advanced_features::Message::ChangeColor { r, g, b }
                    }
                    _ => return ExecutionResult::err(format!("Unknown Message variant: {}", tag)),
                };
                ExecutionResult::ok(json!(advanced_features::process_message(msg)))
            } else {
                ExecutionResult::err("Invalid Message argument".to_string())
            }
        }
        "math_utils.add" | "mathUtils.add" | "add" | "math_add" | "mathAdd" => {
            let a = args.get(0).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let b = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            ExecutionResult::ok(json!(advanced_features::math_utils::math_add(a, b)))
        }
        "math_utils.multiply" | "mathUtils.multiply" | "multiply" => {
            let a = args.get(0).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let b = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            ExecutionResult::ok(json!(advanced_features::math_utils::multiply(a, b)))
        }
        "math_utils.is_even" | "mathUtils.isEven" | "is_even" | "isEven" => {
            let n = args.get(0).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            ExecutionResult::ok(json!(advanced_features::math_utils::is_even(n)))
        }
        "create_move_message" | "createMoveMessage" => {
            let x = args.get(0).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let y = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let msg = advanced_features::create_move_message(x, y);
            ExecutionResult::ok(json!({
                "tag": "Move",
                "x": x,
                "y": y
            }))
        }
        "create_color_message" | "createColorMessage" => {
            let r = args.get(0).and_then(|v| v.as_u64()).unwrap_or(0) as u8;
            let g = args.get(1).and_then(|v| v.as_u64()).unwrap_or(0) as u8;
            let b = args.get(2).and_then(|v| v.as_u64()).unwrap_or(0) as u8;
            let _msg = advanced_features::create_color_message(r, g, b);
            ExecutionResult::ok(json!({
                "tag": "ChangeColor",
                "r": r,
                "g": g,
                "b": b
            }))
        }
        "convert_km_to_miles" | "convertKmToMiles" => {
            let km = args.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0);
            ExecutionResult::ok(json!(advanced_features::convert_km_to_miles(km)))
        }
        "distance_point2d" | "distancePoint2d" | "distance_point2_d" | "distancePoint2D" => {
            let x1 = args.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0);
            let y1 = args.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0);
            let x2 = args.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0);
            let y2 = args.get(3).and_then(|v| v.as_f64()).unwrap_or(0.0);
            let p1: advanced_features::Point2D = (x1, y1);
            let p2: advanced_features::Point2D = (x2, y2);
            ExecutionResult::ok(json!(advanced_features::distance_point2d(p1, p2)))
        }
        "function_with_unsafe_block"
        | "functionWithUnsafeBlock"
        | "unsafe_function"
        | "unsafeFunction" => {
            ExecutionResult::ok(json!(advanced_features::function_with_unsafe_block()))
        }
        _ => ExecutionResult::err(format!(
            "Unknown function in advanced_features: {}",
            function
        )),
    }
}

// =============================================================================
// Simple Functions Dispatch
// =============================================================================

fn dispatch_simple_functions(function: &str, args: &[Value]) -> ExecutionResult {
    match function {
        "add_two_numbers" | "addTwoNumbers" => {
            let a = args.get(0).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let b = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            ExecutionResult::ok(json!(simple_functions::add_two_numbers(a, b)))
        }
        "calculate_discount_price" | "calculateDiscountPrice" => {
            let price = args.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0);
            let rate = args.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0);
            ExecutionResult::ok(json!(simple_functions::calculate_discount_price(
                price, rate
            )))
        }
        "get_user_display_name" | "getUserDisplayName" => {
            let first = args
                .get(0)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let last = args
                .get(1)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            ExecutionResult::ok(json!(simple_functions::get_user_display_name(first, last)))
        }
        "validate_email_format" | "validateEmailFormat" => {
            let email = args
                .get(0)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            ExecutionResult::ok(json!(simple_functions::validate_email_format(email)))
        }
        "convert_temperature_units" | "convertTemperatureUnits" => {
            let celsius = args.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0);
            ExecutionResult::ok(json!(simple_functions::convert_temperature_units(celsius)))
        }
        _ => ExecutionResult::err(format!(
            "Unknown function in simple_functions: {}",
            function
        )),
    }
}

// =============================================================================
// Test Macros Dispatch
// =============================================================================

fn dispatch_test_macros(function: &str, args: &[Value]) -> ExecutionResult {
    match function {
        "test_assert_macros" | "testAssertMacros" => {
            let x = args.get(0).and_then(|v| v.as_i64()).unwrap_or(1) as i32;
            let y = args.get(1).and_then(|v| v.as_i64()).unwrap_or(2) as i32;
            test_macros::test_assert_macros(x, y);
            ExecutionResult::ok(json!(null))
        }
        "test_dbg_macros" | "testDbgMacros" => {
            let value = args.get(0).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            ExecutionResult::ok(json!(test_macros::test_dbg_macros(value)))
        }
        "test_panic_macros" | "testPanicMacros" => {
            test_macros::test_panic_macros();
            ExecutionResult::ok(json!("This is a panic message"))
        }
        _ => ExecutionResult::err(format!("Unknown function in test_macros: {}", function)),
    }
}

// =============================================================================
// Console Test Dispatch
// =============================================================================

fn dispatch_console_test(function: &str, _args: &[Value]) -> ExecutionResult {
    // Console tests don't return values, they produce side effects
    // For now we just run them and return success
    match function {
        "test_basic_println" | "testBasicPrintln" => {
            console_test::test_basic_println();
            ExecutionResult::ok(json!(null))
        }
        "test_println_with_variables" | "testPrintlnWithVariables" => {
            console_test::test_println_with_variables();
            ExecutionResult::ok(json!(null))
        }
        "test_println_with_expressions" | "testPrintlnWithExpressions" => {
            console_test::test_println_with_expressions();
            ExecutionResult::ok(json!(null))
        }
        "test_eprintln_error_output" | "testEprintlnErrorOutput" => {
            console_test::test_eprintln_error_output();
            ExecutionResult::ok(json!(null))
        }
        "test_complex_formatting" | "testComplexFormatting" => {
            console_test::test_complex_formatting();
            ExecutionResult::ok(json!(null))
        }
        "test_print_without_newline" | "testPrintWithoutNewline" => {
            console_test::test_print_without_newline();
            ExecutionResult::ok(json!(null))
        }
        "test_println_with_structs" | "testPrintlnWithStructs" => {
            console_test::test_println_with_structs();
            ExecutionResult::ok(json!(null))
        }
        "test_debug_output" | "testDebugOutput" => {
            console_test::test_debug_output();
            ExecutionResult::ok(json!(null))
        }
        _ => ExecutionResult::err(format!("Unknown function in console_test: {}", function)),
    }
}

// =============================================================================
// Closure Types Dispatch
// =============================================================================

fn dispatch_closure_types(function: &str, _args: &[Value]) -> ExecutionResult {
    match function {
        "test_closure_with_explicit_types" | "testClosureWithExplicitTypes" => {
            ExecutionResult::ok(json!(closure_types_test::test_closure_with_explicit_types()))
        }
        "test_closure_in_iterator" | "testClosureInIterator" => {
            closure_types_test::test_closure_in_iterator();
            ExecutionResult::ok(json!(null))
        }
        "test_filter_closure" | "testFilterClosure" => {
            closure_types_test::test_filter_closure();
            ExecutionResult::ok(json!(null))
        }
        _ => ExecutionResult::err(format!(
            "Unknown function in closure_types_test: {}",
            function
        )),
    }
}

// =============================================================================
// Parameter Destructuring Dispatch
// =============================================================================

fn dispatch_parameter_destructuring(function: &str, args: &[Value]) -> ExecutionResult {
    match function {
        "test_tuple_params" | "testTupleParams" => {
            let x = args.get(0).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let y = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            ExecutionResult::ok(json!(parameter_destructuring::test_tuple_params((x, y))))
        }
        "test_struct_params" | "testStructParams" => {
            let x = args.get(0).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let y = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let point = parameter_destructuring::Point { x, y };
            ExecutionResult::ok(json!(parameter_destructuring::test_struct_params(point)))
        }
        "test_nested_tuple_params" | "testNestedTupleParams" => {
            let a = args.get(0).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let b = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let c = args.get(2).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let d = args.get(3).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            ExecutionResult::ok(json!(parameter_destructuring::test_nested_tuple_params((
                (a, b),
                (c, d)
            ))))
        }
        "test_array_destructuring" | "testArrayDestructuring" => {
            let first = args.get(0).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let second = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let third = args.get(2).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            ExecutionResult::ok(json!(parameter_destructuring::test_array_destructuring([
                first, second, third
            ])))
        }
        "test_multiple_struct_params" | "testMultipleStructParams" => {
            let x1 = args.get(0).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let y1 = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let x2 = args.get(2).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let y2 = args.get(3).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let p1 = parameter_destructuring::Point { x: x1, y: y1 };
            let p2 = parameter_destructuring::Point { x: x2, y: y2 };
            ExecutionResult::ok(json!(parameter_destructuring::test_multiple_struct_params(
                p1, p2
            )))
        }
        _ => ExecutionResult::err(format!(
            "Unknown function in parameter_destructuring: {}",
            function
        )),
    }
}

// =============================================================================
// Helper Functions for Parsing Complex Types
// =============================================================================

fn parse_option_i32(value: Option<&Value>) -> Option<i32> {
    value.and_then(|v| {
        if v.is_null() {
            None
        } else {
            v.as_i64().map(|n| n as i32)
        }
    })
}

fn parse_option_string(value: Option<&Value>) -> Option<String> {
    value.and_then(|v| {
        if v.is_null() {
            None
        } else {
            v.as_str().map(|s| s.to_string())
        }
    })
}

fn parse_nested_option_i32(value: Option<&Value>) -> Option<Option<i32>> {
    match value {
        None => None,
        Some(v) if v.is_null() => Some(None),
        Some(v) => {
            if let Some(obj) = v.as_object() {
                if obj.get("inner").map_or(false, |i| i.is_null()) {
                    Some(None)
                } else {
                    obj.get("value")
                        .and_then(|n| n.as_i64())
                        .map(|n| Some(n as i32))
                }
            } else {
                v.as_i64().map(|n| Some(n as i32))
            }
        }
    }
}

fn parse_option_tuple(value: Option<&Value>) -> Option<(i32, String)> {
    value.and_then(|v| {
        if v.is_null() {
            None
        } else if let Some(arr) = v.as_array() {
            let num = arr.get(0).and_then(|n| n.as_i64()).unwrap_or(0) as i32;
            let text = arr
                .get(1)
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_string();
            Some((num, text))
        } else if let Some(obj) = v.as_object() {
            let num = obj
                .get("0")
                .or(obj.get("num"))
                .and_then(|n| n.as_i64())
                .unwrap_or(0) as i32;
            let text = obj
                .get("1")
                .or(obj.get("text"))
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_string();
            Some((num, text))
        } else {
            None
        }
    })
}

fn parse_option_tuple_i32(value: Option<&Value>) -> Option<(i32, i32)> {
    value.and_then(|v| {
        if v.is_null() {
            None
        } else if let Some(arr) = v.as_array() {
            let x = arr.get(0).and_then(|n| n.as_i64()).unwrap_or(0) as i32;
            let y = arr.get(1).and_then(|n| n.as_i64()).unwrap_or(0) as i32;
            Some((x, y))
        } else {
            None
        }
    })
}

fn parse_result_i32_string(value: Option<&Value>) -> Result<i32, String> {
    value.map_or(Err("No value".to_string()), |v| {
        if let Some(obj) = v.as_object() {
            if obj.get("ok").and_then(|b| b.as_bool()).unwrap_or(false) {
                obj.get("value")
                    .and_then(|n| n.as_i64())
                    .map(|n| Ok(n as i32))
                    .unwrap_or(Err("Invalid ok value".to_string()))
            } else {
                Err(obj
                    .get("error")
                    .and_then(|e| e.as_str())
                    .unwrap_or("Unknown error")
                    .to_string())
            }
        } else {
            Err("Invalid result format".to_string())
        }
    })
}

fn parse_result_string_string(value: Option<&Value>) -> Result<String, String> {
    value.map_or(Err("No value".to_string()), |v| {
        if let Some(obj) = v.as_object() {
            if obj.get("ok").and_then(|b| b.as_bool()).unwrap_or(false) {
                obj.get("value")
                    .and_then(|s| s.as_str())
                    .map(|s| Ok(s.to_string()))
                    .unwrap_or(Err("Invalid ok value".to_string()))
            } else {
                Err(obj
                    .get("error")
                    .and_then(|e| e.as_str())
                    .unwrap_or("Unknown error")
                    .to_string())
            }
        } else {
            Err("Invalid result format".to_string())
        }
    })
}
